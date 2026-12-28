# Chapter 11 · Spheres, Distances and Collisions

Three beacons on a factory floor measure their distance to a vehicle. Each distance is a
sphere around a beacon, and the vehicle is where the spheres meet. In Volume 1, Chapter 19 we
solved this with conformal geometric algebra. We wrote the spheres down as vectors, and took
one outer product.

This is the promise of the conformal model: things with a radius become as simple as planes.
The price is 32 coefficients instead of 16, and numbers of very different size in one
object. In this chapter we do the accounts. In some places, the model has an idea that saves
real work. In others, a square root and an `if` are the better tool, and we will use them.

**In this chapter you will learn:**

- why fitting a sphere and locating a vehicle are the same linear problem;
- how to use more beacons than necessary, and where to put them;
- how a receiver finds its place with a clock that is wrong;
- how to compute the clearance between the parts of a machine;
- how to prove that nothing bumps into anything, between two moments as well.

## One equation, read in two ways

Remember the two main actors. A point becomes the vector
$X = \mathbf{x} + \frac12 \mathbf{x}^2\thinspace  \mathbf{n} _\infty + \mathbf{n}_o$. A sphere with the
center $\mathbf{c}$ and the radius $r$ is
$S = \mathbf{c} + \frac12(\mathbf{c}^2 - r^2)\thinspace  \mathbf{n} _\infty + \mathbf{n}_o$. And the
point is on the sphere if

$$
X \cdot S = \mathbf{x} \cdot \mathbf{c} - \tfrac12 \mathbf{x}^2 - \tfrac12(\mathbf{c}^2 - r^2) = 0
$$

Look at this equation without prejudice. It is *linear* in $X$, and it is *linear* in $S$.
The squares are hidden in the coefficient of $\mathbf{n} _\infty$. If you take this
coefficient as an unknown of its own, there is no square left.

Now you have two problems for the price of one.

**The points are known, the sphere is not.** A measuring machine has touched a ball bearing
at a hundred points. Every point supplies one equation for $\mathbf{c}$ and for
$s = \frac12(\mathbf{c}^2 - r^2)$. These are four unknowns in linear equations, and we have a
tool for this:

```rust
impl Ball {
    /// The ball whose surface passes close to all the points: the sum of the squares of
    /// `P · S` is the smallest.
    ///
    /// `None` if there are fewer than four, or if they lie in a plane. If they lie
    /// nearly in one, up to rounding errors, there may be an answer, but it means
    /// nothing.
    pub fn through(points: &[Vector3]) -> Option<Self> {
        // The numbers get smaller, and the errors too, if the origin is close.
        let origin = *points.first()?;
        let mut equations = LeastSquares::new(4);
        for &point in points {
            // P · S = 0, with S = c + s n∞ + n_o: a linear equation for c and s.
            let p = point - origin;
            let terms = [(0, p.x), (1, p.y), (2, p.z), (3, -1.0)];
            equations.add(&terms, 0.5 * p.length_squared());
        }
        let [x, y, z, s] = equations.solve(0.0)?.try_into().ok()?;
        let center = Vector3::new(x, y, z);
        let square = center.length_squared() - 2.0 * s;
        (square > 0.0).then(|| Self {
            center: origin + center,
            radius: square.sqrt(),
        })
    }
}
```

**The spheres are known, the point is not.** Many beacons have measured their distance to a
vehicle. Every sphere supplies one equation for $\mathbf{x}$ and for
$s = \frac12\mathbf{x}^2$. The code is the same, with exchanged roles:

```rust
/// The point whose distances from the centers are the radii, as well as possible, for
/// the sum of the squared errors of `X · S`.
///
/// `None` if the centers lie in a plane. As for [`Ball::through`], rounding errors can
/// hide that.
pub fn first_guess(beacons: &[Ball]) -> Option<Vector3> {
    let origin = beacons.first()?.center;
    let mut equations = LeastSquares::new(4);
    for ball in beacons {
        // X · S = 0, with X = x + s n∞ + n_o: the same equation, with exchanged roles.
        let c = ball.center - origin;
        let terms = [(0, c.x), (1, c.y), (2, c.z), (3, -1.0)];
        let square = c.length_squared() - ball.radius * ball.radius;
        equations.add(&terms, 0.5 * square);
    }
    let [x, y, z, _] = equations.solve(0.0)?.try_into().ok()?;
    Some(origin + Vector3::new(x, y, z))
}

/// The point near `start` whose distances from the centers are the radii, as well as
/// possible, for the sum of the squared errors of the *distances*.
pub fn locate(beacons: &[Ball], start: Vector3) -> Option<Vector3> {
    let mut place = start;
    for _ in 0..50 {
        let mut equations = LeastSquares::new(3);
        for ball in beacons {
            let way = place - ball.center;
            let d = way.normalized()?;
            let terms = [(0, d.x), (1, d.y), (2, d.z)];
            equations.add(&terms, ball.radius - way.length());
        }
        let step: [f64; 3] = equations.solve(0.0)?.try_into().ok()?;
        place += Vector3::from(step);
        if Vector3::from(step).length() < 1e-9 {
            return Some(place);
        }
    }
    None
}
```

You could have found the equations without geometric algebra. Expand
$(\mathbf{x} - \mathbf{c})^2 = r^2$, and call the square $2s$. This trick is in many
textbooks, once for spheres and once for beacons, usually without mentioning that both are
the same. The conformal model did not make it possible. It makes it obvious.

## The wrong error

The first function is called `first_guess`, and this has a reason. When we treat $s$ as an
unknown of its own, we throw something away, namely that $s$ *is* $\frac12\mathbf{x}^2$. With
exact distances this does not matter. With errors it does. Moreover, the sum of squares that
becomes small is that of $X \cdot S$. For a small error $\varepsilon$ of a distance $r$, this
product is about $r\varepsilon$. So the beacons that are far away have the most influence, and
nobody wanted that.

![Four distances with errors: the circles do not meet in one point.](../images/ch11-beacons.svg)

The function `locate` repairs both. It starts from the guess and looks at the errors of the
*distances*. If the vehicle moves by a small step, the distance from a beacon changes by the
part of the step along the line of sight, $\mathbf{d} \cdot \Delta\mathbf{x}$. This is again
linear. Solve, move, and repeat. The structure is the same as for the robot arm in Chapter 9,
and in the next chapter it gets a name.

## At work: where to hang the beacons

A vehicle drives in a hall of 40 m by 20 m. Each beacon measures the distance with an error of
2 cm. `ch11_beacons` tries four ways to place them, with 1,000 positions for each:

```rust
impl Attempt {
    /// The vehicle is somewhere, and every distance has an error of 2 cm.
    fn new(random: &mut Random, places: &[Vector3]) -> Option<Self> {
        let (x, y) = (random.between(1.0, 39.0), random.between(1.0, 19.0));
        let vehicle = Vector3::new(x, y, 1.5);
        let beacons: Vec<Ball> = places
            .iter()
            .map(|&center| Ball {
                center,
                radius: (center - vehicle).length() + 0.02 * random.normal(),
            })
            .collect();
        // Without a guess, start in the middle of the hall, on the floor.
        let guess = first_guess(&beacons);
        let middle = Vector3::new(20.0, 10.0, 0.0);
        let found = locate(&beacons, guess.unwrap_or(middle))?;
        // The equations of `locate` know how good their solution is.
        let mut equations = LeastSquares::new(3);
        for &center in places {
            // An error of 1 is one of 2 cm.
            let d = (vehicle - center).normalized()? / 0.02;
            equations.add(&[(0, d.x), (1, d.y), (2, d.z)], 0.0);
        }
        Some(Self {
            guess: guess.map(|guess| (guess - vehicle).length_squared()),
            error: found - vehicle,
            variances: equations.variances()?.try_into().ok()?,
        })
    }
}
```

```text
error in cm            guess   level  height   predicted: level  height
8 on the walls           7.8     1.6     3.2                1.6     3.1
8 at the same height    none     1.6     2.2                1.6     2.2
4 on the walls          10.7     2.5     7.5                2.5     7.4
4 in a corner           24.8    15.9    11.0               16.1    10.6
```

There is a lot in this small table.

- The first guess is worse than the final result, by a factor of 1.3 to 2.2 in total, for the
  reasons above.
- If all the beacons hang at the same height, there is no guess at all. The equations cannot
  distinguish a different height of the vehicle from a different $s$. This is the mirror
  image that we met in Volume 1. The vehicle may be as far *above* the beacons as it is
  below. `locate` starts on the floor and finds the right one.
- Eight beacons at the same height are the best in the table. It is good for the height of the
  vehicle that all of them are well above it.
- Four beacons in one corner are six times worse than four on the walls, if you want to know
  the place on the floor. From far away, they all look in the same direction, and errors
  across the line of sight remain invisible.

The two columns on the right have been calculated without any measurement. They come from the
matrix of the linear equations, which knows how strongly each unknown is held:

```rust
impl LeastSquares {
    /// How uncertain the unknowns are: their variances, if the value of every equation
    /// has an independent error with the variance 1.
    pub fn variances(&self) -> Option<Vec<f64>> {
        // The diagonal of the inverse of `AᵀA = L Lᵀ`: the squared columns of `L⁻¹`.
        let lower = self.lower(0.0)?;
        let variance = |i: usize| {
            let mut right = vec![0.0; lower.len()];
            right[i] = 1.0;
            let column = forward(&lower, &right);
            dot(&column, &column)
        };
        Some((0..lower.len()).map(variance).collect())
    }
}
```

One can use this *before* the beacons are bought. Try a hundred layouts on the computer, and
drill the holes for the best one. It is the same thought as in Chapter 10, where the moment
of inertia told how well a satellite knows its attitude.

## A clock that is wrong

A satellite receiver has an additional problem. It measures the travel time of signals, and
its own clock is not exact. All distances are too long by the same unknown amount $b$: the
error of the clock, multiplied by the speed of light. One millisecond makes 300 kilometers.

So a satellite at $\mathbf{c}$ with the measured distance $\varrho$ supplies the condition
$(\mathbf{x} - \mathbf{c})^2 = (\varrho - b)^2$. Expand it, and sort by unknowns:

$$
\mathbf{c} \cdot \mathbf{x} - \varrho\thinspace  b - \tfrac12(\mathbf{x}^2 - b^2) = \tfrac12(\mathbf{c}^2 - \varrho^2)
$$

It is the same trick again. There are five unknowns, $\mathbf{x}$, $b$ and the bracket. If you
have read Volume 3, you recognize $\mathbf{x}^2 - b^2$. It is the square of a vector in *spacetime*,
up to the sign. A receiver that does not know the time looks for an *event*, and the signals
of the satellites run along light cones. The signs are different, and nothing else is.

```rust
/// The place of a receiver whose clock is wrong, and its error, times the speed of
/// light. Every satellite has a place, and a distance that contains this error.
fn receiver(satellites: &[(Vector3, f64)]) -> Option<(Vector3, f64)> {
    let mut equations = LeastSquares::new(5);
    for &(c, distance) in satellites {
        // c · x - ρ b - ½ (x² - b²) = ½ (c² - ρ²)
        let terms = [(0, c.x), (1, c.y), (2, c.z), (3, -distance), (4, -1.0)];
        let square = c.length_squared() - distance * distance;
        equations.add(&terms, 0.5 * square);
    }
    let [x, y, z, b, _] = equations.solve(0.0)?.try_into().ok()?;
    let (mut place, mut error) = (Vector3::new(x, y, z), b);
    // The same equations as in `locate`, with one more unknown.
    for _ in 0..10 {
        let mut equations = LeastSquares::new(4);
        for &(c, distance) in satellites {
            let way = place - c;
            let d = way.normalized()?;
            let terms = [(0, d.x), (1, d.y), (2, d.z), (3, 1.0)];
            equations.add(&terms, distance - error - way.length());
        }
        let [x, y, z, b] = equations.solve(0.0)?.try_into().ok()?;
        place += Vector3::new(x, y, z);
        error += b;
    }
    Some((place, error))
}
```

```text
receiver: 3.5 m away from the truth
clock: 5.95 ns away from the truth
```

The satellites had errors of one meter. The clock of the receiver was wrong by a millisecond,
and now it is right within some nanoseconds. A cheap receiver becomes an excellent clock.
Power grids and telephone networks use this every day.

Stephen Bancroft published a solution of this kind in 1985. It needs only four satellites,
because it does not throw away the relation between the bracket and the other unknowns, and
solves a quadratic equation for it.

## The bill

Now to the costs. The three spheres of Volume 1 meet in a pair of points,
$S_1 \wedge S_2 \wedge S_3$. The engine needs 32 coefficients and hundreds of products for
this, and then it takes the pair apart. With vectors, it is a page of school geometry:

```rust
impl Ball {
    /// The two points in which the surfaces of three balls meet, with vectors only.
    ///
    /// `None` if they do not meet, or if the centers lie on a line.
    pub fn meet([a, b, c]: [Self; 3]) -> Option<[Vector3; 2]> {
        // Seen from the first center, the other two give two planes.
        let (u, v) = (b.center - a.center, c.center - a.center);
        let plane = |other: Self, way: Vector3| {
            0.5 * (a.radius * a.radius - other.radius * other.radius
                + way.length_squared())
        };
        let normal = u.cross(v);
        let square = normal.length_squared();
        // Where the planes meet the plane of the centers, and how far away from it.
        let foot =
            (v.cross(normal) * plane(b, u) + normal.cross(u) * plane(c, v)) / square;
        let height = (a.radius * a.radius - foot.length_squared()) / square;
        let middle = a.center + foot;
        let away = normal * height.max(0.0).sqrt();
        (height >= 0.0).then(|| [middle + away, middle - away])
    }
}
```

| Three spheres to two points | Time |
|---|---|
| the engine, with `Cga3` | 1,610 ns (1,490 to 1,790) |
| vectors | 7.3 ns (6.9 to 10.0) |

(Apple M4 Pro, Rust 1.101, median and spread.)

The comparison is unfair to the algebra, and we know why from Chapter 3. Generated code makes
the product of the three spheres in 3.9 ns. Taking the pair apart has to be added, and we have
not measured how much that is. But notice what the function above does *not* have to be: it is
not generated, it has no layout that must be explained, and every line has a meaning that can
be drawn. For this task, the vectors are the better choice.

And there is the accuracy. In Volume 1 we saw how the conformal model loses digits far away
from the origin, because $\frac12\mathbf{x}^2$ is large and has to cancel. The functions
`through` and `first_guess` have the same disease. For this reason, both move the origin to the
first point before they begin. That is all one has to do, but one has to do it.

Our advice is this. Use the conformal model to *think* about problems with spheres. It shows
that points, spheres and planes are the same thing, and that equations with squares are linear
if one looks at them correctly. Then write the program with vectors. The exceptions are
programs in which spheres, circles, planes and lines are mixed at will, such as a system for
construction drawings. There, one formula for all cases is worth its price.

## Clearance

Will the arm hit the post? Collision tests need distances between *bodies*, and they need a
lot of them. The usual way is to put simple hulls around complicated parts. A ball is the
simplest. For two balls, the distance of the centers minus the two radii is the gap between
them. But a ball around the forearm of a robot also contains a lot of air.

A better hull for a long part is a *capsule*: all points that are not farther than $r$ from a
segment. The gap between two capsules is the distance of the two segments, minus both radii.

![The shortest way between two capsules. On the left, it starts at an end of one segment and in the middle of the other. On the right, too.](../images/ch11-capsules.svg)

What does geometric algebra know about the distance of two lines? In Chapter 6 we had the
product $L_1 \vee L_2$. For unit lines it is the distance, times the sine of the angle. And
the shortest way between them lies on the axis of $L_1 \times L_2$, the commutator product.
(In general this is a screw, and its axis crosses both lines at a right angle.) That is
elegant, and it is for infinite lines. A segment has two *ends*, and no algebra of lines knows
about them. The program needs an `if`:

```rust
/// The points of two segments that are closest to each other.
pub fn closest_points(first: [Vector3; 2], second: [Vector3; 2]) -> [Vector3; 2] {
    let ([a, b], [c, d]) = (first, second);
    let (u, v) = (b - a, d - c);
    let normal = u.cross(v);
    let square = normal.length_squared();
    // On the infinite lines, the shortest way is perpendicular to both.
    let s = (c - a).cross(v).dot(normal) / square;
    let t = (c - a).cross(u).dot(normal) / square;
    let is_inside = [s, t].iter().all(|x| (0.0..=1.0).contains(x));
    // If it ends outside of a segment, one of the four ends is involved. For parallel
    // lines, `s` and `t` mean nothing, so the ends always take part.
    let at_ends = [
        [a, on_segment(a, second)],
        [b, on_segment(b, second)],
        [on_segment(c, first), c],
        [on_segment(d, first), d],
    ];
    at_ends
        .into_iter()
        .chain(is_inside.then(|| [a + u * s, c + v * t]))
        .min_by(|[a, b], [c, d]| (*a - *b).length().total_cmp(&(*c - *d).length()))
        .unwrap_or([a, c])
}

/// The point of a segment that is closest to a given one.
pub fn on_segment(point: Vector3, [a, b]: [Vector3; 2]) -> Vector3 {
    let way = b - a;
    let square = way.length_squared().max(f64::MIN_POSITIVE);
    a + way * ((point - a).dot(way) / square).clamp(0.0, 1.0)
}
```

If the shortest way between the infinite lines begins and ends within the segments, this is
the answer. Otherwise at least one end is involved, and there are only four of them. The
function could return at once in the first case, but this would be a mistake. For parallel
segments, `s` and `t` are the quotients of two rounding errors, and may be anything. So the
way between the lines is only a fifth candidate, and the shortest of all wins.

The conformal model does not help here either. A pair of points is an element of it, but a
pair of points is not a segment.

```rust
/// All points that are not farther than `radius` from a segment: a bar with round ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capsule {
    /// The ends of the segment.
    pub ends: [Vector3; 2],
    /// The largest distance from it.
    pub radius: f64,
}

impl Capsule {
    /// The width of the gap between two capsules. It is negative if they overlap.
    pub fn clearance(self, other: Self) -> f64 {
        let [a, b] = closest_points(self.ends, other.ends);
        (a - b).length() - self.radius - other.radius
    }
}
```

For a part that no capsule can describe, we have a mesh. The distance to a triangle is found
as you would do it by hand. If the point is above the triangle, take the height, and
otherwise the closest side. For thousands of triangles, use the tree from Chapter 7. Every
group of triangles has a ball around it, and nothing in it can be closer than the ball:

```rust
impl Cluster {
    /// The distance to the closest triangle, and how many groups and triangles were
    /// asked.
    pub fn distance(&self, at: Vector3) -> (f64, usize) {
        self.closer_than(at, f64::INFINITY)
    }

    /// The same, if the distance is smaller than `best`, and `best` otherwise.
    fn closer_than(&self, at: Vector3, best: f64) -> (f64, usize) {
        // Nothing in the ball around this group can be closer than the ball itself.
        if (self.center - at).length() - self.radius >= best {
            return (best, 1);
        }
        match &self.content {
            Content::Faces(faces) => {
                let distances =
                    faces.iter().map(|&f| (on_triangle(at, f) - at).length());
                (distances.fold(best, f64::min), faces.len())
            }
            Content::Halves(halves) => {
                // First the half that is nearer. Often it spares us the other one.
                let mut order = halves.each_ref();
                order.sort_by(|a, b| {
                    let [a, b] = [a, b].map(|half| (half.center - at).length());
                    a.total_cmp(&b)
                });
                order.into_iter().fold((best, 0), |(best, count), half| {
                    let (distance, asked) = half.closer_than(at, best);
                    (distance, count + asked)
                })
            }
        }
    }
}
```

## Between two moments

`ch11_clearance` lets the arm from Chapter 9 swing over a housing and past a post. The first
path that somebody has drawn goes too close:

```text
triangles: 36680, asked for one distance: 154

time   narrowest gap in mm: first path   second path
0.000                              146           146
0.125                              123           181
0.250                              195           195
0.375                              186           198
0.500                               17           127
0.625                              -47           115
0.750                              112           153
0.875                              251           251
1.000                              308           308
```

But what do we know with such a table? The second path is free at nine moments. What
happens in between? One could check a thousand moments instead of nine. This makes a
collision less probable, but it proves nothing.

There is a beautiful method that does prove it. Suppose that the gap is 146 mm now. How long
does it take at least, until the arm can have crossed it? As long as the fastest point of
the arm needs for 146 mm. Until then, *there cannot be a contact*. So jump to that moment, and
measure again:

```rust
/// Follows a path without missing anything. Returns the number of positions and the
/// narrowest gap among them, or the time at which the arm touches something.
fn check(scene: &Scene, path: Path) -> Result<(u32, f64), f64> {
    // How far can a point of the arm be from the axis of each joint, in meters?
    let reach = [1.4, 1.3, 0.7, 0.2, 0.2, 0.0];
    let Path([from, middle, to]) = path;
    let fastest = |i: usize| {
        // The rates of a Bézier curve lie between those of its two sides.
        2.0 * (middle[i] - from[i]).abs().max((to[i] - middle[i]).abs())
    };
    let speed: f64 = reach.iter().enumerate().map(|(i, r)| fastest(i) * r).sum();
    let (mut time, mut steps, mut narrowest) = (0.0, 0, f64::INFINITY);
    while time < 1.0 {
        let gap = scene.clearance(path.at(time));
        if gap < 1e-3 {
            return Err(time);
        }
        narrowest = narrowest.min(gap);
        steps += 1;
        // Nothing can cross the gap before this moment.
        time += gap / speed;
    }
    Ok((steps, narrowest))
}
```

The speed of the fastest point is not known exactly, but it has an upper limit. Each joint
contributes at most its rate, times the largest distance that a point can have from its axis.

```text
first path: contact at 0.512
second path: free, 61 positions, smallest gap 112 mm
```

After 61 positions we know more than after a thousand at regular intervals: the arm does not
touch anything. (The 112 mm are the smallest of the 61 gaps. In between, it may be a little
narrower.) In open space the steps are large, and close to an obstacle they get small. For the
first path, they get smaller and smaller before the contact. The function ends when the gap is
below a millimeter.

This is known as *conservative advancement*. One word in it is important. If a limit is not
known exactly, it has to be estimated on the *safe* side. The speed is rather too high, and
the gap rather too small. You see this in the function `clearance` of the example, too. It
asks the housing for the distance to 17 balls along each part of the arm, and then subtracts
half of their spacing.

## Common confusions

**"With conformal geometric algebra, spheres are exact."** They are as exact as the
floating-point numbers in them, and these have to carry the squares of the coordinates.

**"The linear solution minimizes the error."** It minimizes *an* error. Ask which one.

**"More beacons are always better."** Four good ones beat eight in a corner. Calculate the
variances before you buy.

**"If two hulls overlap, there is a collision."** There *may* be one. If they do not overlap,
there is none. Hulls are for the quick "no", and what remains needs an exact test.

## Summary

- The equation $X \cdot S = 0$ is linear in the point and in the sphere. Fitting a sphere and
  finding a place are the same problem.
- The linear solution minimizes the wrong error, but it is an excellent start for a better
  one.
- The variances follow from the layout, before anything is measured.
- With a wrong clock, a receiver looks for an event in spacetime. This is linear as well, with
  five unknowns.
- For the final program, vectors are fast, and easier to read than generated conformal code.
- Capsules and trees of balls give the clearance of bodies. A gap and a maximal speed prove
  that there is no collision between two moments.

## Exercises

1. Fit a *circle* to points in space: first a plane through them, then a circle in it. *Hint:*
   subtract the center of the points. The normal of the plane is the axis with the largest
   moment of `Inertia::of_points`. In the plane, `Ball::through` needs one unknown less.

2. Show that $X \cdot S \approx r\varepsilon$ if the point is outside of the sphere by a small
   $\varepsilon$, up to the sign. *Hint:* $\frac12(r^2 - d^2)$ with $d = r + \varepsilon$.

3. One of the beacons measures the echo from a wall, and its distance is 3 m too long. How do
   you find out which one? *Hint:* leave out each of them in turn, and compare the remaining
   errors.

4. Which is the best place for a fifth beacon, if four hang in the corners of the hall?
   *Hint:* write a loop over the candidates, and use `variances`.

5. For two unit lines, check with random numbers that $L_1 \vee L_2$ is the distance times the
   sine of the angle, and that the axis of $L_1 \times L_2$ crosses both. *Hint:* `vee`,
   `commutator`, and `closest_points` with very long segments.

6. The function `check` proves that nothing is touched. Change it so that it proves that the
   arm never comes closer than 50 mm. *Hint:* until when can the gap not have shrunk to 50 mm?

7. The function `check` takes a constant for the speed. Improve it: near the end of the path
   the arm is slow. *Hint:* the limit has to hold for the whole step, not only at its
   beginning. How much may the rates grow in the meantime?
