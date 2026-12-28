# Chapter 2 · The Fundamental Theorem

How many people are in a museum? You can walk through all rooms and count them. Or you can
stand at the entrance and count who comes in and who goes out. Nobody would post a guard at
every door *between* the rooms. A visitor who leaves one room enters the next, and for the
museum as a whole nothing has changed.

This is the idea of the chapter, and it is all of it. What happens inside a region, added
up, equals what passes through its boundary, because everything between two neighboring
parts cancels. For a function on a line, the sentence is the fundamental theorem of
calculus. For fields, textbooks have several theorems of this kind, with the names of Gauss,
Green, Stokes and Cauchy. With $\nabla$ there is one.

**In this chapter you will learn:**

- one theorem that connects $\nabla F$ inside a region with $F$ on its boundary;
- why neighboring cells cancel, and why this is almost the whole proof;
- how the theorems of Green, Gauss, Stokes and Cauchy are contained in it;
- how a field with $\nabla F = 0$ can be calculated from its values on the boundary;
- how $\nabla$ is inverted, and what this has to do with the inverse square law;
- how to find a leak in a surface without looking at it.

## One small box

Take a small box in space with edges along the axes and the sides $a$, $b$ and $c$. What is
the integral of $\nabla F$ over the box? The first term of $\nabla F$ is
$\mathbf{e}_1\thinspace \partial F/\partial x$. Integrate it along $x$ first. The integral of a
derivative is the difference at the two ends, that is, on the two walls that are
perpendicular to $\mathbf{e}_1$:

$$
\int \mathbf{e}_1 \frac{\partial F}{\partial x}\thinspace dx = \mathbf{e}_1\thinspace F_{\text{right}} - \mathbf{e}_1\thinspace F_{\text{left}}
$$

Look at the factors in front of $F$. On the right wall it is $\mathbf{e}_1$, on the left
wall $-\mathbf{e}_1$. In both cases it is the unit vector $\mathbf{n}$ that is perpendicular
to the wall and points *out* of the box. The other two terms of $\nabla F$ do the same for
the other four walls. With the remaining integrals over the area of each wall, the result
for the box is

$$
\int_{\text{box}} \nabla F\thinspace dV = \oint_{\text{walls}} \mathbf{n}\thinspace F\thinspace dA
$$

The circle on the integral sign says that the walls enclose the box completely. Nothing has
been approximated, and $F$ may have values of any grade.

## Many boxes

Now put two boxes side by side and add their equations. On the wall between them, both have
the same field $F$, but the normal vectors are opposite, since what is outside for one box
is inside for the other. The two contributions cancel. What remains is the outer wall of
both together.

![On the left, seven cells with their normal vectors. Two neighbors have opposite normal vectors on their common side. On the right, what remains when all sides that occur twice have canceled.](../images/ch02-cells.svg)

So the equation holds for every region that is made of boxes. A region with a curved
boundary can be approximated by small boxes. That the steps along a slanted wall do no harm
is not obvious, because the staircase does not get shorter when the steps get smaller. (What
saves us is the normal vector. The steps of a small staircase, added up as vectors
$\mathbf{n}\thinspace dA$, give the same vector as the slanted wall that they replace.) A full proof
takes care of this. We take the result, test it, and use it for the rest of the course:

$$
\int_V \nabla F\thinspace dV = \oint_{\partial V} \mathbf{n}\thinspace F\thinspace dA
$$

This is the **fundamental theorem of geometric calculus**, in the form that we need most.
The symbol $\partial V$ means the boundary of the region $V$. In the plane, $dV$ is a small
area and $dA$ a small length, and in $n$ dimensions the formula is the same.

It is also the best answer to the question what $\nabla F$ *is*. Take a very small region
and divide by its volume. Then the derivative at a point is the sum of $\mathbf{n}\thinspace F$ over
a small surface around it, per volume. There are no axes in this definition.

## Four famous names

The equation contains a number, a vector and so on, for every grade that occurs. Read the
grades one by one, and you will meet old friends.

**A line.** In one dimension, the region is an interval, the boundary has two points, and
$\mathbf{n}$ is $\mathbf{e}_1$ at one end and $-\mathbf{e}_1$ at the other. Divide by
$\mathbf{e}_1$, and this is the fundamental theorem of calculus.

**Gauss.** Let $F = \mathbf{v}$ be a field of vectors. The number in
$\mathbf{n}\thinspace \mathbf{v}$ is $\mathbf{n} \cdot \mathbf{v}$, the flow through the wall:

$$
\int_V \nabla \cdot \mathbf{v}\thinspace dV = \oint_{\partial V} \mathbf{n} \cdot \mathbf{v}\thinspace dA
$$

What the springs inside produce must flow out. In Chapter 1 we used this for the air that
rises over a low-pressure area.

**The other half.** The bivectors of the same equation have no famous name:
$\int \nabla \wedge \mathbf{v}\thinspace dV = \oint \mathbf{n} \wedge \mathbf{v}\thinspace dA$. In the plane,
however, they are the theorem of **Green**, as we will see next. If $F = f$ is a field of
numbers, the equation says $\int \nabla f\thinspace dV = \oint \mathbf{n}\thinspace f\thinspace dA$. With the pressure
in the place of $f$, this is the principle of Archimedes. The pressure pushes against the
surface of a body with $-\mathbf{n}\thinspace p$, and all this pushing together is the integral of
$-\nabla p$ over the inside, the weight of the water that would be there.

### Walking around

In the plane, the boundary is a path. We may walk along it counterclockwise in small steps
$d\mathbf{x}$, and then the region is always on our left. The outward normal is on the
right. How do we get it from the step? In the plane, $I\thinspace \mathbf{t}$ is the vector
$\mathbf{t}$ turned by a right angle clockwise. (Test it:
$I\thinspace \mathbf{e}_2 = \mathbf{e} _{12}\mathbf{e}_2 = \mathbf{e}_1$, which is correct for the
point furthest to the right, where we walk up.) So $\mathbf{n}\thinspace ds = I\thinspace d\mathbf{x}$, and
the theorem becomes

$$
I \oint d\mathbf{x}\thinspace F = \int \nabla F\thinspace dA
$$

For a field of vectors, the bivector part of this equation is
$I \oint d\mathbf{x} \cdot \mathbf{v} = \int \nabla \wedge \mathbf{v}\thinspace dA$. The left side is
the circulation, how much of the flow goes along with us. This is Green's theorem, and it is
what we saw at the whirlpool in Volume 1, Chapter 21: around the disk, the circulation was
the rotation times the area.

**Cauchy.** If $f$ is a complex function with $\nabla f = 0$, then
$\oint d\mathbf{x}\thinspace f = 0$. Multiply by $\mathbf{e}_1$ from the left, and with
$z = \mathbf{e}_1\mathbf{x}$ this is $\oint f\thinspace dz = 0$, the first theorem of every course on
complex analysis.

### Stokes: surfaces in space

A wire is bent to a closed curve in space, and a soap film hangs in it. The theorem of **Stokes**
is Green's theorem for such a bent surface. Cut it into small flat pieces and apply the
theorem in the plane of each one. The steps along the inner edges cancel as before. Each
small piece has its own unit bivector $B$, turning the way we walk, and it notices only the
part of the rotation that lies in its own plane:

$$
\oint d\mathbf{x} \cdot \mathbf{v} = \int (\nabla \wedge \mathbf{v}) \cdot \tilde{B}\thinspace dA
$$

($\tilde B$ is the reverse, because $B\tilde B = 1$.) The left side knows only the wire. So
the right side is the same for *every* surface that hangs in it. Blow at the soap film, and
the integral does not change. In Chapter 5, this observation will force Maxwell to add a
term to the laws of electricity.

## The program

A program cannot prove the theorem, but it catches wrong signs and wrong factors. A region
is a list of small pieces inside and a list of small pieces of the boundary:

```rust
/// A region, cut into small pieces.
struct Region<A: Algebra> {
    /// The middle of each piece, and its size.
    inside: Vec<(Multivector<A>, f64)>,
    /// The middle of each piece of the boundary, and its normal times its size.
    boundary: Vec<(Multivector<A>, Multivector<A>)>,
}
```

```rust
impl<A: Nondegenerate> Region<A> {
    /// The integral of `∇F` over the inside.
    fn inside(&self, field: Field<A>) -> Multivector<A> {
        let pieces = self.inside.iter();
        pieces
            .map(|&(x, size)| vector_derivative(field, x) * size)
            .sum()
    }

    /// The integral of `n F` over the boundary.
    fn boundary(&self, field: Field<A>) -> Multivector<A> {
        let pieces = self.boundary.iter();
        pieces.map(|&(x, normal)| normal * value_at(field, x)).sum()
    }
}
```

There are three regions: a square, a disk, and a ball. The ball is the interesting one:

```rust
/// The ball with the radius 1.
///
/// A ring of the sphere has the same area as a ring of the cylinder around it, so equal
/// steps of the height give equal areas.
fn ball(n: u32) -> Region<G3> {
    let directions = parts(-1.0, 1.0, 2 * n).flat_map(|(z, dz)| {
        let r = (1.0 - z * z).sqrt();
        parts(0.0, TAU, 4 * n)
            .map(move |(a, da)| (vector(&[r * a.cos(), r * a.sin(), z]), dz * da))
    });
    let inside = directions.clone().flat_map(|(u, size)| {
        parts(0.0, 1.0, n).map(move |(r, dr)| (u * r, r * r * dr * size))
    });
    Region {
        inside: inside.collect(),
        boundary: directions.map(|(u, size)| (u, u * size)).collect(),
    }
}
```

The field is a polynomial of degree five that is as irregular as possible, so that nothing
is zero by symmetry:

```rust
/// A field of vectors with no symmetry worth mentioning.
fn field<A: Algebra>(x: Multivector<A, Dual>) -> Multivector<A, Dual> {
    let [e1, e2] = [0, 1].map(Multivector::basis);
    (x * e1 * x + x + e2) * (x * x * x * (e1 + e2)).scalar()
}
```

```text
a square
   4  difference 0.23750
   8  difference 0.05956
  16  difference 0.01490
      ∇F inside     9.850 + 5.690 e12
      n F outside   9.862 + 5.697 e12
a disk
   4  difference 0.47835
   8  difference 0.12101
  16  difference 0.03034
      ∇F inside     6.262 + 6.262 e12
      n F outside   6.283 + 6.283 e12
a ball
   4  difference 0.96345
   8  difference 0.24479
  16  difference 0.06144
      ∇F inside     8.339 + 8.337 e12
      n F outside   8.382 + 8.382 e12
```

Both sides agree, for the number and for the bivector. The remaining difference is the error
of the sums, not of the theorem. The pieces are replaced by their middle points, and an
error of this kind falls by a factor of four when the pieces become half as large. That is
exactly what the column shows. If it fell more slowly, or stopped falling, we would look for
a mistake. The number for the square can be calculated by hand, a page of integrals of
polynomials: it is $148/15 = 9.8667$.

For Stokes, the program takes a dome over the unit circle, once flat, once with the height
1, and once with the height 3:

```rust
/// The rotation of a flow through a dome over the unit circle, and the flow around it.
///
/// The dome is stretched to the given height, and a flat disk has the height 0.
fn dome(height: f64, flow: Field<G3>) -> [f64; 2] {
    let n = 60;
    let point = |r: f64, a: f64| {
        vector::<G3>(&[r * a.cos(), r * a.sin(), height * (1.0 - r * r)])
    };
    let through = parts(0.0, 1.0, n)
        .flat_map(|(r, dr)| parts(0.0, TAU, n).map(move |(a, da)| (r, dr, a, da)))
        .map(|(r, dr, a, da)| {
            let outward = point(r + dr / 2.0, a) - point(r - dr / 2.0, a);
            let around = point(r, a + da / 2.0) - point(r, a - da / 2.0);
            let rotation = vector_derivative(flow, point(r, a)).grade(2);
            // How much of the rotation lies in this small piece of the dome.
            rotation.scalar_product(outward.wedge(around).reverse())
        });
    let along = parts(0.0, TAU, 720).map(|(a, da)| {
        let step = point(1.0, a + da / 2.0) - point(1.0, a - da / 2.0);
        step.scalar_product(value_at(flow, point(1.0, a)))
    });
    [through.sum(), along.sum()]
}
```

```text
height of the dome   rotation through it   flow around the edge
                 0                 6.279                  6.283
                 1                 6.278                  6.283
                 3                 6.277                  6.283
```

The rotation is different at every point of the three domes, and so is their area. The sum
is always the flow around the edge, which is $2\pi$ for this field.

## A field from its boundary

If the theorem says that inside and boundary know so much about each other, how far does it
go? Suppose that $\nabla F = 0$ inside a region, and that we know $F$ on the boundary only.
Do we know $F$ inside?

We need a second field to ask the question with. Chapter 1 has it ready:

$$
G(\mathbf{x}) = \frac{\mathbf{x} - \mathbf{y}}{|\mathbf{x} - \mathbf{y}|^n}
$$

It is the inverse square law around the point $\mathbf{y}$ where we want to know $F$, and
its derivative is zero everywhere except at $\mathbf{y}$. Now consider $G\thinspace \mathbf{n}\thinspace F$ on
the boundary, with the normal vector between the two fields. The argument with the boxes
works as before, but $\nabla$ now stands between $G$ and $F$ and differentiates both. The
derivatives of $F$ give $G\thinspace (\nabla F) = 0$, and those of $G$ give zero as well, because
$\nabla G = 0$ holds from the other side too (reverse the equation). So the integral of
$G\thinspace \mathbf{n}\thinspace F$ over the boundary of *any* region is zero, as long as $\mathbf{y}$ is not
inside.

If $\mathbf{y}$ is inside, cut a small ball around it out of the region.

![A region with a small hole around the point y. On the hole, the outward normal vectors point toward y.](../images/ch02-cut.svg)

The region with the hole has two boundaries, and the sum of both integrals is zero. On the
small sphere with the radius $r$, $G$ is $1/r^{n-1}$ times the unit vector away from
$\mathbf{y}$, and $\mathbf{n}$ is the unit vector toward it. The product is $-1/r^{n-1}$.
The area of the sphere is $S r^{n-1}$, where $S$ is the size of the unit sphere: $2\pi$ in
the plane and $4\pi$ in space. The radius cancels, and the contribution of the hole is
$-S\thinspace F(\mathbf{y})$ if the hole is small. So

$$
F(\mathbf{y}) = \frac{1}{S} \oint_{\partial V} \frac{\mathbf{x} - \mathbf{y}}{|\mathbf{x} - \mathbf{y}|^n}\thinspace \mathbf{n}\thinspace F(\mathbf{x})\thinspace dA
$$

The boundary values determine everything inside. In the plane, this is Cauchy's integral
formula, the deepest result of a first course on complex analysis. In space it is a theorem
that complex numbers cannot express, and the proof is the same.

### The inverse of ∇

What if $\nabla F$ is not zero inside, but a known field $J$? Then the term
$G\thinspace (\nabla F) = G\thinspace J$ survives in the integral over the inside. We only have to subtract
it:

$$
F(\mathbf{y}) = \frac{1}{S} \int_V \frac{\mathbf{y} - \mathbf{x}}{|\mathbf{y} - \mathbf{x}|^n}\thinspace J(\mathbf{x})\thinspace dV + \text{the boundary integral above}
$$

(The minus sign has turned $\mathbf{x} - \mathbf{y}$ around.) If $J$ is limited to some
region and $F$ becomes small enough far away, take a very large region, and the boundary
integral vanishes. This formula solves $\nabla F = J$. *The operator* $\nabla$ *has an
inverse*, and the inverse is a sum over all sources, each with the field
$\mathbf{r}/|\mathbf{r}|^n$ around it. If $J$ is the density of charge, the formula is
Coulomb's law, and if it is a current, the formula is the law of Biot and Savart. In Chapter
4 both will be one line of code.

The divergence alone has no such inverse. If you know only $\nabla \cdot \mathbf{v}$, you
can add any flow in circles, and nothing changes. The same is true for the rotation alone.
Only together do they determine the field.

## At work: looking inside

**Physics.** A program with two fields, both without a derivative in the region of interest.
In the plane it is the flow around a corner, in space the gravity of two masses that stand
outside of the unit sphere:

```rust
/// The flow around a corner: `z³`, times a constant vector.
fn plane_flow(x: Multivector<G2, Dual>) -> Multivector<G2, Dual> {
    let z = Multivector::basis(0) * x;
    z * z * z * Multivector::basis(1)
}

/// The gravity of two masses outside of the sphere.
fn gravity(x: Multivector<G3, Dual>) -> Multivector<G3, Dual> {
    let e = |i, size| constant(Multivector::basis(i) * size);
    let pull = |mass: f64, place: Multivector<G3, Dual>| {
        let to_mass = place - x;
        let r = to_mass.norm_squared().sqrt();
        to_mass * (Dual::from(mass) / (r * r * r))
    };
    pull(8.0, e(0, 2.0) + e(1, 1.0)) + pull(3.0, e(2, -1.5))
}
```

The function `rebuild` sees these fields only on the boundary, at the points of a circle or
a sphere:

```rust
/// The field `x / |x|ⁿ` around a point, whose vector derivative is zero everywhere
/// else.
///
/// `n` is the dimension of the space, 2 or 3.
fn source<A: Algebra, const N: i32>(x: Multivector<A>) -> Multivector<A> {
    x / x.norm_squared().sqrt().powi(N)
}
```

```rust
/// Pieces of a unit circle or unit sphere: a point, which is also the normal, and a
/// size.
type Boundary<A> = Vec<(Multivector<A>, f64)>;

/// The field at a point, from the values on the boundary only.
fn rebuild<A: Algebra, const N: i32>(
    field: Field<A>,
    boundary: &Boundary<A>,
    at: Multivector<A>,
) -> Multivector<A> {
    let whole: f64 = boundary.iter().map(|(_, size)| size).sum();
    boundary
        .iter()
        .map(|&(x, size)| {
            let normal = x;
            source::<A, N>(x - at) * normal * value_at(field, x) * (size / whole)
        })
        .sum()
}
```

```text
in the plane    0.297000 e1 + 0.054000 e2
     8 points   0.285832 e1 + 0.058286 e2
    16 points   0.297293 e1 + 0.053585 e2
    32 points   0.297000 e1 + 0.053999 e2
    64 points   0.297000 e1 + 0.054000 e2
for a point outside: 0
```

Thirty-two points on the circle give the flow inside with five correct digits. For a point *outside*
the circle, the same sum is zero. The point is not in the region, nothing needs to be cut
out, and the boundary integral vanishes. A sum that answers "what is the field here?"
answers "are you inside?" as well.

In space, the approach is slower. The points on the circle are perfectly regular, and for
such points the errors cancel almost completely. Our points on the sphere are not so lucky,
and the error falls only by a factor of four for four times as many points:

```text
in space        1.0614 e1 + 0.9815 e2 - 1.8338 e3
   200 points   1.1519 e1 + 0.9842 e2 - 1.6648 e3 + 0.0001 e123
   800 points   1.0922 e1 + 0.9822 e2 - 1.7741 e3
  3200 points   1.0703 e1 + 0.9817 e2 - 1.8163 e3
 12800 points   1.0637 e1 + 0.9816 e2 - 1.8292 e3
```

This is not a toy. Satellites measure the gravity of the Earth in their orbit and calculate
it for other heights, because there is no mass in between. Geologists fly over a landscape
with a magnetometer, measure at one height, and calculate the field at a greater height,
where small stones no longer hide the large structures below. The formula has a warning
built in as well. In the region without sources, the calculation is safe, since a sum over a
surface smooths the errors of the sensors. Continuing the field the other way, toward its
sources, amplifies every error.

## At work: is this model watertight?

**Computer science.** A 3D printer gets a model as a list of triangles. If one triangle is
missing, the printer does not know what is inside and may fill the room with plastic. How do
we test a list of a million triangles?

Take the constant field $F = 1$ in our formula. Its derivative is zero, so for a closed
surface

$$
\frac{1}{4\pi} \oint \frac{\mathbf{x} - \mathbf{y}}{|\mathbf{x} - \mathbf{y}|^3}\thinspace \mathbf{n}\thinspace dA
$$

is 1 for a point $\mathbf{y}$ inside and 0 outside. For a single piece of the surface, the
number in this product is the part of the sky that the piece covers, seen from $\mathbf{y}$.
It is called the *solid angle*, and the whole sky has $4\pi$. So the statement is not
surprising. From inside, the surface covers the whole sky. From outside, every direction
that enters the body also leaves it, and the front and the back cancel.

For a triangle there is a formula without an integral, published by van Oosterom and
Strackee in 1983. The number and the trivector that three vectors can form are like the
cosine and the sine of half the solid angle:

```rust
/// The part of the sky that a triangle covers, seen from a point. The whole sky is
/// `4π`.
///
/// It is positive if the corners turn counterclockwise when seen from outside.
fn solid_angle(triangle: Triangle, from: Vector3) -> f64 {
    let [a, b, c] = triangle.map(|corner| corner - from);
    let volume = a.wedge(b).wedge(c).xyz;
    let number = a.length() * b.length() * c.length()
        + a.dot(b) * c.length()
        + b.dot(c) * a.length()
        + c.dot(a) * b.length();
    2.0 * volume.atan2(number)
}

/// How often a surface goes around a point.
fn windings(surface: &[Triangle], point: Vector3) -> f64 {
    let angles = surface.iter().map(|&triangle| solid_angle(triangle, point));
    angles.sum::<f64>() / (2.0 * TAU)
}
```

The test object is a ring with 576 triangles. We look at a point inside the tube, at one in
the hole of the ring, and at one far away:

```rust
let whole = ring();
let mut leaking = whole.clone();
leaking.remove(100);
let mut flipped = whole.clone();
flipped[100].swap(0, 1);
let points = [
    ("in the tube", Vector3::new(0.0, 3.0, 0.2)),
    ("in the hole", Vector3::new(0.0, 0.5, 0.0)),
    ("far away", Vector3::new(9.0, 2.0, 5.0)),
];
println!("               whole   one missing   one flipped");
for (name, point) in points {
    let [a, b, c] = [&whole, &leaking, &flipped].map(|s| {
        // `+ 0.0` turns a rounded -0 into 0.
        (windings(s, point) * 1e4).round() / 1e4 + 0.0
    });
    println!("{name:<12} {a:7.4}   {b:11.4}   {c:11.4}");
}
```

```text
               whole   one missing   one flipped
in the tube   1.0000        0.9933        0.9867
in the hole   0.0000       -0.0011       -0.0023
far away      0.0000        0.0001        0.0002
```

For the whole ring, the numbers are 1, 0 and 0. They are integers, up to rounding, although
576 arctangents have been added. With one triangle missing, no value is an integer anymore,
and what is missing is just the solid angle of the hole, seen from the point. A single
triangle whose corners are listed in the wrong order counts twice, because it is subtracted
instead of added. So the sum finds both kinds of mistakes, and for a repaired model it says
which points are inside. It works for a point in the hole of the ring as well, where simpler
tests are easily confused.

The method has a price: every triangle must be visited for every point. Volume 4 will
organize the triangles in a tree and use this sum again.

## Common confusions

**"The normal vector may stand anywhere in the product."** It takes the place of $\nabla$,
so it stands where $\nabla$ stands: in front of $F$, or between $G$ and $F$. For numbers and
vectors, the parts of the equation hide this, because the dot product does not care. For the
complete equation, the order decides.

**"The boundary integral of $\mathbf{x}/|\mathbf{x}|^3$ must vanish, since its derivative is
zero."** It is zero at every point where it is defined. At the origin it is not defined, and
the $4\pi$ come from there. We will write such a source as a density that is infinitely
concentrated, and in Chapter 4 it will be a point charge.

**"For Stokes, the surface must be flat, or at least the smallest one."** Any surface with
the given edge does it. What you may not do is tear a hole into it, because a hole has an
edge of its own.

**"Knowing the boundary values, I can choose them freely."** No. Values on the boundary
belong to a field with $\nabla F = 0$ only if they fit together. If you put arbitrary values
into the formula, it gives you some field with $\nabla F = 0$ inside, but in general this
field will not have the values on the boundary that you started from.

## Summary

- For every region and every field, $\int \nabla F\thinspace dV = \oint \mathbf{n}\thinspace F\thinspace dA$, with the
  normal vector pointing outward. Between neighboring cells everything cancels.
- The number part for a field of vectors is the theorem of Gauss. In the plane,
  $\mathbf{n}\thinspace ds = I\thinspace d\mathbf{x}$ gives Green and Cauchy, and small pieces of a bent
  surface give Stokes.
- The circulation around a closed curve is the rotation through any surface that hangs in
  it.
- If $\nabla F = 0$ inside, the values on the boundary determine $F$. The tool is the field
  $\mathbf{x}/|\mathbf{x}|^n$, whose derivative vanishes except at one point.
- $\nabla$ has an inverse: add up $\mathbf{r}/|\mathbf{r}|^n$ over all sources and divide by
  the size of the unit sphere.
- With $F = 1$, the same integral counts how often a surface goes around a point.

## Exercises

1. Compute $\oint \mathbf{n}\thinspace dA$ and $\oint \mathbf{n}\thinspace \mathbf{x}\thinspace dA$ for an arbitrary
   closed surface in space. What does the second one give you that is useful for a program
   with triangles? *Hint:* use the theorem with $F = 1$ and $F = \mathbf{x}$.
2. The surveyor's formula of Volume 1, Chapter 3 calculates the area of a field from its
   corners. Derive it from the theorem in the plane. *Hint:* use $F = \mathbf{x}$ and the
   form with $d\mathbf{x}$. The right side is a number, so which part of
   $d\mathbf{x}\thinspace \mathbf{x}$ contributes?
3. A planet with a uniform density has $\nabla\mathbf{g} = -\rho$ inside and
   $\nabla\mathbf{g} = 0$ outside, in suitable units. Find $\mathbf{g}$ inside and outside
   with the theorem of Gauss and the symmetry of the sphere. *Hint:* on a sphere around the
   center, $\mathbf{n} \cdot \mathbf{g}$ is the same everywhere.
4. Show that the value of a field with $\nabla F = 0$ at the center of a sphere is the
   average of its values on the sphere. Why can the size of such a field not have a maximum
   inside? *Hint:* at the center, $(\mathbf{x} - \mathbf{y})\thinspace \mathbf{n}$ is a number.
5. In `ch02_leak`, remove more and more triangles at random, and find out how many may be
   missing until rounding $1.0000$ and $0.0000$ to the nearest integer gives a wrong answer
   for the first time. *Hint:* the missing triangles near the point matter most.
