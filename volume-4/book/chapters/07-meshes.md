# Chapter 7 · Meshes

In Volume 1, Chapter 3, you computed the area of a field from its corners by adding up outer
products. The origin could be anywhere, because the pieces outside of the field canceled.
The same trick works one dimension higher. The volume of a cast part, given as a mesh of
triangles, is a sum with one term for each triangle, and it does not matter where the
origin is.

Much of what engineers want to know about a mesh has this form. Surface, volume, center of
mass, inertia, even whether a point is inside: each is a loop over the triangles that adds
up small products. The products are the ones that this course has been building. And some
things that look harder, the curvature of a surface made of flat pieces, or a derivative on
it, come out of the same triangles.

**In this chapter you will learn:**

- why the oriented areas of a closed surface add up to zero;
- how to compute volume, center of mass and inertia from the triangles alone;
- where the curvature is on a surface made of flat pieces;
- how to take derivatives on a mesh, and use them to smooth it;
- how to decide whether a point is inside, even if the mesh has holes, and how to do it fast.

## Triangles as bivectors

A mesh consists of a list of corners, and a list of triangles that say which corners belong
together:

```rust
/// A surface made of triangles. Seen from outside, the corners of each triangle are
/// listed counterclockwise.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    corners: Vec<Vector3>,
    /// Three places in the list of corners for each triangle.
    triangles: Vec<[usize; 3]>,
}

impl Mesh {
    /// A mesh, or `None` if a triangle refers to a corner that does not exist.
    pub fn new(corners: Vec<Vector3>, triangles: Vec<[usize; 3]>) -> Option<Self> {
        let known = |&place: &usize| place < corners.len();
        let complete = triangles.iter().flatten().all(known);
        complete.then_some(Self { corners, triangles })
    }

    /// The corners.
    pub fn corners(&self) -> &[Vector3] {
        &self.corners
    }

    /// The places of the corners of each triangle.
    pub fn triangles(&self) -> &[[usize; 3]] {
        &self.triangles
    }

    /// The triangles with the positions of their corners.
    pub fn faces(&self) -> impl Iterator<Item = [Vector3; 3]> {
        self.triangles
            .iter()
            .map(|places| places.map(|place| self.corners[place]))
    }
}

/// The oriented area `½ (b - a) ∧ (c - a)` of a triangle.
pub fn area([a, b, c]: [Vector3; 3]) -> Bivector3 {
    (b - a).wedge(c - a) * 0.5
}
```

The corners are stored only once, although each of them belongs to about six triangles. So
neighbors share their corners exactly, and there are no gaps from rounding. The fields are
private because the numbers in the second list have to fit the first one.

The order of the three corners carries information. Seen from outside, they run
counterclockwise. So the bivector

$$
A = \tfrac12\thinspace (\mathbf{b} - \mathbf{a}) \wedge (\mathbf{c} - \mathbf{a})
$$

has everything that one needs to know about a triangle: its size is the area, its direction
is that of the plane, and its orientation tells which side is outside. In vector algebra the
cross product does the same. It is the dual of this bivector, the normal vector with the
length of the area.

Now add up the oriented areas of a *closed* surface. The result is zero:

$$
\sum_{\text{triangles}} A = 0
$$

You can see this by writing out the outer product. The area of one triangle is
$\frac12(\mathbf{a}\wedge\mathbf{b} + \mathbf{b}\wedge\mathbf{c} + \mathbf{c}\wedge\mathbf{a})$,
one term for each edge. The triangle on the other side of an edge passes it in the opposite
direction, and contributes the same term with the opposite sign.

It follows that the sum for an *open* surface depends only on its border. All surfaces with
the same border have the same total area, as an oriented area. Remember this. At the end of
the chapter it will save us most of the work.

The same idea, without the geometry, tests whether a mesh is closed. Each edge must be passed
once in each direction:

```rust
impl Mesh {
    /// The edges that have a triangle on one side only, in the direction of that
    /// triangle.
    ///
    /// The list is empty for a closed surface whose triangles all face the same way.
    pub fn borders(&self) -> Vec<[usize; 2]> {
        let mut edges = BTreeMap::new();
        for &[a, b, c] in &self.triangles {
            for [from, to] in [[a, b], [b, c], [c, a]] {
                // Two neighbors pass their common edge in opposite directions.
                *edges.entry([from.min(to), from.max(to)]).or_insert(0) +=
                    if from < to { 1 } else { -1 };
            }
        }
        let open = edges.into_iter().filter(|(_, sum)| *sum != 0);
        open.map(|([a, b], sum)| if sum > 0 { [a, b] } else { [b, a] })
            .collect()
    }
}
```

## Volume, center, inertia

Connect the three corners of a triangle with the origin. This gives a tetrahedron, and its
volume is a sixth of $\mathbf{a}\wedge\mathbf{b}\wedge\mathbf{c}$. For triangles that turn
their outside away from the origin it is positive, and for the others it is negative. Added
up over a closed surface, everything outside of the body cancels:

$$
V I = \tfrac16 \sum_{\text{triangles}} \mathbf{a}\wedge\mathbf{b}\wedge\mathbf{c}
$$

For the center of mass, weigh each tetrahedron with its own center,
$\frac14(\mathbf{a} + \mathbf{b} + \mathbf{c})$. The fourth corner is the origin.

The inertia needs more: the sum of $m\thinspace (\mathbf{a}\cdot\mathbf{x})\thinspace \mathbf{x}$ over the
whole body, as in Volume 1, Chapter 15. Textbooks solve an integral over the tetrahedron for
this. There is an equivalent statement that is easier to remember. *A solid tetrahedron has
the same mass, the same center and the same inertia as five mass points:* one twentieth of
the mass in each corner, and the remaining four fifths in the center.

```rust
impl Mesh {
    /// The area of the surface.
    pub fn surface(&self) -> f64 {
        self.faces().map(|face| area(face).area()).sum()
    }

    /// The sum of all oriented areas. It is zero for a surface without a border.
    pub fn total_area(&self) -> Bivector3 {
        self.faces().map(area).sum()
    }

    /// The volume inside a closed surface.
    pub fn volume(&self) -> f64 {
        let pieces = self.faces().map(|[a, b, c]| a.wedge(b).wedge(c).xyz / 6.0);
        pieces.sum()
    }

    /// Points with masses that have the same mass, center and inertia as the body
    /// inside, if it has the density 1. Some of the masses are negative.
    pub fn mass_points(&self) -> impl Iterator<Item = (f64, Vector3)> {
        self.faces().flat_map(|[a, b, c]| {
            let mass = a.wedge(b).wedge(c).xyz / 6.0;
            let center = (a + b + c) / 4.0;
            let corners = [Vector3::default(), a, b, c];
            let corners = corners.map(|corner| (mass / 20.0, corner));
            corners.into_iter().chain([(mass * 0.8, center)])
        })
    }

    /// The center of mass of the body inside, or `None` if it has no volume.
    pub fn center(&self) -> Option<Vector3> {
        let (mass, sum) = self
            .mass_points()
            .fold((0.0, Vector3::default()), |(mass, sum), (m, x)| {
                (mass + m, sum + x * m)
            });
        (mass != 0.0).then(|| sum / mass)
    }
}
```

So a mesh turns into a list of mass points, and Volume 2, Chapter 7 already has a function
that finds the principal axes of mass points. Nothing new has to be written. Some of the
masses are negative. The function does not mind, since it only adds.

Is the statement about the five points true? The test compares with a solid box, whose
inertia everybody knows:

```rust
#[test]
fn a_box_has_the_mass_and_inertia_of_a_box() {
    let sides = [2.0, 3.0, 5.0];
    let corner = Vector3::new(7.0, -4.0, 1.0);
    let mesh = cuboid(corner, corner + Vector3::from(sides));
    assert_close!(mesh.volume(), 30.0);
    assert_close!(mesh.surface(), 62.0);
    assert_close!(mesh.total_area(), Bivector3::default());
    let center = mesh.center().expect("the box has a volume");
    assert_close!(center, corner + Vector3::from(sides) / 2.0);

    let around = mesh.mass_points().map(|(mass, x)| (mass, x - center));
    let points: Vec<_> = around.collect();
    let (found, _) = Inertia::of_points(&points).expect("finite numbers");
    let exact = Inertia::of_box(30.0, sides);
    // The axes are found in any order.
    let sorted = |i: Inertia| {
        let mut moments = [i.yz, i.zx, i.xy];
        moments.sort_by(f64::total_cmp);
        Vector3::from(moments)
    };
    assert_close!(sorted(found), sorted(exact));
}
```

> [!WARNING]
> The origin can be anywhere in theory. In practice, keep it close. With coordinates in the
> thousands and a part of the size 1, the volume is a small difference of large numbers, and
> you lose many digits.

## At work: weigh it before it is poured

A lever is to be cast in iron. It has a hub with a bore for a shaft, an arm, and an eye with
a second bore. How heavy will it be, and how does it behave on a shaft that turns 1500 times
per minute?

First we need a mesh. A drawing program would supply it. Here we describe the lever by a
function that tells how deep a point is inside, and is negative in the metal:

```rust
/// How deep inside the lever is a point? Negative inside. All lengths are in
/// centimeters.
fn depth(p: Vector3) -> f64 {
    let flat = Vector2::new(p.x, p.y);
    let small = Vector2::new(12.0, 2.0);
    // A disk with a certain radius and height, around an axis along `e3`.
    let disk = |center: Vector2, radius: f64, half: f64| {
        ((flat - center).length() - radius).max(p.z.abs() - half)
    };
    // The arm: a round bar, thicker at the hub.
    let along = (flat.dot(small) / small.length_squared()).clamp(0.0, 1.0);
    let to_bar = (flat - small * along).length().hypot(p.z);
    let arm = to_bar - (1.5 - 0.5 * along);

    let hub = disk(Vector2::default(), 3.5, 2.0);
    let eye = disk(small, 1.8, 1.2);
    let bores = disk(Vector2::default(), 2.0, 9.0).min(disk(small, 0.8, 9.0));
    // Together, except for the bores.
    hub.min(eye).min(arm).max(-bores)
}
```

Such functions are a pleasant way to describe solids. The minimum of two depths is the union,
the maximum the intersection, and a minus sign turns the inside out. `Mesh::of_solid`
converts this into triangles. It divides space into small cubes and each cube into six
tetrahedra. In every tetrahedron, some corners are inside and some are outside, and only a
few cases remain:

```rust
impl Mesh {
    /// The surface of a solid: `depth` is negative inside and positive outside.
    ///
    /// The space from `low` to `high` is divided into cubes, `cells` along each axis,
    /// and each cube into six tetrahedra. The solid must not touch the border of this
    /// box.
    pub fn of_solid(
        depth: impl Fn(Vector3) -> f64,
        [low, high]: [Vector3; 2],
        cells: [usize; 3],
    ) -> Self {
        let [nx, ny, nz] = cells.map(|n| n + 1);
        let step = |low: f64, high: f64, i: usize, n: usize| {
            low + (high - low) * i as f64 / (n - 1) as f64
        };
        let place = |[i, j, k]: [usize; 3]| {
            Vector3::new(
                step(low.x, high.x, i, nx),
                step(low.y, high.y, j, ny),
                step(low.z, high.z, k, nz),
            )
        };
        let index = |[i, j, k]: [usize; 3]| (i * ny + j) * nz + k;
        let grid = |[nx, ny, nz]: [usize; 3]| {
            let rows = (0..nx).flat_map(move |i| (0..ny).map(move |j| [i, j]));
            rows.flat_map(move |[i, j]| (0..nz).map(move |k| [i, j, k]))
        };
        let points: Vec<_> = grid([nx, ny, nz])
            .map(place)
            .map(|point| (point, depth(point)))
            .collect();

        let (mut corners, mut triangles) = (Vec::new(), Vec::new());
        let mut known = HashMap::new();
        // The corner in which the surface crosses the line between two points of the
        // grid.
        let mut crossing = |[a, b]: [usize; 2]| {
            *known.entry([a.min(b), a.max(b)]).or_insert_with(|| {
                let [(p, x), (q, y)] = [points[a], points[b]];
                corners.push(p + (q - p) * (x / (x - y)));
                corners.len() - 1
            })
        };
        let mut face = |edges: [[usize; 2]; 3]| {
            triangles.push(edges.map(&mut crossing));
        };
        for tetrahedron in grid(cells).flat_map(tetrahedra) {
            let is_inside = |&place: &usize| points[place].1 < 0.0;
            let (inside, outside) = split(tetrahedron.map(index), is_inside);
            match (&inside[..], &outside[..]) {
                (&[a], &[b, c, d]) => face([[a, b], [a, c], [a, d]]),
                (&[a, b, c], &[d]) => face([[a, d], [b, d], [c, d]]),
                (&[a, b], &[c, d]) => {
                    face([[a, c], [a, d], [b, d]]);
                    face([[a, c], [b, d], [b, c]]);
                }
                _ => {}
            }
        }
        Self { corners, triangles }
    }
}
```

One corner is cut off by a triangle, and two are separated from two others by a
quadrilateral, which is two triangles. The order of the corners is chosen so that the outside
is outside. For this, `split` counts swaps, as the engine does for the sign of a blade.

![The mesh of the lever, with 37,788 triangles. The method rounds off the sharp edges by the size of a cell.](../images/ch07-lever.png)

```rust
println!("cells    corners  triangles    mass in g");
const IRON: f64 = 7.2; // grams per cubic centimeter
for n in [1, 2, 4, 8] {
    let lever = mesh(n);
    let (corners, triangles) = (lever.corners().len(), lever.triangles().len());
    let mass = IRON * lever.volume();
    println!("{:5} {corners:10} {triangles:10} {mass:12.1}", 18 * n);
}
```

```text
cells    corners  triangles    mass in g
   18       1002       2004        943.5
   36       4516       9036       1086.4
   72      18892      37788       1114.6
  144      78094     156192       1121.0
```

The mass grows with the number of cells, since the triangles cut the corners of a round
surface. The difference falls to about a quarter with each step. So the true value is about
2 grams above the last one, and the lever weighs 1.12 kg.

```rust
let center = lever.center().ok_or(nothing)?;
println!("center of mass:      {center:.2} cm");
// The shaft in the hub turns with 1500 revolutions per minute. The force that keeps
// the center on its circle, in newtons:
let rate = 1500.0 / 60.0 * TAU;
let mass = IRON * lever.volume() / 1000.0;
let force = mass * rate * rate * center.length() / 100.0;
println!("force on the shaft:  {force:.0} N");

let points: Vec<_> = lever
    .mass_points()
    .map(|(volume, x)| (IRON * volume, x - center))
    .collect();
let (inertia, frame) = Inertia::of_points(&points).ok_or(nothing)?;
println!("principal moments, in g cm²:");
for (moment, plane) in [
    (inertia.yz, Bivector3::E23),
    (inertia.zx, Bivector3::E31),
    (inertia.xy, Bivector3::E12),
] {
    let axis = frame.rotate(plane.dual());
    println!("{moment:9.0}  around {axis:.3}");
}
```

```text
open edges:          0
the areas cancel:    true
curvature in turns:  -2, so 2 bores
center of mass:      2.88 e1 + 0.48 e2 cm
force on the shaft:  809 N
principal moments, in g cm²:
     4399  around 0.986 e1 + 0.164 e2
    26930  around -0.164 e1 + 0.986 e2
    29037  around 1.000 e3
```

The center of mass is almost 3 cm away from the axis of the shaft. At this speed, a force of
809 newtons goes around with it, the weight of a grown person, twenty-five times per second.
The designer will want a counterweight on the other side of the hub. It is good to know this
before the mold is made.

The smallest moment belongs to the axis along the arm, as expected, and the third axis is
exactly perpendicular to the plane of the lever. We did not tell the program about this
symmetry. The third line of the output is the subject of the next section.

## Where the curvature is

A surface made of flat triangles is curved, although each piece is flat. Where is the
curvature? Not in the edges either. Two triangles that share an edge can be unfolded into a
plane without tearing anything. It is in the corners.

![Five triangles meet in a corner. Pressed flat, they leave a gap.](../images/ch07-gap.svg)

Cut the triangles around a corner open and press them flat. If their angles add up to less
than a full turn, there is a gap. This *missing angle* is the curvature that is gathered in
the corner. On a saddle, there is too much material, and the angle is negative.

```rust
/// The angle between two vectors.
fn angle(u: Vector3, v: Vector3) -> f64 {
    u.wedge(v).area().atan2(u.dot(v))
}

impl Mesh {
    /// The curvature that is gathered in each corner of a closed mesh: how much the
    /// angles around it fall short of a full turn.
    pub fn missing_angles(&self) -> Vec<f64> {
        let mut missing = vec![TAU; self.corners.len()];
        for (places, [a, b, c]) in self.triangles.iter().zip(self.faces()) {
            let angles = [
                angle(b - a, c - a),
                angle(c - b, a - b),
                angle(a - c, b - c),
            ];
            for (&place, angle) in places.iter().zip(angles) {
                missing[place] -= angle;
            }
        }
        missing
    }
}
```

The function `angle` takes the two parts of the geometric product
$\mathbf{u}\mathbf{v} = \mathbf{u}\cdot\mathbf{v} + \mathbf{u}\wedge\mathbf{v}$. They are
the cosine and the sine of the angle, times the lengths, and `atan2` needs nothing else. This
is accurate for every angle, which cannot be said of the arc cosine.

Volume 3, Chapter 19 has a different definition of curvature: carry an arrow around a loop,
and see by which angle it comes back turned. It is the same number. If you walk around the
corner across the five flat triangles, the arrow stays parallel all the way, and on arriving
at the first one it has turned by the gap.

What do all missing angles add up to? Each triangle has angles that add up to $\pi$. With
$V$ corners, $E$ edges and $F$ triangles, the sum is $2\pi V - \pi F$. Each triangle has
three edges, and each edge belongs to two triangles, so $3F = 2E$, and

$$
\sum_{\text{corners}} \text{missing angle} = 2\pi\thinspace (V - E + F)
$$

The number in parentheses is that of Euler. It is 2 for everything that has the shape of a
ball, and each hole through the body makes it smaller by 2. You can dent and stretch the
surface as you like. The curvature moves to other corners, and the sum stays. The lever has
$-2$ full turns, and therefore two bores. For a mesh with a hundred thousand triangles, this
is a remarkable thing to find out by adding angles. If a drawing contains a third bore and
the mesh does not, it is noticed here.

## Derivatives on a mesh

A temperature is given in the corners of a mesh. How does heat flow? For this we need the
Laplacian $\nabla^2$ of Volume 3, on a surface. Volume 3, Chapter 3 found it on a square grid:
the sum of the differences to the neighbors. It announced that on triangles there is a
factor that needs some care. Here it is.

The heat that flows along an edge is proportional to the difference of the temperatures. But
how *wide* is the channel that belongs to the edge? In the square grid it was as wide as the
edge is long. In a triangle, the channel of an edge ends at the center of the circle through
the three corners. If you compute its width and divide by the length of the edge, the result
is half the cotangent of the angle that lies opposite:

$$
\frac{\text{width}}{\text{length}} = \frac12 \cot\alpha = \frac12\thinspace \frac{\mathbf{u}\cdot\mathbf{v}}{\lvert\mathbf{u}\wedge\mathbf{v}\rvert}
$$

Here $\mathbf{u}$ and $\mathbf{v}$ are the two sides that start at the opposite corner. The
factor is the quotient of the two parts of $\mathbf{u}\mathbf{v}$. No angle has to be
computed for it.

```rust
impl Mesh {
    /// The Laplacian of a field that is given by its values in the corners.
    ///
    /// Works for numbers as well as for vectors. In a corner that belongs to no
    /// triangle, or to one without area, the result is not a number.
    ///
    /// # Panics
    ///
    /// If there are fewer values than corners.
    pub fn laplacian<V>(&self, values: &[V]) -> Vec<V>
    where
        V: Copy + Default,
        V: std::ops::Add<Output = V> + std::ops::Sub<Output = V>,
        V: std::ops::Mul<f64, Output = V>,
    {
        let mut flows = vec![(V::default(), 0.0); self.corners.len()];
        for (&[i, j, k], face) in self.triangles.iter().zip(self.faces()) {
            let share = area(face).area() / 3.0;
            let [a, b, c] = face;
            for ([p, q, r], [near, far, tip]) in [
                ([i, j, k], [a, b, c]),
                ([j, k, i], [b, c, a]),
                ([k, i, j], [c, a, b]),
            ] {
                // The scalar part over the area part of the product of two sides.
                let (u, v) = (near - tip, far - tip);
                let cotangent = u.dot(v) / u.wedge(v).area();
                let flow = (values[q] - values[p]) * (0.5 * cotangent);
                flows[p].0 = flows[p].0 + flow;
                flows[q].0 = flows[q].0 - flow;
                flows[r].1 += share;
            }
        }
        flows
            .into_iter()
            .map(|(flow, area)| flow * (1.0 / area))
            .collect()
    }
}
```

Each triangle handles its three edges. At the end, each corner divides what has arrived by
its area, a third of the triangles around it. In square grids all cotangents are 1 or 0, and
the old formula reappears.

The function accepts numbers and vectors. Let us give it a strange field: the *positions* of
the corners. The Laplacian of a position is a vector that points to where the neighbors are,
on average. On a flat piece of the surface it is zero. On a curved one it points inward, and
its length is the sum of the curvatures in two perpendicular directions. A ring has
simple formulas for all of this:

```text
            missing angle / area       length of the Laplacian
corner        mesh     formula           mesh     formula
outside      0.529       0.529          1.798       1.799
on top       0.000       0.000          1.430       1.429
inside      -1.097      -1.099          0.661       0.659
the missing angles cancel: true
```

The first pair of columns is the curvature of the last section, divided by the area, and is
positive outside, zero on top, and negative in the inner part of the ring, where the surface
is a saddle. The second pair is the length of the Laplacian. The mesh has 5760 corners, and
the numbers agree to about three parts in a thousand.

This vector has a use. A soap film pulls exactly in this direction, because it wants to
become smaller. If the corners of a noisy scan give way to this pull a little, the noise
disappears first, since the small bumps have the largest curvature:

```rust
let mut random = Random::new(10);
let rough = mesh.corners().iter();
let rough = rough.map(|&p| p + random.vector3() * 0.002).collect();
let mut scan = Mesh::new(rough, mesh.triangles().to_vec()).ok_or(missing)?;
println!("\nstep   error of the corners   surface    volume");
for step in 0..=20 {
    if step % 5 == 0 {
        let (surface, volume) = (scan.surface(), scan.volume());
        println!(
            "{step:4} {:22.5} {surface:9.3} {volume:9.3}",
            roughness(&scan)
        );
    }
    let pull = scan.laplacian(scan.corners());
    let moved = scan.corners().iter().zip(pull).map(|(&p, l)| p + l * 2e-4);
    scan = Mesh::new(moved.collect(), scan.triangles().to_vec()).ok_or(missing)?;
}
```

```text
step   error of the corners   surface    volume
   0                0.01156    56.837    19.285
   5                0.00788    55.668    19.209
  10                0.00638    55.231    19.131
  15                0.00614    54.994    19.053
  20                0.00667    54.822    18.974
```

After ten steps, the error has fallen to nearly half. After twenty it is growing again. The
ring itself has begun to shrink, and the volume shows it. There is no way to know from the
surface alone what is noise and what is shape. So stop early.

## Inside or outside

Is a point inside the part? The usual method sends a ray from the point in any direction, and
counts how often it crosses the surface. An odd number means inside. This is quick to
program:

```rust
/// The usual test: count how often a ray to the outside crosses the surface.
fn crossings_say_inside(mesh: &Mesh, at: Vector3) -> bool {
    let ray = Ray {
        origin: at,
        direction: Vector3::new(0.62, 0.35, 0.71),
    };
    let hits = mesh.faces().filter_map(|face| ray.to_triangle(face));
    hits.filter(|&distance| distance > 0.0).count() % 2 == 1
}
```

It relies on every single triangle being there. Scans have holes, where the scanner could not
look. A ray that leaves through a hole counts one crossing too few, and the answer is the
opposite of the truth.

Volume 3, Chapter 2 had a better idea: add up the *solid angles* under which the triangles
are seen from the point. From inside a closed surface, one sees metal in all directions, and
the angles add up to $4\pi$. From outside, the front and the back cancel, and the sum is
zero. Divided by $4\pi$ it is the *winding number*. Alec Jacobson, Ladislav Kavan and Olga
Sorkine-Hornung showed how well this works for damaged meshes, in *Robust Inside-Outside
Segmentation using Generalized Winding Numbers* (2013):

```rust
/// The solid angle under which a triangle is seen from the origin, with a sign.
pub fn solid_angle([a, b, c]: [Vector3; 3]) -> f64 {
    let (x, y, z) = (a.length(), b.length(), c.length());
    let volume = a.wedge(b).wedge(c).xyz;
    let rest = x * y * z + a.dot(b) * z + b.dot(c) * x + c.dot(a) * y;
    2.0 * volume.atan2(rest)
}

impl Mesh {
    /// How often the surface surrounds a point: 1 inside of a closed surface, 0
    /// outside.
    pub fn winding(&self, at: Vector3) -> f64 {
        let seen = self.faces().map(|face| face.map(|corner| corner - at));
        seen.map(solid_angle).sum::<f64>() / (2.0 * TAU)
    }
}
```

The formula for one triangle stems from A. van Oosterom and J. Strackee, *The Solid Angle of
a Plane Triangle* (1983). Its numerator is an outer product, and the denominator is made of
inner products. The test shows what they have to do with each other. Take the three rotors
that turn $\mathbf{a}$ to $\mathbf{b}$, $\mathbf{b}$ to $\mathbf{c}$, and $\mathbf{c}$ back
to $\mathbf{a}$. Their product brings $\mathbf{a}$ back to its place, and turns everything
around it, by exactly the solid angle:

```rust
#[test]
fn an_arrow_carried_around_a_triangle_turns_by_the_solid_angle() {
    let mut random = Random::new(58);
    for _ in 0..100 {
        let [a, b, c] = [(); 3].map(|()| {
            let direction = random.vector3().normalized();
            direction.unwrap_or(Vector3::E1)
        });
        let turn = |from, to| Rotor3::between(from, to).expect("not opposite");
        let around = turn(c, a) * turn(b, c) * turn(a, b);
        let expected = Rotor3::exp(a.plane() * solid_angle([a, b, c]));
        // A rotor and its negative are the same rotation.
        let (x, y) = (random.vector3(), random.vector3());
        assert_close!(around.rotate(x), expected.rotate(x));
        assert_close!(around.rotate(y), expected.rotate(y));
    }
}
```

It is the arrow again, carried around a triangle, this time on a sphere.

If a triangle is missing, the sum changes a little: by the solid angle of the hole. Instead
of 1 and 0 one gets 0.97 and 0.02, and the decision is still clear.

## From far away, only the border counts

The method has a price. Every point has to ask every triangle, with one arctangent for each.
A scan with a million triangles and a million points would take hours.

Look at a group of neighboring triangles from far away. You do not see the details. The solid
angle of a small piece of surface is its area, as it appears from the direction of the
point, divided by the square of the distance. For the whole group we need the sum of the
oriented areas, and we know this sum. It depends only on the border. All the bumps inside of
the group cancel *exactly*, before any distance comes into play.

So sort the triangles into a tree. The whole mesh is one group. It is cut into two halves,
each of them again, until eight triangles remain. Each group stores its total area:

```rust
/// The triangles of a mesh in groups of neighbors, to find winding numbers quickly.
#[derive(Clone, Debug)]
pub struct Cluster {
    /// The sum of the oriented areas.
    area: Bivector3,
    /// The middle of the group, and the largest distance of a corner from it.
    center: Vector3,
    radius: f64,
    content: Content,
}

#[derive(Clone, Debug)]
enum Content {
    Faces(Vec<[Vector3; 3]>),
    Halves(Box<[Cluster; 2]>),
}

impl From<&Mesh> for Cluster {
    fn from(mesh: &Mesh) -> Self {
        Self::of(mesh.faces().collect())
    }
}

impl Cluster {
    fn of(mut faces: Vec<[Vector3; 3]>) -> Self {
        let zero = Bivector3::default();
        let sum = faces.iter().copied().map(area).fold(zero, |s, a| s + a);
        // The middle, where large triangles count more.
        let (total, middle) = faces.iter().fold(
            (f64::MIN_POSITIVE, Vector3::default()),
            |(total, middle), &face| {
                let ([a, b, c], size) = (face, area(face).area());
                (total + size, middle + (a + b + c) * (size / 3.0))
            },
        );
        let center = middle / total;
        let from_center = faces.iter().flatten().map(|&p| p - center);
        let radius = from_center.clone().map(Vector3::length).fold(0.0, f64::max);
        let content = if faces.len() <= 8 {
            Content::Faces(faces)
        } else {
            // Cut the group in half across its longest direction.
            let extent = from_center.fold(Vector3::default(), |e, d| {
                Vector3::new(e.x.max(d.x.abs()), e.y.max(d.y.abs()), e.z.max(d.z.abs()))
            });
            let axis = [Vector3::E1, Vector3::E2, Vector3::E3]
                .into_iter()
                .max_by(|a, b| a.dot(extent).total_cmp(&b.dot(extent)))
                .unwrap_or(Vector3::E1);
            let place = |[a, b, c]: &[Vector3; 3]| (*a + *b + *c).dot(axis);
            faces.sort_by(|a, b| place(a).total_cmp(&place(b)));
            let far = faces.split_off(faces.len() / 2);
            Content::Halves(Box::new([Self::of(faces), Self::of(far)]))
        };
        Self {
            area: sum,
            center,
            radius,
            content,
        }
    }

    /// The winding number, and how many groups and triangles were asked for it.
    pub fn winding(&self, at: Vector3) -> (f64, usize) {
        let to_center = self.center - at;
        let distance = to_center.length();
        if distance > 3.0 * self.radius {
            // From far away, only the total area counts.
            let flow = to_center.dot(self.area.dual()) / distance.powi(3);
            return (flow / (2.0 * TAU), 1);
        }
        match &self.content {
            Content::Faces(faces) => {
                let seen = faces.iter().map(|face| face.map(|corner| corner - at));
                let angle: f64 = seen.map(solid_angle).sum();
                (angle / (2.0 * TAU), faces.len())
            }
            Content::Halves(halves) => {
                let [(a, m), (b, n)] = halves.each_ref().map(|half| half.winding(at));
                (a + b, m + n)
            }
        }
    }
}
```

If a point is farther away than three times the radius of the group, one inner product is the
answer for the entire group. If not, ask the two halves. Physicists know this trick from the
simulation of galaxies, where distant stars are combined in the same way. For meshes it
comes from Gavin Barill, Neil G. Dickson, Ryan Schmidt, David I. W. Levin and Alec Jacobson,
*Fast Winding Numbers for Soups and Clouds* (2018).

The program takes a ring with 35,000 triangles, removes a part of them at random, and asks
for 2000 points whether they are inside:

```text
missing   wrong by counting   wrong by winding   triangles or groups asked
    0 %               2                  2            278 of 34808
    1 %               9                  2            282 of 34449
    5 %              56                  2            302 of 33037
   20 %             225                  2            281 of 27872
```

Two points are misjudged from the beginning, since they are closer to the surface than the
triangles are to the true ring. Counting crossings is wrong more and more often, for every
ninth point in the end. The winding number does not notice anything, even when every fifth
triangle is missing. And for each point the tree asked about one percent of the
triangles.

If triangles are missing everywhere, all numbers become smaller by their share. The program
takes this into account in its threshold. For a scan with *one* large hole, the threshold
stays at ½, and points close to the hole are truly undecidable. Nobody knows where the
surface would have been.

## Common confusions

**"The sum of the areas is zero, so the mesh is closed."** The other way round. A closed mesh
has the sum zero. Two holes with opposite borders cancel as well. `borders` gives the real
answer.

**"The negative volumes are an error."** They are the reason why the method works. Without the
sign one would have to know what is visible from the origin.

**"Curvature is a property of the edges, that is where the surface bends."** It bends there,
but you can undo this without stretching. A cylinder of paper is the best example. It is bent
everywhere, and rolls out flat.

**"A finer mesh gives a better curvature."** Of a smooth surface, yes. In a scan with noise it
gets worse, since the noise stays the same and the triangles get smaller. Then the angles
consist mostly of noise.

## Summary

- An oriented triangle is a bivector. For a closed surface these areas add up to zero, and
  for an open one to a sum that depends only on the border.
- Volume, center of mass and inertia are sums over tetrahedra with a sign. Each tetrahedron
  can be replaced by five mass points.
- The curvature of a mesh is in its corners, as a missing angle. The sum over a closed surface
  is $2\pi(V - E + F)$ and counts the holes.
- The Laplacian on a mesh uses cotangents, the quotient of the two parts of the geometric
  product. Applied to the positions, it gives the direction in which the surface shrinks.
- The winding number tells inside from outside, and tolerates holes. Groups of distant
  triangles can be replaced by their total area.

## Exercises

1. Compute the volume of the tetrahedron with the corners $0$, $\mathbf{e}_1$,
   $\mathbf{e}_2$ and $\mathbf{e}_3$ with the formula for meshes. How many of the four terms
   are different from zero? *Hint:* move the origin to $(1, 1, 1)$ and compute it again.

2. Show for the unit tetrahedron along the axes that the five mass points give the right
   center. Then check one entry of the inertia, the sum of $m\thinspace x^2$. *Hint:* the integral of
   $x^2$ over this tetrahedron is $\frac1{60}$, and its volume is $\frac16$.

3. A cube has eight corners. What is the missing angle in each, and do they add up to
   $4\pi$? *Hint:* three right angles meet there. It does not matter how the sides are
   divided into triangles.

4. Add a counterweight to the lever, a disk on the other side of the hub, and choose its
   radius so that the center of mass is on the axis. *Hint:* `depth` needs one more `disk`.
   Search with the bisection of a calculation that returns the coordinate along the arm.

5. Let heat flow over the ring: 100° in one corner and 0° elsewhere, and in each step add a
   small multiple of the Laplacian. Show that the total heat stays the same. *Hint:* the total
   is the sum of temperature times share of the area. What leaves one corner arrives in
   another. If the steps are too large, the temperatures explode.

6. Cut a large hole into the ring instead of many small ones, by removing all triangles with
   $x > 2.4$. Print the winding number along a line that leads through the hole. Where would
   you draw the border? *Hint:* the surface where the winding number is ½ closes the hole in
   a smooth way.
