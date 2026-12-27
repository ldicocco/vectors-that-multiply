# Chapter 19 · Circles and Spheres

A receiver hears three transmitters and knows its distance from each. Where is it? Each
distance puts it on a sphere; three spheres meet in two points, and common sense picks one.
With coordinates, this is three quadratic equations. In this chapter it is an outer product.

The price is two more basis vectors instead of one. The reward is an algebra in which the
distance between two points is a dot product, a sphere is a vector, and the circle where two
spheres meet is their outer product. It also contains one transformation that no matrix of
the earlier chapters could express: inversion in a sphere, which exchanges planes and
spheres.

**In this chapter you will learn:**

- how a point of space becomes a vector that squares to zero;
- why the dot product of two such points is their distance;
- spheres and planes as vectors, circles and pairs of points as their intersections;
- translations, rotations, scalings and inversions with one formula;
- when 32 coefficients are worth it, and when they are not.

## Points that square to zero

The last two chapters gave a line or a plane a position. A sphere has a position and a size,
and the algebra needs room for both. `Cga3` is the **conformal geometric algebra** of space.
It adds two basis vectors to the three we know, $\mathbf{e}_4$ with $\mathbf{e}_4^2 = 1$ and
$\mathbf{e}_5$ with $\mathbf{e}_5^2 = -1$. As in spacetime, the opposite signs make vectors
possible that square to zero without being zero. Two of them matter more than $\mathbf{e}_4$
and $\mathbf{e}_5$ themselves, one for the origin and one for infinity:

$$
\mathbf{n}_o = \tfrac12(\mathbf{e}_5 - \mathbf{e}_4), \qquad \mathbf{n}_\infty = \mathbf{e}_4 + \mathbf{e}_5
$$

By hand, $\mathbf{n}_o^2 = \mathbf{n} _\infty^2 = 0$ and
$\mathbf{n}_o \cdot \mathbf{n} _\infty = -1$. Both are perpendicular to $\mathbf{e}_1$,
$\mathbf{e}_2$ and $\mathbf{e}_3$.

What we would like to have is a dot product that measures distances. So we look for a vector
$X$ for every point $\mathbf{x}$ of space such that $X \cdot Y$ depends only on
$|\mathbf{x} - \mathbf{y}|$. In particular $X \cdot X$ has to be zero, because every point
has the distance zero from itself. This works with

$$
X = \mathbf{n}_o + \mathbf{x} + \tfrac12\thinspace \mathbf{x}^2\thinspace \mathbf{n}_\infty
$$

Multiply two of them. Of the nine dot products only three are not zero:

$$
X \cdot Y = -\tfrac12\mathbf{y}^2 + \mathbf{x} \cdot \mathbf{y} - \tfrac12\mathbf{x}^2 = -\tfrac12\thinspace |\mathbf{x} - \mathbf{y}|^2
$$

There it is: **the dot product of two points is minus half the square of their distance.**
The origin itself becomes $\mathbf{n}_o$. The vector $\mathbf{n} _\infty$ is what remains if
$\mathbf{x}$ grows without limit and you divide by the large factor. It is a single point at
infinity, common to all directions.

A picture helps, one dimension lower. Take the plane instead of space, and draw above every
point its square $\mathbf{x}^2$ as the height. The plane is wrapped onto a bowl, a
paraboloid. The points of the bowl that lie in a flat cut have a remarkable property: seen
from above, they form a circle.

![The plane is lifted onto a paraboloid. A flat cut through the bowl lies above a circle of the plane.](../images/ch19-paraboloid.svg)

The reason is that $\mathbf{x}^2$ has become a coordinate of its own. The equation of a
circle contains $\mathbf{x}^2$, and so it is a quadratic equation in the plane, but a *linear*
one on the bowl. Linear equations belong to subspaces, and those are what this algebra
calculates with. Circles are as easy as lines.

## Spheres and planes are vectors

Take a point $C$ and subtract something from it:

$$
S = C - \tfrac12\thinspace r^2\thinspace \mathbf{n}_\infty
$$

The dot product with any point $X$ is

$$
X \cdot S = \tfrac12\left(r^2 - \lvert\mathbf{x} - \mathbf{c}\rvert^2\right)
$$

This is zero exactly if $\mathbf{x}$ has the distance $r$ from $\mathbf{c}$. So the vector
$S$ stands for the **sphere** with the center $\mathbf{c}$ and the radius $r$. The product
is positive inside and negative outside. A point is a sphere with the radius 0. And
$S^2 = r^2$, so the sphere carries its size with it.

A **plane** with the unit normal $\mathbf{n}$ at the distance $d$ from the origin is

$$
\pi = \mathbf{n} + d\thinspace \mathbf{n}_\infty, \qquad X \cdot \pi = \mathbf{n} \cdot \mathbf{x} - d
$$

It has no part with $\mathbf{n}_o$, which means $\pi \cdot \mathbf{n} _\infty = 0$. A plane
is a sphere that passes through infinity. Here are the definitions in the module
`cga3`:

```rust
/// Points, spheres and planes of conformal space, all of them vectors.
impl<T: Real> Multivector<Cga3, T> {
    /// The null vector `n_o = ½ (e5 - e4)`, the point at the origin.
    pub fn origin() -> Self {
        (Self::basis(4) - Self::basis(3)) * T::from(0.5)
    }

    /// The null vector `n_∞ = e4 + e5`, the point at infinity.
    pub fn infinity() -> Self {
        Self::basis(3) + Self::basis(4)
    }

    /// The point with these coordinates, `n_o + x + ½ x² n_∞`.
    pub fn point(position: impl Into<[T; 3]>) -> Self {
        let [e1, e2, e3] = [0, 1, 2].map(Self::basis);
        let [x, y, z] = position.into();
        let square = x * x + y * y + z * z;
        let vector = e1 * x + e2 * y + e3 * z;
        Self::origin() + vector + Self::infinity() * (T::from(0.5) * square)
    }

    /// The sphere with this center and radius, `C - ½ r² n_∞`.
    pub fn sphere(center: impl Into<[T; 3]>, radius: T) -> Self {
        Self::point(center) - Self::infinity() * (T::from(0.5) * radius * radius)
    }

    /// The plane `n · x = d` with the normal `n`, as the vector `n + d n_∞`.
    pub fn plane(normal: impl Into<[T; 3]>, distance: T) -> Self {
        let [e1, e2, e3] = [0, 1, 2].map(Self::basis);
        let [x, y, z] = normal.into();
        e1 * x + e2 * y + e3 * z + Self::infinity() * distance
    }

    /// The coordinates of a point, or `None` if it is infinitely far away.
    pub fn position(self) -> Option<[T; 3]> {
        let weight = -self.scalar_product(Self::infinity());
        let coordinate = |i| self[Blade::vector(i)] / weight;
        (weight != T::ZERO).then(|| [0, 1, 2].map(coordinate))
    }
}
```

As in the projective algebras, a multiple of a vector stands for the same object, and
`position` divides by the weight. Some checks with simple numbers:

```rust
let (x, y) = (M::point([1.0, 0.0, 0.0]), M::point([1.0, 3.0, 4.0]));
println!(
    "X·X = {}, X·Y = {}",
    x.scalar_product(x),
    x.scalar_product(y)
);
println!("distance {}", (-2.0 * x.scalar_product(y)).sqrt());

let ball = M::sphere([1.0, 2.0, 0.0], 3.0);
for place in [[1.0, 2.0, 0.0], [1.0, 5.0, 0.0], [1.0, 7.0, 0.0]] {
    let power = M::point(place).scalar_product(ball);
    println!("X·S at y = {}: {power}", place[1]);
}
```

```text
X·X = 0, X·Y = -12.5
distance 5
X·S at y = 2: 4.5
X·S at y = 5: 0
X·S at y = 7: -8
```

The dot product of two spheres has a meaning, too. It is $\frac12(r_1^2 + r_2^2 - d^2)$ with
the distance $d$ of the centers. If you remember the law of cosines, you recognize
$r_1 r_2 \cos\varphi$, where $\varphi$ is the angle at which the spheres cross. Spheres that
cross at a right angle have the product zero.

## Circles and pairs of points

Mirrors that meet are multiplied with the outer product. This rule of the last two chapters
holds again. Two spheres meet in a circle, which is the bivector $S_1 \wedge S_2$. Two
planes give a line, and a line is a circle through infinity. Three spheres meet in a pair of
points, $S_1 \wedge S_2 \wedge S_3$.

What if they do not meet? The product exists nevertheless, and it is not zero. The only
thing that changes is a sign:

```rust
let left = M::sphere([0.0, 0.0, 0.0], 5.0);
println!("\nsecond ball   radius²   center");
for radius in [5.0, 3.0, 2.0] {
    let circle = left.wedge(M::sphere([8.0, 0.0, 0.0], radius));
    let center = circle.center().ok_or("no center")?;
    let square = circle.radius_squared().ok_or("no radius")?;
    println!(
        "radius {radius}      {square:7.2}   {:.2}",
        Vector3::from(center)
    );
}
```

```text
second ball   radius²   center
radius 5         9.00   4.00 e1
radius 3         0.00   5.00 e1
radius 2        -3.22   5.31 e1
```

The first ball has the radius 5. With the second one of radius 5 at the distance 8 there is
a triangle with the sides 5, 4 and 3, and the circle has the radius 3. With radius 3 the
balls only touch. With radius 2 there is a gap between them, and $r^2$ is negative. This is
an answer that says "no, and by this much". The usual formula takes a square root at this
place, and gets a `NaN`.

Center and radius come from two short formulas, which are the same for spheres, circles and
pairs:

```rust
/// Measurements on a sphere `S`, a circle `S₁ ∧ S₂` or a pair of points `S₁ ∧ S₂ ∧ S₃`.
impl<T: Real> Multivector<Cga3, T> {
    /// The center, which is the mirror image of infinity. `None` for a plane or a line.
    pub fn center(self) -> Option<[T; 3]> {
        (self * Self::infinity() * self).grade(1).position()
    }

    /// The square of the radius. It is negative if the spheres do not meet, and `None`
    /// for a plane or a line.
    pub fn radius_squared(self) -> Option<T> {
        let weight = Self::infinity().contract(self).norm_squared();
        (weight != T::ZERO).then(|| self.norm_squared() / weight)
    }

    /// The two points in which three spheres or planes meet, from `S₁ ∧ S₂ ∧ S₃`.
    ///
    /// `None` if they do not meet, or if one of the points is infinitely far away.
    pub fn points(self) -> Option<[[T; 3]; 2]> {
        // The outer product X₁ ∧ X₂ of the two points, except for its weight.
        let pair = self.dual();
        let square = pair.scalar_product(pair);
        if square < T::ZERO {
            return None;
        }
        let root = Self::from(square.sqrt());
        let difference = Self::infinity().contract(pair);
        Some([
            ((pair - root) * difference).position()?,
            ((pair + root) * difference).position()?,
        ])
    }
}
```

The **center** is the mirror image of infinity. For a sphere we will see why in a moment.
The square of the **radius** is a ratio of two sizes, so the weight cancels. The third
function takes a pair apart into its two points, and its formula deserves a proof.

Three vectors use up three of the five dimensions, and the dual is a bivector $Q$. It
contains both points, so it is $Q = X_1 \wedge X_2$ except for a factor. The geometric
product of the two points is $X_1 X_2 = X_1 \cdot X_2 + Q$, and $Q^2 = (X_1 \cdot X_2)^2$.
Since the dot product is negative, $X_1 \cdot X_2 = -\sqrt{Q^2}$, and so

$$
Q - \sqrt{Q^2} = X_1 X_2
$$

The contraction with infinity gives the difference of the points,
$\mathbf{n} _\infty \rfloor Q = X_1 - X_2$. Now multiply both, and use $X_1^2 = X_2^2 = 0$:

$$
X_1 X_2 (X_1 - X_2) = X_1 X_2 X_1 = 2\thinspace (X_1 \cdot X_2)\thinspace X_1
$$

One point is left, with a weight. With the other sign of the root you get the other point.

## At work: where am I?

**Computer science and measurement.** Now the receiver. Three transmitters hang in a hall,
and the receiver has measured its distance from each:

```rust
// Three transmitters, and the distances that the receiver measured, in meters.
let transmitters = [[0.0, 0.0, 1.0], [18.0, 3.0, 1.0], [6.0, 11.0, 5.0]];
let meet = |distances: [f64; 3]| {
    let spheres = transmitters.iter().zip(distances);
    let spheres = spheres.map(|(&center, radius)| M::sphere(center, radius));
    spheres.fold(M::from(1.0), M::wedge)
};
let pair = meet([10.0, 13.0, 5.0]);
let [one, other] = pair.points().ok_or("no such place")?;
println!("\neither {:.3}", Vector3::from(one));
println!("or     {:.3}", Vector3::from(other));
```

```text
either 6.321 e1 + 6.076 e2 + 5.809 e3
or     6.000 e1 + 8.000 e2 + 1.000 e3
```

There are two solutions, mirror images in the plane of the transmitters. The receiver is one
meter above the floor, so the second one is right. Finding a position from distances is
called **trilateration**.

Real distances have errors. What happens if the third one is measured too short?

```rust
println!("\nthird distance   radius²   place");
for distance in [5.0, 4.9, 4.0, 3.5] {
    let pair = meet([10.0, 13.0, distance]);
    let square = pair.radius_squared().ok_or("no radius")?;
    let place = match pair.points() {
        Some([_, low]) => format!("{:.2}", Vector3::from(low)),
        None => "the spheres do not meet".to_string(),
    };
    println!("{distance:.1}              {square:7.3}   {place}");
}
```

```text
third distance   radius²   place
5.0                6.733   6.00 e1 + 8.00 e2 + 1.00 e3
4.9                6.136   6.00 e1 + 8.00 e2 + 1.13 e3
4.0                1.144   6.03 e1 + 7.82 e2 + 2.57 e3
3.5               -1.290   the spheres do not meet
```

An error of 10 cm in one distance moves the result by 13 cm. That is not bad, but it is more
than the error itself. Chapter 20 will calculate such factors without trying. With larger
errors, the two solutions move toward each other. At 3.5 m the spheres no longer meet, and a
negative square says so.

> [!NOTE]
> A satellite receiver does the same with four satellites. It needs a fourth one because its
> own clock is not exact. All distances are wrong by the same unknown amount, which is one
> more unknown. With more than the necessary number of transmitters, you look for the best
> compromise. Volume 4, Chapter 11 shows how.

### A sphere through four points

So far, we built objects by crossing. The other direction is joining, and it needs the dual,
since this algebra has one. The outer product of four *points* contains every sphere through
them, and there is only one:

```rust
// A measuring machine touched a ball at four places.
let touched = [
    [2.0, 4.0, 5.0],
    [4.0, 2.0, 3.0],
    [1.0, 5.0, 3.0],
    [-1.0, 1.0, 5.0],
];
let through = touched
    .map(M::point)
    .into_iter()
    .fold(M::from(1.0), M::wedge);
let ball = through.dual();
let center = ball.center().ok_or("four points in one plane")?;
let square = ball.radius_squared().ok_or("four points in one plane")?;
println!(
    "\nball at {:.3}, radius {:.3}",
    Vector3::from(center),
    square.sqrt()
);
```

```text
ball at 1.000 e1 + 2.000 e2 + 3.000 e3, radius 3.000
```

A machine that checks the shape of a ball bearing works in this way, with more than four
points. Similarly, three points give the circle through them, and if you replace one of the
points by $\mathbf{n} _\infty$, circles become lines and spheres become planes. A large part
of the literature works with these joined, or *direct*, forms. This course uses spheres as
vectors, for the same reason as before: vectors are mirrors.

## Motions, and one more

Rotors work as always, because the first three basis vectors are the same. A translation is

$$
T = 1 - \tfrac12\thinspace \mathbf{t}\thinspace \mathbf{n}_\infty
$$

where $\mathbf{t}\thinspace \mathbf{n} _\infty$ squares to zero. The vector $-\mathbf{n} _\infty$ plays
the part of $\mathbf{e}_0$ from Chapter 17. You can find all of `Pga3` inside this algebra,
as the part that leaves infinity alone.

New are motions with a plane that squares to a positive number. The bivector
$\mathbf{n} _\infty \wedge \mathbf{n}_o$ squares to 1, and its exponential was a boost in
spacetime. Here it is a **scaling** by the factor $s$:

$$
D = e^{-\frac12 \ln(s)\enspace \mathbf{n}_\infty \wedge \mathbf{n}_o}
$$

```rust
impl Versor<Cga3> {
    /// The translation by a vector, `1 - ½ t n_∞`.
    pub fn translation(by: impl Into<[f64; 3]>) -> Self {
        let shift = Multivector::<Cga3>::plane(by, 0.0);
        Self::exp(shift * Multivector::infinity())
    }

    /// The scaling by a positive factor, seen from the origin.
    pub fn scaling(factor: f64) -> Option<Self> {
        let plane = Multivector::infinity().wedge(Multivector::origin());
        (factor > 0.0).then(|| Self::exp(plane * factor.ln()))
    }
}

/// A rotation around the origin.
impl From<Rotor3> for Versor<Cga3> {
    fn from(rotor: Rotor3) -> Self {
        // The first three basis vectors are those of space, so the blades are the same.
        let rotor = Multivector::<G3>::from(Versor::<G3>::from(rotor));
        Self::from_checked(rotor.terms().collect())
    }
}
```

The scaled image of a point has the weight $1/s$, which `position` removes. Scalings change
distances, so one might wonder how they can be versors, since versors keep all dot products.
The answer is the weight. $X \cdot Y$ stays the same, but it is only a distance if both
points have the weight 1.

### The mirror in a sphere

A sphere is a vector, and vectors are mirrors. What does a sphere do as a mirror? For a
sphere of radius $r$ around the origin, the sandwich gives

$$
\mathbf{x} \mapsto \frac{r^2}{\mathbf{x}^2}\thinspace \mathbf{x}
$$

The direction stays, and the distance $a$ from the center becomes $r^2/a$. This is **inversion**.
Points on the sphere stay where they are, inside and outside are exchanged, and applying it
twice changes nothing, as with any mirror:

```rust
let sphere = M::sphere([0.0; 3], 2.0);
let mirror = Versor::mirror(sphere).ok_or("a point is no mirror")?;
for x in [1.0, 2.0, 4.0, 100.0] {
    let image = mirror.apply(M::point([x, 0.0, 0.0]));
    let image = image.position().ok_or("infinitely far")?;
    println!("{x:5.1} -> {:5.2}", image[0]);
}
let image = mirror.apply(M::infinity());
println!(
    "infinity -> {}",
    Vector3::from(image.position().ok_or("infinity")?)
);
```

```text
  1.0 ->  4.00
  2.0 ->  2.00
  4.0 ->  1.00
100.0 ->  0.04
infinity -> 0
```

Infinity goes to the center. That was the formula for `center`. What happens to a plane?

```rust
let wall = M::plane([1.0, 0.0, 0.0], 4.0);
let ball = mirror.apply(wall);
let center = ball.center().ok_or("still a plane")?;
let square = ball.radius_squared().ok_or("still a plane")?;
println!("\nthe wall x = 4 becomes a ball:");
println!("center {}, radius {}", Vector3::from(center), square.sqrt());
```

```text
the wall x = 4 becomes a ball:
center 0.5 e1, radius 0.5
```

![Inversion in the gray circle: vertical lines become circles through the center.](../images/ch19-inversion.svg)

It becomes a sphere through the center, because the plane passes through infinity, and
infinity goes to the center. A versor respects the outer product, so circles go to circles
and pairs of points to pairs of points. Angles stay, too, because
$S_1 \cdot S_2 = r_1 r_2 \cos\varphi$ does, together with the radii in $S^2$. Maps that keep
all angles are called **conformal**. This is where the algebra has its name from.

## At work: a charge near a metal ball

**Physics.** A small charge $q$ sits near a metal ball that is connected to the ground. It
attracts charges of the opposite sign from the ground into the ball. They spread over the
surface so that the potential is zero everywhere on it. How do they do it, and how strongly
do they pull at $q$?

William Thomson, later Lord Kelvin, found in the 1840s that one can answer this without
knowing the distribution. Outside the ball, the charges act exactly as if there were a
single *image charge* in the ball. It lies at the mirror image of $q$, and the mirror is the
ball.

The proof takes two lines in our algebra. Let $P$ be the point of the charge at the distance
$a$ from the center, and $P'$ its image. The versor gives $P'$ a weight $w = a^2/r^2$. A
point $X$ *on* the sphere is not moved, and it keeps its weight. Versors keep dot products,
so $X \cdot P = w\thinspace (X \cdot P'_1)$, where $P'_1$ is the image with its weight divided out.
In terms of distances,

$$
|\mathbf{x} - \mathbf{p}'| = \frac{|\mathbf{x} - \mathbf{p}|}{\sqrt{w}}
$$

for every point of the sphere. The potential of a charge is proportional to charge divided
by distance. If we put the charge $-q/\sqrt{w}$ at $\mathbf{p}'$, the two potentials cancel
on the whole sphere. The program computes the image and its charge:

```rust
// A charge of 1 nC, 25 cm from the center of a grounded metal ball of 10 cm.
let (radius, distance, charge) = (0.10, 0.25, 1e-9);
let mirror = Versor::mirror(M::sphere([0.0; 3], radius)).ok_or("no ball")?;
let image = mirror.apply(M::point([distance, 0.0, 0.0]));
let weight = -image.scalar_product(M::infinity());
let image_charge = -charge / weight.sqrt();
let source = Vector3::new(distance, 0.0, 0.0);
let image = Vector3::from(image.position().ok_or("infinitely far")?);
println!("\nimage: {:.2} nC at {image:.3} m", image_charge * 1e9);
```

```rust
// Coulomb's constant, in V m/C.
const K: f64 = 8.987_551_79e9;
let potential = |x: Vector3| {
    K * (charge / (x - source).length() + image_charge / (x - image).length())
};
// Directions with whole numbers in them, to walk around the ball.
println!("on the ball   alone     with image");
for (x, y) in [(1.0, 0.0), (0.6, 0.8), (0.0, 1.0), (-0.8, 0.6), (-1.0, 0.0)] {
    let place = radius * Vector3::new(x, y, 0.0);
    let alone = K * charge / (place - source).length();
    println!(
        "({x:4.1}, {y:3.1})   {alone:5.1} V   {:6.1} V",
        potential(place).abs()
    );
}
println!(
    "at 20 cm on the far side: {:.1} V",
    potential(-0.2 * Vector3::E1)
);
let force = K * charge * image_charge / (source - image).length_squared();
println!(
    "force on the charge: {:.1} nN, toward the ball",
    -force * 1e9
);
```

```text
image: -0.40 nC at 0.040 e1 m
on the ball   alone     with image
( 1.0, 0.0)    59.9 V      0.0 V
( 0.6, 0.8)    43.6 V      0.0 V
( 0.0, 1.0)    33.4 V      0.0 V
(-0.8, 0.6)    26.8 V      0.0 V
(-1.0, 0.0)    25.7 V      0.0 V
at 20 cm on the far side: 5.0 V
force on the charge: 81.5 nN, toward the ball
```

The first column of voltages is what the charge alone would cause. With the image, there is
nothing left. The force on the charge is simply the attraction between the two charges. You
need one more fact to be sure that this is *the* solution, not only *a* solution: the
potential outside is determined by its values on the surfaces and at infinity. Volume 3 has
more to say about that.

## When not to use it

A multivector here has 32 coefficients, and the general engine multiplies them all, zero or
not. That is a matter of speed, and Volume 4 improves it. The other problem is a matter of
accuracy, and no optimization removes it. The coefficient $\frac12\mathbf{x}^2$ grows with
the square of the distance from the origin. A dot product multiplies two of them, and large
numbers have to cancel. Let us measure the distance of points that are 5 units apart:

```rust
// Ten pairs of points, 5 units apart, at the same distance from the origin.
println!("\nfrom origin   largest error of d²");
for far in [1.0, 1e1, 1e2, 1e3, 1e4] {
    let error = (1..=10).map(|i| {
        let step = 0.1 * f64::from(i);
        let (x, y) = ([far, step, 0.0], [far, step + 3.0, 4.0]);
        let square = -2.0 * M::point(x).scalar_product(M::point(y));
        (square - 25.0).abs()
    });
    println!("{far:9.0e}     {:.0e}", error.fold(0.0, f64::max));
}
```

```text
from origin   largest error of d²
      1e0     7e-15
      1e1     9e-13
      1e2     7e-9
      1e3     6e-5
      1e4     1e0
```

Each step away from the origin by a factor of 10 costs up to four digits. At a distance of
10,000 units, the error of $d^2 = 25$ is about 1. A program that works in meters and has its
origin at the other end of the city is close to useless. The remedy is to choose the origin
and the units so that the numbers are near 1. For the satellite in Chapter 23, we will use
the radius of the Earth as the unit.

So the advice is:

- For points, lines, planes and rigid motions, `Pga3` does the job with half the
  coefficients and without this problem.
- For one intersection of a line and a sphere, the quadratic formula is shorter and faster.
- If spheres, circles and distances are the subject, or if you need inversions and scalings,
  this algebra saves you many special cases.

> [!TIP]
> The view `cargo run --example spheres` in `viewer/` moves one sphere through another, and
> shows the circle and the sign of its square.

## Common confusions

**"Is $\mathbf{e}_5$ a kind of time?"** No. It has the same square as a time direction in
some conventions, and light rays also square to zero. The mathematics is related, but here
the vector only makes room for the size of spheres.

**"Is the point $\mathbf{n}_o$ special?"** No more than any origin. A translation moves it
to any other point, and $\mathbf{n} _\infty$ is the point that no translation moves.

**"What is a sphere with a negative square?"** A vector $S$ with $S^2 < 0$ has no real
points on it. It appears when measurements contradict each other, and it is a useful signal.
The same is true for circles and pairs.

**"The books have other factors."** They do. Some define $\mathbf{n} _\infty$ with a factor
$\frac12$ or with the opposite sign. Check two products before you copy a formula:
$\mathbf{n}_o \cdot \mathbf{n} _\infty$, and $X \cdot Y$ for two simple points.

## Summary

- A point is the vector
  $X = \mathbf{n}_o + \mathbf{x} + \frac12\mathbf{x}^2\thinspace \mathbf{n} _\infty$ with $X^2 = 0$,
  and $X \cdot Y = -\frac12\thinspace |\mathbf{x} - \mathbf{y}|^2$.
- $S = C - \frac12 r^2\thinspace \mathbf{n} _\infty$ is a sphere, and
  $\mathbf{n} + d\thinspace \mathbf{n} _\infty$ a plane. The sign of $X \cdot S$ tells inside from
  outside.
- Two spheres meet in the circle $S_1 \wedge S_2$, three in a pair of points. If they do not
  meet, the square of the radius is negative.
- Translations, rotations and scalings are versors. A sphere as a mirror is an inversion,
  which exchanges planes and spheres through its center, and keeps angles.
- An image charge is a mirror image in a sphere.
- Accuracy suffers far from the origin. Choose origin and units with care.

## Exercises

1. Check by hand that $\mathbf{n}_o^2 = \mathbf{n} _\infty^2 = 0$ and
   $\mathbf{n}_o \cdot \mathbf{n} _\infty = -1$. What is
   $\mathbf{n}_o \wedge \mathbf{n} _\infty$ in terms of $\mathbf{e} _{45}$?
   *Hint:* $\mathbf{e}_4 \cdot \mathbf{e}_5 = 0$.

2. Which sphere around $(3, 0, 0)$ crosses the unit sphere at a right angle? What does an
   inversion in the unit sphere do with it? Think first, then ask the library.
   *Hint:* $S_1 \cdot S_2 = 0$, and mirrors that are perpendicular do not change each other.

3. Invert first in a sphere of radius $r_1$ and then in one of radius $r_2$, both around the
   origin. Show that the result is a scaling. By which factor?
   *Hint:* follow a point at the distance $a$.

4. Add 10,000 to all three coordinates of the transmitters in `ch19_trilateration`. How far
   off is the result? Repair it by shifting the origin before the calculation and back
   afterwards.
   *Hint:* the center of the transmitters is a good origin.

5. A charge sits *inside* a hollow metal ball that is grounded, not at the center. Where is
   the image, how large is it, and in which direction is the charge pulled?
   *Hint:* the calculation is the same. The image is now outside.

6. Write a function that finds the circle through three points, and use it for the radius of
   a bend in a road from three measured positions. What does it say if the points lie on a
   line?
   *Hint:* the dual of the outer product of the three points, and `radius_squared`.
