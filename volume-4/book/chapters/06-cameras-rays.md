# Chapter 6 · Cameras and Rays

A camera is a point and a plane. To find the image of something in the world, draw a line
from it to the point, and mark where the line meets the plane. This sentence is the whole
theory of the pinhole camera, and in projective geometric algebra it is also the formula:
*join, then meet*.

A ray tracer reads the sentence backward. It starts at the point, goes through a pixel, and
asks what the line meets first. Both directions need the same two operations. What the
algebra does not supply is the word "first", and the beginning of a ray. We will see what
has to be added.

**In this chapter you will learn:**

- how to write projection as a join followed by a meet;
- why vanishing points need no special case;
- how this fits together with the 3×4 matrix of computer vision;
- how to intersect a ray with a plane, a triangle and a sphere;
- how a few dozen lines turn this into an image of the inside of a drilled hole.

## Join, then meet

Let $C$ be the center of the camera, $\pi$ the image plane, and $X$ a point of the world.
The light from $X$ to $C$ runs along the line $C \vee X$. The image is where this line
crosses the plane:

$$
X' = \pi \wedge (C \vee X)
$$

![Left: the image of a point is a join, then a meet. Right: the image of a straight road.](../images/ch06-pinhole.svg)

(In a real camera, the sensor is *behind* the center, and the image is upside down. With the
plane in front, we get the same image, right way up.)

In code, a camera consists of its place in the world and two numbers that tell how the
image plane is divided into pixels:

```rust
/// A camera without a lens: light passes through one point onto a plane.
///
/// In its own frame, the camera is at the origin and looks along `e3`. In the image,
/// `e1` points to the right and `e2` down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// The motion from the camera's frame to the world.
    pub pose: Motor,
    /// The distance between the point and the image plane, in pixels.
    pub focal: f64,
    /// The pixel straight ahead.
    pub middle: Vector2,
}

impl Camera {
    /// The point through which all light passes.
    pub fn center(&self) -> Point {
        self.pose.apply(Point::new(0.0, 0.0, 0.0))
    }

    /// The image plane, at the distance 1 in front of the center.
    pub fn image_plane(&self) -> Plane {
        self.pose.apply(Plane::new(Vector3::E3, -1.0))
    }

    /// The place of a point in the image plane, `(C ∨ X) ∧ π`.
    pub fn shadow(&self, point: Point) -> Point {
        self.image_plane().meet(self.center().join(point))
    }

    /// The pixel in which a point appears, or `None` if it is not in front of the
    /// camera.
    pub fn project(&self, point: Point) -> Option<Vector2> {
        // The formula cannot tell front from back, because a line has two ends.
        let ahead = self.pose.apply(Plane::new(Vector3::E3, 0.0)).height(point);
        let place = self.pose.inverse().apply(self.shadow(point)).position()?;
        (ahead > 0.0).then(|| self.pixel([place.x, place.y, 1.0]).into())
    }

    /// The pixel of a point given in the camera's frame, for any type of numbers.
    pub fn pixel<T: Real>(&self, [x, y, z]: [T; 3]) -> [T; 2] {
        let focal = T::from(self.focal);
        [
            focal * x / z + T::from(self.middle.x),
            focal * y / z + T::from(self.middle.y),
        ]
    }
```

`shadow` is the formula, word for word. The pose is a motor. It carries the center and the
image plane from the frame of the camera, where they are at simple places, to where they are
in the world. In `project`, the inverse motion takes the result back, because we want to
know the pixel, and pixels are counted in the frame of the camera.

You see that this frame has its second axis pointing *down*. Images have been counted from
the top since the days of television, and computer vision has adopted it. With the first
axis to the right and the third one forward, the frame is right-handed.

## A line has two ends

The formula has a weakness, and the algebra cannot repair it. A line does not know where it
begins. If a point is *behind* the camera, the line through the point and the center meets
the image plane as well:

```rust
let behind = Point::new(0.1, 0.0, -0.5);
let shadow = camera.shadow(behind).position();
println!("\na point behind the camera: {:?}", camera.project(behind));
println!("join and meet alone:       {shadow:?}");
```

```text
a point behind the camera: None
join and meet alone:       Some(Vector3 { x: -0.2, y: -0.0, z: 1.0 })
```

`shadow` returns a perfectly good point that no camera would ever show. So `project` asks
one more question: is the point in front of the plane through the center? The height above
a plane has a sign, and it decides.

Projective geometry treats $X$ and $-X$ as the same point, and a line as something without
direction. This made parallels and points at infinity easy. The price is that *between*, *in
front of* and *first* are not part of it. Whenever a program needs these words, it has to
look at signs and weights. This is a general observation, and it applies to matrices with
four rows in the same way.

## Points at infinity

What is the image of a direction? Take the point at infinity in the direction in which a
road runs. It is an ordinary element of the algebra, a `Point` with the weight zero. Its join
with the center is the line through the center parallel to the road, and this line meets the
image plane in an ordinary point.

All lines parallel to the road contain the same point at infinity. So their images all pass
through this one pixel, the *vanishing point*. Painters of the Renaissance discovered it, and
constructed pictures with it. In our case it is no construction at all. The program looks at
a calibration board, and asks for the image of the direction of its rows:

```rust
// The direction of the rows is a point at infinity. It has an image like any other.
let rows = board.apply(Point::direction(Vector3::E1));
let vanishing = camera.project(rows).ok_or(behind)?;
println!("\nthe rows vanish at {vanishing:.2}");
// The images of two rows are lines in the image plane, and they meet in this point.
let image_of_row = |row: i32| {
    let row = corner(0, row).join(corner(4, row));
    camera.image_plane().meet(row.join(camera.center()))
};
let [first, last] = [image_of_row(0), image_of_row(3)];
println!("the two images meet: {}", first.vee(last).abs() < 1e-15);
let on_both = |line: bladeworks::rigid::Line| {
    line.join(camera.shadow(rows)).normal.length() < 1e-12
};
println!("in this point:       {}", on_both(first) && on_both(last));
```

```text
the rows vanish at 1479.10 e1 + 480.00 e2
the two images meet: true
in this point:       true
```

The pixel 1479 is far to the right of an image that is 1280 pixels wide. This does no harm.
In the second part, the program takes the image of a whole line at once. The join of the
center and a line is a plane, and the image plane cuts it in a line. The images of two rows
meet in the vanishing point, although the rows themselves never meet.

The test with matrices would need the same case distinction for points at infinity: put a 0
instead of a 1 into the fourth coordinate. If you know this trick, you have been doing
projective geometry all along.

## The matrix of computer vision

Books on computer vision describe a camera by a matrix with three rows and four columns. A
point is written with a 1 as the fourth coordinate, multiplied by the matrix, and the first
two results are divided by the third. How does this fit to the join and the meet?

The composition is linear in $X$, so there is a matrix for it. In the frame of the camera,
with the center at the origin and the plane at the distance 1, the join and the meet do
nothing but divide by the depth:

$$
(x, y, z) \enspace \longrightarrow\enspace  \left(\frac{x}{z}, \frac{y}{z}\right)
$$

So the matrix is the inverse motion, followed by the scale and the shift of the pixels:

```rust
/// The 3×4 matrix of computer vision: from a point to a pixel, up to a factor.
pub fn matrix(&self) -> [[f64; 4]; 3] {
    let [right, down, ahead] = self.pose.inverse().to_matrix();
    let row = |axis: [f64; 4], middle: f64| {
        std::array::from_fn(|i| self.focal * axis[i] + middle * ahead[i])
    };
    [row(right, self.middle.x), row(down, self.middle.y), ahead]
}
```

The program compares the two on the corners of a board, which stands half a meter away and
is turned by 50°:

```rust
let camera = Camera {
    pose: Motor::IDENTITY,
    focal: 1000.0,
    middle: Vector2::new(640.0, 480.0),
};
// A board with squares of 30 mm, 0.5 m away and turned by 50° about its vertical
// edge.
let turn = Rotor3::exp(Bivector3::E31 * -50_f64.to_radians());
let board = Motor::from_parts(turn, Vector3::new(-0.06, -0.06, 0.5));
let corner = |column: i32, row: i32| {
    let place = Vector3::new(f64::from(column), f64::from(row), 0.0) * 0.03;
    board.apply(Point::from(place))
};
```

```text
corner    join and meet       matrix
(0, 0)    520.00  360.00    520.00  360.00
(4, 0)    668.95  378.64    668.95  378.64
(4, 3)    668.95  530.68    668.95  530.68
(0, 3)    520.00  540.00    520.00  540.00
```

Which one should you use? For many points, the matrix, for the reasons of Chapter 4: nine
multiplications and two divisions. It also has a tradition of decades, with methods to
determine its entries from images. The formula with join and meet tells you why the matrix is
right, and it applies to lines without a second formula. With matrices, the images of lines
need another matrix, of 3 by 6 numbers, which many textbooks do not mention.

A real lens is not a pinhole. It bends straight lines a little, most of all near the edge of
the image. This is not a projective map, and no algebra turns it into one. A program
computes the position for the pinhole first, and then applies a correction, a polynomial in
the distance from the middle, whose coefficients have to be measured.

## Rays

Now backward. A pixel determines a line through the center, and we follow it into the scene:

```rust
/// The ray from the center through a pixel, with a direction of length 1.
pub fn ray(&self, pixel: Vector2) -> Ray {
    let Vector2 { x, y } = (pixel - self.middle) / self.focal;
    let ahead = Vector3::new(x, y, 1.0);
    Ray {
        origin: self.pose.origin(),
        direction: self.pose.rotate(ahead / ahead.length()),
    }
}
```

A `Ray` has an origin and a direction. This is the extra information that a line lacks. When
we know where a line meets an object, the distance from the origin along the direction tells
whether this place is in front, and which of several places is the first:

```rust
/// A line with a beginning and a direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// Where the ray starts.
    pub origin: Vector3,
    /// Where it goes. The distances along the ray are in units of its length.
    pub direction: Vector3,
}

impl Ray {
    /// The complete line.
    pub fn line(self) -> Line {
        Line::through(self.origin, self.direction)
    }

    /// The point after a distance.
    pub fn at(self, distance: f64) -> Vector3 {
        self.origin + self.direction * distance
    }

    /// The distance to a plane, or `None` if the ray is parallel to it.
    ///
    /// Like all distances of this type, it is negative for what lies behind the origin.
    pub fn to_plane(self, plane: Plane) -> Option<f64> {
        let hit = plane.meet(self.line()).position()?;
        Some(self.distance_of(hit))
    }

    /// The distance to a triangle. The corners may have either orientation.
    pub fn to_triangle(self, [a, b, c]: [Vector3; 3]) -> Option<f64> {
        // On which side of each edge does the ray pass?
        let line = self.line();
        let side = |p: Vector3, q: Vector3| line.vee(Point::from(p).join(q.into()));
        let [u, v, w] = [side(b, c), side(c, a), side(a, b)];
        let inside = (u > 0.0 && v > 0.0 && w > 0.0) || (u < 0.0 && v < 0.0 && w < 0.0);
        // The three numbers are the weights of the corners in the point that is hit.
        let hit = || (a * u + b * v + c * w) / (u + v + w);
        inside.then(|| self.distance_of(hit()))
    }

    /// The distances at which the ray enters and leaves a sphere.
    pub fn to_sphere(self, center: Vector3, radius: f64) -> Option<[f64; 2]> {
        let to_center = center - self.origin;
        let square = self.direction.length_squared();
        let nearest = to_center.dot(self.direction) / square;
        let miss = to_center - self.direction * nearest;
        let half = (radius * radius - miss.length_squared()) / square;
        (half >= 0.0).then(|| [nearest - half.sqrt(), nearest + half.sqrt()])
    }

    /// The distance along the ray to a point on it.
    fn distance_of(self, point: Vector3) -> f64 {
        (point - self.origin).dot(self.direction) / self.direction.length_squared()
    }
}
```

**A plane.** The meet of plane and line is a point. If it is at infinity, `position` returns
`None`, and the ray runs parallel to the plane.

**A triangle.** One could meet the plane of the triangle, and check afterward whether the
point is inside. There is a shorter way that does not even need the plane. The number
$L_1 \vee L_2$ from Chapter 2 is the distance of two lines, times the sine of the angle
between them, and it has a sign. It tells on which *side* the one line passes the other. Go
once around the triangle, along its three edges. If the ray passes all three on the same
side, it goes through the triangle, and otherwise it does not.

The three numbers can do more. They are proportional to the areas of the three small
triangles that the hit makes with the corners. So they are the weights with which one has
to mix the corners to get the hit. These are the *barycentric coordinates*. Programs use
them to interpolate colors and normals over a triangle.

**A sphere.** Here the function uses vectors. The point of the line that is nearest to the
center of the sphere, and Pythagoras for the rest: that is all. In conformal algebra, one
would write the line as the meet of two planes, and

$$
S \wedge \pi_1 \wedge \pi_2
$$

is the pair of points in which sphere and line meet, or an imaginary pair if they do not.
The test in the library does exactly this:

```rust
#[test]
fn conformal_algebra_finds_the_same_points_of_a_sphere() {
    type M = Multivector<Cga3>;
    let mut random = Random::new(55);
    let mut hits = 0;
    for _ in 0..200 {
        let ray = Ray {
            origin: random.vector3(),
            direction: random.vector3(),
        };
        let (center, radius) = (random.vector3(), random.between(1.0, 8.0));
        // The ray as the line in which two planes meet.
        let across = random.vector3().cross(ray.direction);
        let planes = [across, across.cross(ray.direction)].map(|normal| {
            let normal = normal / normal.length();
            M::plane(normal, normal.dot(ray.origin))
        });
        let pair = M::sphere(center, radius).wedge(planes[0]).wedge(planes[1]);
        let Some([near, far]) = ray.to_sphere(center, radius) else {
            assert_eq!(pair.points(), None);
            continue;
        };
        hits += 1;
        let mut found = pair.points().expect("two points").map(Vector3::from);
        let along = |p: &Vector3| p.dot(ray.direction);
        found.sort_by(|p, q| along(p).total_cmp(&along(q)));
        assert!((found[0] - ray.at(near)).length() < 1e-6);
        assert!((found[1] - ray.at(far)).length() < 1e-6);
    }
    assert!(hits > 20);
}
```

It is the same calculation for a circle and a plane, or for three spheres. Nobody has to
derive a formula. But the vector solution takes 13 multiplications, and the conformal one
several times as many, even with generated code: first the planes, then two products, then
the two points have to be extracted from their pair. In a program that asks this question a
hundred million times, that decides. So the conformal algebra serves as the judge, and the
vectors do the work.

## Light

With the rays, an image is not far away. For each pixel, send a ray into the scene, find
the first thing it hits, and ask how much light goes from there toward the camera.

But where does that light come from? From lamps, and from all other surfaces, which are
themselves lit by lamps and other surfaces. Following this backward gives a tree with
infinitely many branches. The method of *path tracing* picks one branch at random. At each
hit, it chooses one new direction and goes on, until the path reaches a lamp or leaves the
scene. The result for one path is very noisy. The mean of many hundreds of them approaches
the true brightness.

How is the direction chosen? A polished surface is a mirror, and the reflected direction is
the formula of Volume 1, Chapter 6: $-\mathbf{n}\mathbf{d}\mathbf{n}$. A dull one sends
light in all directions, but less in flat ones, in proportion to the cosine of the angle
with the normal. There is a nice trick for this. Take a random point on the sphere of radius
1 that *touches* the surface in the place of the hit. The direction from the hit to this
point has the right distribution. So we add a random unit vector to the normal, and are
done.

## At work: looking into a drilled hole

A block of metal has a hole, 10 mm wide and 30 mm deep, and a narrow channel for oil crosses
it. An inspector pushes a thin camera into the opening and wants to know: is the channel
open, and has a chip of metal been left behind? A program that is to recognize such chips
needs images for testing. Real ones are laborious to make. So let us compute one.

The scene consists of a cylinder, a floor, two triangles for the chip, and a drop of oil:

```rust
/// The hole: 10 mm wide and 30 mm deep, along the third axis. All lengths are in mm.
const RADIUS: f64 = 5.0;
const DEPTH: f64 = 30.0;

/// What a ray can hit.
#[derive(Clone, Copy, PartialEq)]
enum Surface {
    Wall,
    Channel,
    Floor,
    Chip,
    Oil,
}

impl Surface {
    /// How much of the light comes back.
    fn brightness(self) -> f64 {
        match self {
            Surface::Wall => 0.8,
            // Nothing comes back from the depth of the channel.
            Surface::Channel => 0.0,
            Surface::Floor => 0.7,
            Surface::Chip => 0.95,
            Surface::Oil => 0.15,
        }
    }
}

/// The place where a ray hits something.
struct Hit {
    distance: f64,
    /// The vector of length 1 that points out of the surface, to the side of the ray.
    normal: Vector3,
    surface: Surface,
}

/// What is in the hole.
struct Hole {
    /// The axis of a narrow channel that crosses the hole, and its radius.
    channel: (Line, f64),
    /// A chip of metal that was left behind: two triangles.
    chip: [[Vector3; 3]; 2],
    /// A drop of oil on the bottom.
    drop: (Vector3, f64),
}

impl Hole {
    /// The first thing that the ray hits.
    fn first_hit(&self, ray: Ray) -> Option<Hit> {
        let wall = self.wall(ray);
        let floor = Plane::through(Vector3::E3 * DEPTH, -Vector3::E3);
        let floor = ray.to_plane(floor).map(|distance| Hit {
            distance,
            normal: -Vector3::E3,
            surface: Surface::Floor,
        });
        let chip = self.chip.iter().filter_map(move |&[a, b, c]| {
            let distance = ray.to_triangle([a, b, c])?;
            let normal = (b - a).cross(c - a).normalized()?;
            let toward_ray = -normal.dot(ray.direction).signum();
            Some(Hit {
                distance,
                normal: normal * toward_ray,
                surface: Surface::Chip,
            })
        });
        let (center, radius) = self.drop;
        let drop = ray.to_sphere(center, radius).map(|[distance, _]| Hit {
            distance,
            normal: (ray.at(distance) - center) / radius,
            surface: Surface::Oil,
        });
        let all = wall.into_iter().chain(floor).chain(chip).chain(drop);
        all.filter(|hit| hit.distance > 1e-6)
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }

    /// The wall. Seen from inside, only the far end of the chord counts.
    fn wall(&self, ray: Ray) -> Option<Hit> {
        // Seen along the axis, the wall is a circle and the ray a line of the plane.
        let flat = |v: Vector3| Vector3::new(v.x, v.y, 0.0);
        let seen = Ray {
            origin: flat(ray.origin),
            direction: flat(ray.direction),
        };
        let [_, distance] = seen.to_sphere(Vector3::default(), RADIUS)?;
        let place = ray.at(distance);
        let (axis, radius) = self.channel;
        // The size of the plane through a unit line and a point is their distance.
        let to_channel = axis.join(Point::from(place)).normal.length();
        Some(Hit {
            distance,
            normal: flat(place) / -RADIUS,
            surface: if to_channel < radius {
                Surface::Channel
            } else {
                Surface::Wall
            },
        })
    }
}
```

Look at `wall`. For a ray, the cylinder is a sphere from which the third coordinate has
been removed, so we can use `to_sphere`. The channel is not an object of its own. A place on
the wall belongs to it if its distance from the axis of the channel is small, and this
distance is a join: the plane through a unit line and a point has the size of their
distance.

The light of a path:

```rust
/// The light that arrives along a ray, against its direction.
fn light(hole: &Hole, mut ray: Ray, random: &mut Random) -> f64 {
    let mut share = 1.0;
    for bounce in 0..12 {
        let Some(hit) = hole.first_hit(ray) else {
            return 0.0;
        };
        let place = ray.at(hit.distance);
        if place.z < 0.0 {
            // Out of the opening. A ring of lamps surrounds the camera.
            let exit = ray.at(-ray.origin.z / ray.direction.z);
            let is_lamp = (1.0..3.5).contains(&exit.length());
            return if bounce > 0 && is_lamp { share } else { 0.0 };
        }
        share *= hit.surface.brightness();
        if share == 0.0 {
            return 0.0;
        }
        // Drilled metal: partly a mirror, partly dull.
        let mirrored = ray.direction.reflect(hit.normal);
        ray = Ray {
            origin: place,
            direction: match mirrored {
                Some(mirrored) if random.between(0.0, 1.0) < 0.4 => {
                    mirrored + inside_ball(random) * 0.08
                }
                _ => hit.normal + on_sphere(random),
            },
        };
    }
    0.0
}

/// A random point in the ball of radius 1.
fn inside_ball(random: &mut Random) -> Vector3 {
    loop {
        let mut number = || random.between(-1.0, 1.0);
        let point = Vector3::new(number(), number(), number());
        if point.length_squared() < 1.0 {
            return point;
        }
    }
}

/// A random direction. Added to a normal, it favors directions close to the normal, as
/// a dull surface does.
fn on_sphere(random: &mut Random) -> Vector3 {
    let point = inside_ball(random);
    point.normalized().unwrap_or(Vector3::E3)
}
```

The camera is surrounded by a ring of lamps, as in real instruments. A path that leaves the
hole through the opening has found light if it hits the ring. What it brings back is
multiplied by the brightness of every surface it has touched.

Every pixel gets the mean of many paths:

```rust
/// Every pixel is the mean of many paths, as a number between 0 and 1.
fn render(hole: &Hole, camera: Camera, width: u32, paths: u32) -> Vec<f64> {
    let row = |v: u32| {
        // Each row has random numbers of its own. So the image does not depend on the
        // order in which the rows are computed.
        let mut random = Random::new(u64::from(v));
        (0..width).map(move |u| {
            let path = |_| {
                let mut near = |x: u32| f64::from(x) + random.between(0.0, 1.0);
                let ray = camera.ray(Vector2::new(near(u), near(v)));
                light(hole, ray, &mut random)
            };
            (0..paths).map(path).sum::<f64>() / f64::from(paths)
        })
    };
    let rows: Vec<u32> = (0..width).collect();
    let row = &row;
    thread::scope(|scope| {
        let strips = rows.chunks(rows.len().div_ceil(8));
        let workers: Vec<_> = strips
            .map(|strip| {
                let render = || strip.iter().copied().flat_map(row).collect::<Vec<_>>();
                scope.spawn(render)
            })
            .collect();
        let strips = workers.into_iter().map(|worker| worker.join());
        strips
            .flat_map(|strip| strip.expect("no worker panics"))
            .collect()
    })
}
```

The random numbers come from a generator with a seed, so the image is the same in every
run. Each row has a generator of its own. With a single one, the numbers for a row would
depend on who came first, and the rows could not be computed at the same time.

First, the program prints what the ray through the middle of each pixel hits: wall (`.`),
channel (`#`), floor (`-`), chip (`c`), oil (`o`).

```text
................................................
................................................
.....................------.....................
...........###......--oo----......###...........
...........###......--------......###...........
............##......--------......##............
................................................
................................................
................................................
.........................c......................
.......................ccccccc..................
.....................cccc.......................
................................................
```

This is geometry only. And this is the light:

![The inside of the hole, seen by the camera. The channel is black on both sides, and the chip is reflected in the wall below it.](../images/ch06-borescope.png)

With 1600 paths for each of the 90,000 pixels, it takes a quarter of a minute on eight cores.
You can see things that nobody has programmed: the reflection of the chip in the wall, the
shadow on the wall next to it, the bright spot of the lamps in the floor. They follow from
the paths.

To run it, give the program the name of a file:

```sh
cargo run --release --example ch06_borescope hole.png
```

The file has the format PNG. The module `png.rs` next to the examples writes it in some
fifty lines, without compression, so that no library is needed for it.

What was the share of geometric algebra in this? The channel, the triangles and the planes
were easier to write, and the reflection has its usual form. The rest is vector algebra, as
in every other path tracer. Large renderers sort the triangles into a tree of boxes, and
spend most of their time with the tests for boxes, which are comparisons of numbers. No
algebra helps there.

## Common confusions

**"The image plane must be behind the center."** For the light it is. For the formula, any
plane that does not contain the center will do. The one in front saves two signs.

**"A vanishing point is where the road ends."** It is the image of a *direction*, not of a
place. If you walk along the road, everything in the image moves, and only this point
stays.

**"`L.vee(K)` is zero, so the lines meet."** Or they are parallel, and meet at infinity. For
a ray in the plane of the triangle, all three numbers can be zero. The function then says
that there is no hit. For an image this is a sensible answer. For other purposes, use the
exact signs of Chapter 5.

**"Path tracing is physics."** It is the physics of rays. It knows neither color fringes nor
the patterns behind narrow slits. For these one needs the waves of Volume 3, Chapter 7.

## Summary

- A camera image is a join followed by a meet: $X' = \pi \wedge (C \vee X)$. The same formula
  projects lines.
- A point at infinity has an image like any other point. It is the vanishing point of all
  lines in that direction.
- Projective formulas do not know what is in front. The sign of a height decides.
- In the frame of the camera, the formula is a division by the depth, and with the motion and
  the pixels it becomes the 3×4 matrix.
- For a triangle, the three numbers $L \vee E_i$ tell whether the ray hits, and where.
- A path tracer follows random paths from the camera to the lamps, and takes the mean.

## Exercises

1. A camera looks straight down on a floor. Where is the image of the vertical direction?
   What do the images of high buildings look like in such a photograph? *Hint:* aerial
   photographs show it. The vertical direction is the axis of the camera.

2. Compute the image of the whole floor "at infinity", the horizon. *Hint:* the join of two
   points at infinity is a line at infinity. Its join with the center is a plane through the
   camera. How does it lie?

3. Where in the image do the diagonals of the calibration board vanish? Show that this point
   and the vanishing points of rows and columns lie on one line. *Hint:* all these directions
   are perpendicular to the normal of the board.

4. Write a method `Ray::to_disk` for a circular disk, given by its plane, center and radius.
   *Hint:* meet the plane, then compare a distance. Put such a disk into the hole.

5. Let the drop of oil be transparent. Light that enters it is bent toward the normal, by the
   law of Snell: $\sin\alpha = n\sin\beta$ with $n = 1.47$. *Hint:* the direction turns in the
   plane $\mathbf{d}\wedge\mathbf{n}$ by the angle $\alpha - \beta$. This is a rotor. When
   leaving the drop, the light may be reflected completely.

6. The image is noisy. How many paths do you need to halve the noise? *Hint:* the mean of
   $N$ random numbers varies like $1/\sqrt{N}$. Measure it for the pixels of the wall.
