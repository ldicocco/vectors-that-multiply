# Chapter 16 · Versors: One Formula for Every Motion

Chapter 6 found that two mirrors make a rotation. Chapter 8 repeated the discovery in space.
By now you may suspect that this was not about two or three dimensions at all, and you would
be right. In every geometric algebra, a vector is a mirror, and a product of vectors is a
sequence of mirrors, applied with the same sandwich. Such a product is called a **versor**,
and every motion in this course is one: rotations, translations, screws, scalings, and the
changes of speed of special relativity.

What makes one motion differ from another is only how its plane squares. The exponential of
a bivector with a negative square is a rotation. If the square is positive, the same series
gives a boost. If it is zero, the series stops after two terms, and what is left is a
translation. The next three chapters and much of Volume 3 live on these three cases.

**In this chapter you will learn:**

- how a versor acts on vectors, planes and whole multivectors with one formula;
- why mirrors are enough to build every map that keeps lengths;
- how to find out what a matrix from a data sheet really does;
- the exponential of a bivector, and its three faces;
- why a moving clock is slow, and why light finds its way back from the Moon.

## One sandwich

The mirror image of a vector is $-\mathbf{n}\thinspace \mathbf{x}\thinspace \mathbf{n}^{-1}$, and that of a
plane is $\mathbf{n}\thinspace B\thinspace \mathbf{n}^{-1}$, without the minus sign. Chapter 13 found the
common form. The grade involution $\widehat{M}$ changes the sign of every vector, so a
product of two vectors keeps its sign, and

$$
M' = \mathbf{n}\thinspace \widehat{M}\thinspace \mathbf{n}^{-1}
$$

reflects a multivector with all its parts. For several mirrors, one after the other, the
sandwiches nest. The first mirror is the innermost:

$$
M' = \mathbf{n}_k \cdots \mathbf{n}_2\thinspace \mathbf{n}_1\thinspace M\thinspace \mathbf{n}_1^{-1}\thinspace \mathbf{n}_2^{-1} \cdots \mathbf{n}_k^{-1} = V\thinspace M\thinspace V^{-1}
$$

for an even number $k$, and with $\widehat{M}$ in place of $M$ for an odd one. All mirrors
have merged into the versor $V = \mathbf{n}_k \cdots \mathbf{n}_1$, just as two of them
merged into a rotor.

What does such a map do with a product? For an even versor,

$$
(V A V^{-1})(V B V^{-1}) = V A\thinspace (V^{-1} V)\thinspace B V^{-1} = V (AB) V^{-1}
$$

because the two inner factors cancel. For an odd one the same holds, since the involution
respects products too, $\widehat{(AB)} = \widehat{A}\thinspace \widehat{B}$. This is stronger than
what a linear map can promise in general. An outermorphism respects the outer product. A
versor respects the *geometric product*, and so everything that is made from it: dot
products, lengths, angles, areas, contractions. You may calculate first and move then, or
move first and calculate then.

There is one exception, and you know it from Chapter 7. The dual contains $I$, and a mirror
turns $I$ into $-I$, as a determinant of $-1$ says. So the mirror image of a cross product
has the wrong sign, while the image of the plane is right.

The library stores versors in a type of their own:

```rust
/// A product of vectors, scaled so that `V Ṽ` is 1 or -1.
///
/// The field is private: every constructor makes sure that it is such a product.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Versor<A: Algebra>(Multivector<A>);

impl<A: Algebra> Versor<A> {
    /// The versor that changes nothing.
    pub fn identity() -> Self {
        Self(Multivector::from(1.0))
    }

    /// The mirror with this normal vector, or `None` if the vector squares to 0.
    pub fn mirror(normal: Multivector<A>) -> Option<Self> {
        let normal = normal.grade(1);
        normal.inverse()?;
        Some(Self(normal.normalized()?))
    }

    /// Does the versor consist of an odd number of mirrors?
    pub fn is_odd(self) -> bool {
        // Even and odd products never mix, so the other part is exactly zero.
        self.0.even() == Multivector::zero()
    }

    /// The versor that undoes this one.
    pub fn inverse(self) -> Self {
        Self(self.0.reverse() * self.0.norm_squared().signum())
    }

    /// The image of a vector, a blade or any other multivector.
    pub fn apply(self, element: Multivector<A>) -> Multivector<A> {
        let element = if self.is_odd() {
            element.involute()
        } else {
            element
        };
        self.0 * element * self.inverse().0
    }
}

/// Composition: `(second * first)` applies `first`, then `second`.
impl<A: Algebra> Mul for Versor<A> {
    type Output = Self;

    fn mul(self, first: Self) -> Self {
        Self(self.0 * first.0)
    }
}
```

`Versor<A>` follows `Rotor3` from Chapter 8. It is a newtype with a private field, so nobody
can make a versor from a multivector that is not one. The only ways in are a mirror, an
exponential, a `Rotor3`, a suitable linear map, and products of these. The vectors are
scaled to unit size, so $V\widetilde{V}$ is $1$ or $-1$, and the inverse is the reverse with
that sign.

`apply` decides about the involution. The even and the odd products of the algebra never
mix, so it is enough to look whether the even part of $V$ is exactly zero. After that, you
never have to think about the sign again.

> [!NOTE]
> Comparing floating-point numbers with `==` is usually a mistake. Here it is right. The
> engine adds nothing to a coefficient of the wrong kind, not even a rounding error, so it
> is still the zero that it was in the beginning.

The tests check the claims in six algebras, with zero to four mirrors:

```rust
fn check_versors<A: Algebra>() {
    let mut random = Random::new(51);
    for count in 0..=4 {
        let v = versor::<A>(&mut random, count);
        let [a, b] = std::array::from_fn(|_| element::<A>(&mut random));
        assert_eq!(v.is_odd(), count % 2 == 1);
        assert_close!(v.apply(a * b), v.apply(a) * v.apply(b));
        assert_close!(v.apply(a.wedge(b)), v.apply(a).wedge(v.apply(b)));
        assert_close!(v.apply(a.grade(1)), v.apply(a).grade(1));
        assert_close!(v.inverse().apply(v.apply(a)), a);
    }
}
```

## Mirrors are enough

Versors keep lengths and angles. Is the reverse true as well? Is *every* linear map that
keeps lengths and angles a sequence of mirrors? Yes, and the number of mirrors is never
larger than the number of dimensions. This is the theorem of Élie Cartan and Jean Dieudonné,
and for ordinary space the proof is a recipe.

Let $F$ be such a map, and let $\mathbf{f}_1 = F(\mathbf{e}_1)$ be the image of the first
basis vector. If it is not already $\mathbf{e}_1$, place a mirror exactly between the two.
Its normal is $\mathbf{f}_1 - \mathbf{e}_1$, and it moves $\mathbf{f}_1$ to $\mathbf{e}_1$,
because both have the same length. Send the other images through this mirror as well, and
continue with the second. Now comes the point. The second normal,
$\mathbf{f}_2 - \mathbf{e}_2$, is perpendicular to $\mathbf{e}_1$, since $\mathbf{e}_2$ is,
and $\mathbf{f}_2$ is perpendicular to the image of $\mathbf{e}_1$, which is $\mathbf{e}_1$
by now. So the second mirror does not disturb what the first one has achieved. After at most
$n$ mirrors, every basis vector is back in its place. The same mirrors in the opposite order
do what $F$ does.

```rust
impl<A: Nondegenerate> Versor<A> {
    /// The versor that does the same as a linear map, or `None` if the map does not
    /// keep all lengths and angles.
    pub fn from_map(map: &LinearMap<A>) -> Option<Self> {
        // `undo` collects mirrors that bring the images back to the basis vectors.
        let mut undo = Self::identity();
        let count = A::BASIS.len();
        for e in (0..).take(count).map(Multivector::basis) {
            let image = undo.apply(map.apply(e));
            let agreement = image.scalar_product(e) * (e * e).scalar();
            undo = if agreement < 0.0 {
                Self::mirror(image - e)? * undo
            } else {
                // Close to `e`, the difference would be mostly rounding error. Go to
                // `-e` with a well-defined mirror, and turn around there.
                Self::mirror(e)? * Self::mirror(image + e)? * undo
            };
        }
        let versor = undo.inverse();
        LinearMap::from(versor).is_close(map).then_some(versor)
    }
}

impl<A: Algebra> From<Versor<A>> for LinearMap<A> {
    fn from(versor: Versor<A>) -> Self {
        Self::from_fn(|v| versor.apply(v))
    }
}
```

The code differs from the recipe in one detail, for two reasons. If $\mathbf{f}$ is very
close to $\mathbf{e}$, the difference of the two is tiny and consists mostly of rounding
errors, and a mirror in a random direction would spoil the vectors that are already in
place. And in spacetime the difference may be a vector with the square 0, which is no mirror
at all. In both cases the way out is a detour. The mirror with the normal
$\mathbf{f} + \mathbf{e}$ takes $\mathbf{f}$ to $-\mathbf{e}$, and a second mirror turns
that around. The sum is never small when the difference is. This may cost more mirrors than
necessary, up to $2n$, but the product of mirrors is a single versor in any case.

The theorem with the number $n$ also holds in spacetime and in the conformal algebra of
Chapter 19, but there the proof needs more care because of the vectors that square to 0.

### What does this matrix do?

Rotations often arrive as matrices: in the data sheet of a camera, in the file of a robot,
in a mail from a colleague. A matrix does not say whether it is a rotation.
`Versor::from_map` does:

```rust
/// Says what a matrix, given by its columns, does to space.
fn describe(name: &str, columns: [[f64; 3]; 3]) {
    let [e1, e2, e3] = [0, 1, 2].map(M::basis);
    let images = columns.map(|[x, y, z]| e1 * x + e2 * y + e3 * z);
    let map = LinearMap::from_fn(|v: M| {
        let [x, y, z] = [e1, e2, e3].map(|e| v.scalar_product(e));
        images[0] * x + images[1] * y + images[2] * z
    });
    match Versor::from_map(&map) {
        Some(v) if v.is_odd() => println!("{name:<13}contains a mirror, V = {v:.3}"),
        Some(v) => {
            let cosine = M::from(v).scalar().abs().min(1.0);
            let angle = 2.0 * cosine.acos().to_degrees();
            println!("{name:<13}turns by {angle:.1}°, V = {v:.3}");
        }
        None => println!("{name:<13}changes lengths or angles"),
    }
}
```

```rust
println!();
describe(
    "half turn",
    [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]],
);
describe(
    "camera axes",
    [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
);
describe(
    "y and z swap",
    [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
);
describe(
    "from a file",
    [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.64, 0.6]],
);
describe(
    "with a typo",
    [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.46, 0.6]],
);
```

```text
half turn    turns by 180.0°, V = -0.707 e13 + 0.707 e23
camera axes  turns by 90.0°, V = 0.707 - 0.707 e23
y and z swap contains a mirror, V = 0.707 e2 - 0.707 e3
from a file  turns by 73.7°, V = 0.800 - 0.400 e12 + 0.400 e13 + 0.200 e23
with a typo  changes lengths or angles
```

Look at the lines one by one:

- The first matrix is a half turn. Chapter 8 had a formula for the rotor that takes one
  frame to another, and it failed for half turns. Mirrors have no such exception.
- The second one translates between two common habits. In one program the third axis points
  up, in the other the second. The translation is a quarter turn.
- The third matrix attempts the same by exchanging $y$ and $z$. It looks harmless, but it is
  a mirror. Text appears reversed, screws turn the wrong way, and meshes turn inside out, as
  in Chapter 15.
- The fourth is a proper rotation, by 73.7°.
- The last one is the fourth with two digits exchanged, 0.46 instead of 0.64. The result of
  the mirrors does not agree with the matrix, and the function returns `None`.

The comparison uses the strict tolerance of `is_close`, so a matrix that was rounded to
three decimals is refused. For such data, the function would need the tolerance as a
parameter, like the meet in Chapter 14, because only you know where the numbers come from.

### Names for the groups

The unit versors of an algebra can be multiplied and inverted, and the result is a unit
versor again. Such a collection is called a **group**. The group of all unit versors is
named **Pin**, and that of the even ones **Spin**. A **rotor** is an even versor with
$V\widetilde{V} = 1$. As in Chapter 6, $V$ and $-V$ have the same effect, so there are two
versors for each motion. You will find the names in many papers. This course needs only what
they mean.

## The exponential of a plane

In practice you rarely start with two mirrors. You know the plane and the angle, and the
rotor is $e^{-\Theta/2}$ with the bivector $\Theta$, as in Chapter 8. Which motions do we
get this way in other algebras?

The exponential is defined by its series, for any multivector:

$$
e^{B} = 1 + B + \frac{B^2}{2!} + \frac{B^3}{3!} + \dots
$$

If the square of $B$ is a number, the even powers are numbers and the odd ones are multiples
of $B$. The series can then be sorted into two parts, and we know from Chapter 11 what they
are. If $B^2 = -\beta^2$, the result is

$$
e^{B} = \cos\beta + \frac{\sin\beta}{\beta}\thinspace B
$$

If $B^2 = 0$, nothing is left after the second term:

$$
e^{B} = 1 + B
$$

And if $B^2 = \beta^2$, all signs are positive:

$$
e^{B} = \cosh\beta + \frac{\sinh\beta}{\beta}\thinspace B
$$

One could write a function with these three cases. It would have to be careful near
$B^2 = 0$, where they meet and where the first and the last divide by a small number. It
would also be incomplete, because from four dimensions on the square of a bivector may be
more than a number. The library takes the definition at its word instead, and sums the
series:

```rust
impl<A: Algebra> Multivector<A> {
    /// The exponential `1 + M + M²/2 + M³/6 + …`.
    pub fn exp(self) -> Self {
        let size: f64 = self.terms().map(|(_, x)| x.abs()).sum();
        if size > 1.0 && size.is_finite() {
            // The series is slow for large arguments: e^M = (e^(M/2))².
            let root = (self * 0.5).exp();
            return root * root;
        }
        let mut term = Self::from(1.0);
        let mut sum = term;
        // The next term would be smaller than 1/19!, about 10⁻¹⁷.
        for k in 1..=18 {
            term = term * self * (1.0 / f64::from(k));
            sum += term;
        }
        sum
    }
}

impl<A: Algebra> Versor<A> {
    /// The motion `e^(-Θ/2)` generated by a bivector `Θ`.
    ///
    /// A rotation, a translation or a boost, depending on the square of `Θ`.
    pub fn exp(turn: Multivector<A>) -> Self {
        Self((turn.grade(2) * -0.5).exp())
    }
}
```

The series always converges, but for large arguments it first grows to enormous terms, and
the errors in them remain when they have canceled each other. The function avoids this with
the rule $e^{M} = (e^{M/2})^2$. If the argument is large, it calls itself with half of it,
and squares the result. After a few calls the argument is small, and 18 terms give full
accuracy. A test compares the result with all three formulas.

### One function, three motions

Now the same small program can run in three algebras. It takes the plane of the first two
basis vectors, and prints four positions of a moving vector:

```rust
/// Moves a vector in the plane of the first two basis vectors, step by step.
fn orbit<A: Algebra>(title: &str, start: Multivector<A>) {
    let plane = Multivector::basis(0) * Multivector::basis(1);
    println!("{title}: the plane squares to {}", plane * plane);
    for step in 0..=3 {
        let motion = Versor::exp(plane * (f64::from(step) * 0.5));
        println!("  {:.1}: {:.3}", f64::from(step) * 0.5, motion.apply(start));
    }
}
```

```rust
orbit("plane", Multivector::<G2>::basis(0));
orbit("projective plane", Multivector::<Pga2>::basis(1));
orbit("spacetime", Multivector::<Sta>::basis(0));
```

```text
plane: the plane squares to -1
  0.0: 1.000 e1
  0.5: 0.878 e1 + 0.479 e2
  1.0: 0.540 e1 + 0.841 e2
  1.5: 0.071 e1 + 0.997 e2
projective plane: the plane squares to 0
  0.0: 1.000 e1
  0.5: -0.500 e0 + 1.000 e1
  1.0: -1.000 e0 + 1.000 e1
  1.5: -1.500 e0 + 1.000 e1
spacetime: the plane squares to 1
  0.0: 1.000 g0
  0.5: 1.128 g0 + 0.521 g1
  1.0: 1.543 g0 + 1.175 g1
  1.5: 2.352 g0 + 2.129 g1
```

In the plane, the vector turns, and its tip moves along a circle.

In spacetime, the basis vector `g0` is the direction of time for somebody at rest. It moves
along a hyperbola, and gets a part in the direction `g1` of space. This is the time
direction of somebody who *moves*. We come back to it below.

In the projective plane, the motion does something new. The vector $\mathbf{e}_1$ stays as
it is, and a growing multiple of $\mathbf{e}_0$ is added. What does it mean?

### Two parallel mirrors

Chapter 17 will show that in the algebra `Pga2` the vector $\mathbf{e}_1 - c\thinspace \mathbf{e}_0$
stands for the line $x = c$. It is the same as a mirror with the normal $\mathbf{e}_1$ that
does not pass through the origin, but at the distance $c$. So the output says: the line
$x = 0$ moves to $x = 0.5$, to $x = 1$, to $x = 1.5$. It is a **translation**.

You can see why from two mirrors. In Chapter 6 they crossed, and turned everything by twice
the angle between them. Let them be parallel. There is no angle, but a distance $d$.

![Two parallel mirrors at the distance d move everything by 2d.](../images/ch16-parallel-mirrors.svg)

The first mirror turns the flag over, and the second turns it back, but in another place.
The product of the two mirrors is

$$
(\mathbf{e}_1 - d\thinspace \mathbf{e}_0)\thinspace \mathbf{e}_1 = 1 - d\thinspace \mathbf{e}_0\mathbf{e}_1 = e^{-d\thinspace \mathbf{e}_{01}}
$$

The bivector $\Theta = 2d\thinspace \mathbf{e} _{01}$ squares to zero. With $d = 3$:

```rust
// The mirrors x = 0 and x = 3 in the projective plane.
let [e0, e1, e2] = [0, 1, 2].map(Multivector::<Pga2>::basis);
let first = Versor::mirror(e1).ok_or("no mirror")?;
let second = Versor::mirror(e1 - e0 * 3.0).ok_or("no mirror")?;
let both = second * first;
println!("\ntwo parallel mirrors: V = {both}");
// The line x = 1, and a line that both mirrors cross.
println!("x = 1 goes to {}", both.apply(e1 - e0));
println!("y = 5 goes to {}", both.apply(e2 - e0 * 5.0));
```

```text
two parallel mirrors: V = 1 - 3 e01
x = 1 goes to -7 e0 + e1
y = 5 goes to -5 e0 + e2
```

The line $x = 1$ moves to $x = 7$. The line $y = 5$, which crosses both mirrors, stays where
it is. Translations are rotations whose center is infinitely far away. In school geometry
that is a figure of speech. Here it is the reason why one function computes both.

### Planes that do not interfere

In four dimensions, the bivector $\Theta = \alpha\thinspace \mathbf{e} _{12} + \beta\thinspace \mathbf{e} _{34}$
is not a blade, and its square is not a number. Nevertheless its exponential is a rotor. The
two planes share no direction, so $\mathbf{e} _{12}$ and $\mathbf{e} _{34}$ commute, and for
commuting elements the exponential of the sum is the product of the exponentials. The rotor
turns by $\alpha$ in the first plane and by $\beta$ in the second, independently. No single
plane describes this motion.

The same happens with a rotation and a translation along its axis. Their product is a screw,
and Chapter 18 is about it.

## At work: a clock on a journey

Somebody at rest moves only through time, in the direction $\gamma_0$. A traveler moves
through space as well. The versor

$$
V = e^{-\eta\thinspace \gamma_0\gamma_1/2}
$$

turns the time direction of the first into that of the second:

$$
V\thinspace \gamma_0\thinspace \widetilde{V} = \gamma_0\cosh\eta + \gamma_1\sinh\eta
$$

The result is what one second on the traveler's clock looks like from outside. It lasts
$\cosh\eta$ seconds, and in this time the traveler covers the distance $\sinh\eta$, in units
in which light covers the distance 1 in one second. The ratio $\tanh\eta$ is the speed. The
program prints both for several values of $\eta$:

```rust
let [t, x] = [0, 1].map(Multivector::<Sta>::basis);
println!("\n  speed   one second of the traveler takes");
for rapidity in [0.1, 0.5, 1.0, 2.0, 5.0] {
    let boost = Versor::exp(t * x * rapidity);
    let clock = boost.apply(t);
    let (time, distance) = (clock.scalar_product(t), -clock.scalar_product(x));
    println!("  {:.4}  {time:.4} s", distance / time);
}
```

```text
speed   one second of the traveler takes
0.0997  1.0050 s
0.4621  1.1276 s
0.7616  1.5431 s
0.9640  3.7622 s
0.9999  74.2099 s
```

At a tenth of the speed of light, the clock is slow by half a percent. At 96% it takes
almost four seconds for one, and however large $\eta$ becomes, the speed stays below 1. Such
clocks exist. Muons are particles that form high in the atmosphere and decay after two
millionths of a second. Many of them reach the ground, although even light covers only 600
meters in this time. They move at almost the speed of light, and their clocks are slow.

The number $\eta$ is called the **rapidity**. It is the angle of this rotation, and as with
angles in one plane, two rapidities in the same direction simply add up:
$e^{-\eta_1 B/2}\thinspace e^{-\eta_2 B/2} = e^{-(\eta_1 + \eta_2)B/2}$. Velocities do not add up, as
Chapter 11 showed with the split-complex numbers. Now you know which quantity does.

## At work: light that finds its way back

Three mirrors that are perpendicular to each other, like the floor and two walls in the
corner of a room, have a remarkable property. Light that hits all three goes back in the
direction it came from. You know the effect from the reflectors on bicycles, which contain
many small corners.

![A ray that is reflected by two perpendicular mirrors returns parallel to itself, however the corner is turned.](../images/ch16-corner.svg)

The figure shows the plane with two mirrors. Here is the calculation in space:

```rust
let ray = e1 * 0.2 - e2 * 0.3 - e3 * 0.9;
let mirrors = [e1, e2, e3].map(Versor::mirror);
let [Some(m1), Some(m2), Some(m3)] = mirrors else {
    return Err("a normal is zero");
};
println!("ray in       {ray}");
println!("one mirror   {}", m1.apply(ray));
println!("two mirrors  {}", (m2 * m1).apply(ray));
println!("all three    {}", (m3 * m2 * m1).apply(ray));
println!("V            {}", m3 * m2 * m1);
```

```text
ray in       0.2 e1 - 0.3 e2 - 0.9 e3
one mirror   -0.2 e1 - 0.3 e2 - 0.9 e3
two mirrors  -0.2 e1 + 0.3 e2 - 0.9 e3
all three    -0.2 e1 + 0.3 e2 + 0.9 e3
V            -e123
```

Each mirror reverses one component of the ray. The versor explains why the result does not
depend on the position of the corner. Three perpendicular unit vectors always have the
product $I$ or $-I$, whatever their directions are. $I$ commutes with every vector, and an
odd versor needs the involution, so

$$
\mathbf{x}' = -I\thinspace \mathbf{x}\thinspace I^{-1} = -\mathbf{x}
$$

for *every* direction $\mathbf{x}$. A plane mirror must be aimed. A corner only has to be
hit.

That is why the astronauts of Apollo 11, 14 and 15 left panels with such corners on the
Moon. Observatories still send laser pulses to them and measure how long the light takes.
The corners need no power and nobody who adjusts them, but they must be precise. The program
turns the whole corner, and then spoils a single mirror by a thousandth of a degree:

```rust
// Hold the corner in any other way: the result is the same.
let tilt = Versor::from(Rotor3::exp(Bivector3::new(0.3, -0.8, 0.5)));
let turned = [e1, e2, e3].map(|n| Versor::mirror(tilt.apply(n)));
let [Some(m1), Some(m2), Some(m3)] = turned else {
    return Err("a normal is zero");
};
println!("tilted       {:.6}", (m3 * m2 * m1).apply(ray));

// One mirror is out of square by a thousandth of a degree.
let error = 0.001_f64.to_radians();
let crooked = Versor::mirror(e1 + e2 * error).ok_or("a normal is zero")?;
let [Some(m2), Some(m3)] = [e2, e3].map(Versor::mirror) else {
    return Err("a normal is zero");
};
let back = (m3 * m2 * crooked).apply(ray);
let miss = (back + ray).norm() / ray.norm();
println!(
    "crooked: off by {:.1} km at the distance of the Moon",
    miss * 384_400.0
);
```

```text
tilted       -0.200000 e1 + 0.300000 e2 + 0.900000 e3
crooked: off by 5.0 km at the distance of the Moon
```

The tilt of the whole corner changes nothing. The error of the single mirror sends the light
back at the wrong angle, and at the distance of the Moon that is five kilometers beside the
telescope.

## One point or a million

A versor in the general engine needs two products of multivectors for each point. For a
single point that does not matter. If you have a million points and one motion, ask the
versor once what it does to the basis vectors, and use the answer for all points. That is a
linear map: `LinearMap::from(versor)`.

The comparison of rotors and matrices in Chapter 9 holds for all versors. Compose, invert
and interpolate with versors. To move many points, convert at the end. The versor remains
the better way to *store* the motion, because every versor keeps lengths and angles, while a
matrix may do anything, as you have seen.

## Common confusions

**"When do I need the sign?"** If you write formulas by hand: for an odd number of mirrors,
odd grades change sign. If you use `apply`, never.

**"Is every multivector with $M\widetilde{M} = 1$ a versor?"** No. In space,
$M = \cos\varphi + I\sin\varphi$ satisfies the condition, but it has an even and an odd
part, and no product of vectors has both. This is why `Versor` has no constructor that takes
any multivector.

**"Is a versor the same as a rotor?"** Rotors are the versors with an even number of mirrors
and $V\widetilde{V} = 1$. A mirror is a versor, but not a rotor. A motion that a rigid body
can really perform, step by step, always has a rotor.

**"Why does the exponent contain a half?"** Because the versor appears twice in the
sandwich. It is the angle, or the distance, between the mirrors.

## Summary

- A versor is a product of vectors. It acts by $V M V^{-1}$, with the grade involution for
  an odd number of factors, and it respects every product of the algebra.
- Every linear map that keeps lengths and angles is a sequence of at most $n$ mirrors. The
  proof is an algorithm, and it recognizes mirrored and damaged matrices.
- The versor $e^{-\Theta/2}$ is a rotation, a translation or a boost if $\Theta$ squares to
  a negative number, to zero or to a positive number. One series computes all of them.
- Two parallel mirrors at the distance $d$ make a translation by $2d$.
- Rapidities in one direction add up like angles. A moving clock is slow by the factor
  $\cosh\eta$.
- Three perpendicular mirrors reverse every ray, because their product is $\pm I$.

## Exercises

1. The map $\mathbf{x} \mapsto -\mathbf{x}$ is the versor $I$ in every algebra without zero
   squares. For which numbers of dimensions is it a rotation? Which rotation is it in the
   plane?
   *Hint:* count the mirrors.

2. Three mirrors in the projective plane: $x = 0$, then $x = 1$, then $y = 0$. What does the
   product do with the lines $x = c$ and $y = c$? Where have you seen this motion on a
   beach?
   *Hint:* two of the mirrors are parallel. The vector $\mathbf{e}_2 - c\thinspace \mathbf{e}_0$ is
   the line $y = c$.

3. Combine a boost along `g1` with an equal boost along `g2`, and look at the grades and
   blades of the product. Is it a boost?
   *Hint:* which of `g01`, `g02`, `g12` squares to $-1$? Volume 3 will give the effect a
   name.

4. Remove the case for large arguments from `exp`, and compute $e^{30\thinspace \mathbf{e} _{12}}$,
   which is $\cos 30 + \mathbf{e} _{12}\sin 30$. How large is the error? How many terms would
   you need?
   *Hint:* look for the largest term $30^k/k!$, and compare it with the accuracy of an
   `f64`, about $10^{-16}$.

5. Two perpendicular mirrors in the plane send every ray back. Now let the angle between
   them be $90° - \delta$. By which angle does the returning ray miss?
   *Hint:* two mirrors turn by twice their angle.
