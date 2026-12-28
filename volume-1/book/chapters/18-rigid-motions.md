# Chapter 18 · Rigid Motions in Space

Pick up a book and put it down somewhere else, turned any way you like. However complicated
your movement was, the same result can be reached by one simple motion: a turn around some
axis, combined with a slide along the same axis, like a nut on a bolt. This is the theorem
of Chasles, and it is a surprising fact about the space we live in.

In most software, a rigid motion is a rotation and a translation, stored side by side and
combined by a rule that is easy to get in the wrong order. In the projective algebra of
space it is a single element, a **motor**, and the axis of the bolt can be read off its
logarithm. The step from the plane to space is short. Everything from Chapter 17 carries
over, with planes in the role of lines.

**In this chapter you will learn:**

- planes, points and lines in `Pga3`, and how to intersect and join them;
- motors: rotation and translation in one element with eight numbers;
- the screw axis, and the exponential that has it as its exponent;
- how to move evenly from one pose to another;
- how motors compare with matrices and dual quaternions, in numbers and in cost.

## Planes, points and lines

In space, the mirrors are planes. So the vectors of `Pga3` stand for planes, and the plane
$ax + by + cz + d = 0$ is

$$
\pi = a\thinspace \mathbf{e}_1 + b\thinspace \mathbf{e}_2 + c\thinspace \mathbf{e}_3 + d\thinspace \mathbf{e}_0
$$

with $\mathbf{e}_0^2 = 0$ as before. Two planes cross in a line, so $\pi_1 \wedge \pi_2$, a
bivector, is a **line**. Three planes meet in a point, so a **point** has grade 3:

$$
P = \mathbf{e}_{123} + x\thinspace \mathbf{e}_{032} + y\thinspace \mathbf{e}_{013} + z\thinspace \mathbf{e}_{021}
$$

The library writes this down in the module `pga3`:

```rust
/// Planes and points of projective space.
impl<T: Scalar> Multivector<Pga3, T> {
    /// The plane `a x + b y + c z + d = 0`, as the vector `a e1 + b e2 + c e3 + d e0`.
    pub fn plane(a: T, b: T, c: T, d: T) -> Self {
        let [e0, e1, e2, e3] = [0, 1, 2, 3].map(Self::basis);
        e1 * a + e2 * b + e3 * c + e0 * d
    }

    /// The point with these coordinates, `e123 + x e032 + y e013 + z e021`.
    pub fn point(position: impl Into<[T; 3]>) -> Self {
        let [_, e1, e2, e3] = [0, 1, 2, 3].map(Self::basis);
        e1 * e2 * e3 + Self::direction(position)
    }

    /// The point at infinity in a direction, `x e032 + y e013 + z e021`.
    pub fn direction(direction: impl Into<[T; 3]>) -> Self {
        let [e0, e1, e2, e3] = [0, 1, 2, 3].map(Self::basis);
        let [x, y, z] = direction.into();
        e0 * (e3 * e2 * x + e1 * e3 * y + e2 * e1 * z)
    }
}

impl<T: Real> Multivector<Pga3, T> {
    /// The coordinates of a point, or `None` if it is infinitely far away.
    pub fn position(self) -> Option<[T; 3]> {
        // The complement of a point is `-(w e0 + x e1 + y e2 + z e3)`.
        let vector = self.complement();
        let [w, x, y, z] = [0, 1, 2, 3].map(|i| vector[Blade::vector(i)]);
        (w != T::ZERO).then(|| [x / w, y / w, z / w])
    }
}
```

The rule from the plane still holds: **wedge to cross, vee to join.** Two points $P \vee Q$
give a line, and three points $P \vee Q \vee R$ give a plane. A plane and a line meet in the
point $\pi \wedge L$. For a plane of size 1, $\pi \vee P$ is the distance of the point,
positive on the side to which the normal points. If you see the three corners $P, Q, R$ in
counterclockwise order, that is your side.

As an example, take a sloping table top through three points, and a drill that comes down
vertically:

```rust
// A table top through three points, and a drill along a line.
let [p, q, r] = [[0.0, 0.0, 1.0], [2.0, 0.0, 1.0], [0.0, 1.0, 1.5]].map(M::point);
let table = p.vee(q).vee(r).normalized().ok_or("points on a line")?;
let drill = M::point([1.0, 0.4, 3.0]).vee(M::direction([0.0, 0.0, -1.0]));
let hole = table.wedge(drill);
println!("table    {table:.3}");
println!("drill    {drill}");
println!("hole     {:.2}", place(hole)?);
let tip = M::point([1.0, 0.4, 3.0]);
println!("tip      {:.3} above the table", table.vee(tip).scalar());
let foot = tip.onto(table).ok_or("no plane")?;
println!("nearest  {:.2}", place(foot)?);
```

```text
table    -0.894 e0 - 0.447 e2 + 0.894 e3
drill    -0.4 e01 + e02 - e12
hole     1.00 e1 + 0.40 e2 + 1.20 e3
tip      1.610 above the table
nearest  1.00 e1 + 1.12 e2 + 1.56 e3
```

The plane is $-0.447\thinspace y + 0.894\thinspace z - 0.894 = 0$. You can check that $(1, 0.4, 1.2)$
satisfies the equation. The hole is straight below the tip of the drill, 1.8 away, but the
nearest point of the table is another one, and it is only 1.61 away.

### Lines have six numbers

There are six basis bivectors, so a line has six coefficients. Three of them, those of
$\mathbf{e} _{23}$, $\mathbf{e} _{31}$ and $\mathbf{e} _{12}$, give the direction, as the plane
perpendicular to the line. The other three contain $\mathbf{e}_0$ and say where the line is.
For the line through $P$ and $Q$ they are
$\mathbf{e}_0 \wedge (\mathbf{p} \times \mathbf{q})$, and the size of the line is the
distance of $P$ and $Q$. Julius Plücker introduced these six numbers in the 19th century,
long before anybody saw an algebra behind them.

Not every bivector is a line. Six numbers are too many. A line in space has only four
degrees of freedom, and one more number is the size, which makes five. The product of two
vectors satisfies $L \wedge L = 0$, and that is the missing condition. What are the
bivectors that violate it? Keep the question in mind. The answer is the subject of this
chapter.

Two lines in space usually miss each other. Their join is a number, and it answers how
closely. For unit lines, $|L_1 \vee L_2|$ is the distance times the sine of the angle
between them:

```rust
// Two bores through a block, in millimeters.
let first = M::point([0.0, 20.0, 15.0]).vee(M::direction([1.0, 0.0, 0.0]));
let second = M::point([30.0, 0.0, 12.5]).vee(M::direction([0.6, 0.64, 0.48]));
let cosine = -first.scalar_product(second);
let gap = first.vee(second).scalar().abs() / (1.0 - cosine * cosine).sqrt();
println!("\nbores    pass each other at {gap:.2} mm");
```

```text
bores    pass each other at 10.00 mm
```

If the first bore has a radius of 4 mm and the second one of 5 mm, there is 1 mm of metal
left between them. The formula divides by the sine, so parallel lines need a different one.
An exercise asks for it.

## Motors

A rotation is a product of two planes that cross, and a translation of two that are
parallel. With a unit line $L$ as the axis, and a vector $\mathbf{t}$ for the shift,

$$
R = e^{-\theta L/2}, \qquad T = 1 - \tfrac12\thinspace \mathbf{e}_0\thinspace \mathbf{t}
$$

Unit lines square to $-1$, like the points of the plane. The rotors of Chapter 8 are the
case in which $L$ passes through the origin. Then the line has no part with $\mathbf{e}_0$,
and $\mathbf{e} _{12}$ is the third axis. In the plane, you turned *around* the point
$\mathbf{e} _{12}$. In space, you turn around the line $\mathbf{e} _{12}$. In both cases you
turn *in* the plane with this name.

Every product of such elements is an even versor of `Pga3`. It has a name of its own, **motor**,
because it moves things. There are eight even blades, so a motor has eight numbers. The
library defines no new type for motors, because `Versor<Pga3>` is just that. It adds the
constructors:

```rust
impl Versor<Pga3> {
    /// The rotation by an angle around a line, or `None` if the line is at infinity.
    ///
    /// Seen from the end of the line, a positive angle turns counterclockwise.
    pub fn rotation(axis: Multivector<Pga3>, angle: f64) -> Option<Self> {
        Some(Self::exp(axis.normalized()? * angle))
    }

    /// The translation by a vector.
    pub fn translation(by: impl Into<[f64; 3]>) -> Self {
        let [e0, e1, e2, e3] = [0, 1, 2, 3].map(Multivector::basis);
        let [x, y, z] = by.into();
        Self::exp(e0 * (e1 * x + e2 * y + e3 * z))
    }
}

/// A rotation around the origin.
impl From<Rotor3> for Versor<Pga3> {
    fn from(rotor: Rotor3) -> Self {
        let rotor = Multivector::<G3>::from(Versor::<G3>::from(rotor));
        Self::from_checked(embed(rotor))
    }
}

/// The same element in the larger algebra, whose first basis vector is new.
pub(crate) fn embed(element: Multivector<G3>) -> Multivector<Pga3> {
    let terms = element.terms();
    terms
        .map(|(b, x)| (Blade::from_bits(b.bits() << 1), x))
        .collect()
}
```

Motors compose with `*`, and the second motion stands on the left, as for rotors. They act
with `apply` on points, lines and planes. Nobody has to remember that a normal turns but
does not shift, or how the six numbers of a line change under a motion. The sandwich knows
it.

## Screws

Turn a bolt. It turns around its axis and slides along it at the same time, and the two do
not disturb each other. You could also turn first and slide afterwards. As in the last
sections of Chapter 16, two motions that commute have one common exponential, the
exponential of the sum. What is the sum here?

The slide along $L$ is generated by a bivector at infinity. In `Pga3` there is a short way
to write it. The unit volume $I = \mathbf{e} _{0123}$ squares to zero, and it commutes with
every bivector. The product $I L$ keeps the three numbers for the direction of $L$, but
attaches them to $\mathbf{e}_0$. That is exactly the generator of a translation along the
line, up to its sign. So for a turn by $\theta$ and a slide by $d$:

$$
M = e^{-\Theta/2}, \qquad \Theta = (\theta - d\thinspace I)\thinspace L
$$

A positive $d$ moves the way a right-handed screw advances. Now look at the square of the
exponent:

$$
\Theta \wedge \Theta = 2\theta d\thinspace I
$$

It is zero only if the motion is a pure turn or a pure slide. So this is what the other
bivectors are: **a line with a slide is a screw**, and every bivector of `Pga3` is one.

![A plate moves along a screw: it turns around the axis L and slides along it.](../images/ch18-screw.svg)

In code, a screw is a small struct, and the formula is its conversion into a motor:

```rust
/// A turn around a line, combined with a slide along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screw {
    /// The axis, a line of size 1.
    pub axis: Multivector<Pga3>,
    /// The angle of the turn, in radians.
    pub angle: f64,
    /// The distance of the slide, positive in the direction of the axis.
    pub slide: f64,
}

/// The motion `e^(-Θ/2)` with `Θ = (angle - slide I) axis`.
impl From<Screw> for Versor<Pga3> {
    fn from(Screw { axis, angle, slide }: Screw) -> Self {
        let amount = Multivector::from(angle) + Multivector::term(VOLUME, -slide);
        Self::exp(amount * axis)
    }
}

impl Screw {
    /// The theorem of Chasles: the screw that does the same as a motion.
    ///
    /// `None` if the motion does not turn, because then it has no particular axis, or
    /// if it contains a mirror.
    pub fn of(motion: Versor<Pga3>) -> Option<Self> {
        let turn = motion.log()?;
        let angle = turn.norm();
        if angle < 1e-8 {
            return None;
        }
        // Θ² = -(angle - slide I)² = -angle² + 2 angle slide I.
        let slide = (turn * turn)[VOLUME] / (2.0 * angle);
        // Divide Θ by `angle - slide I`.
        let inverse = Multivector::from(1.0) + Multivector::term(VOLUME, slide / angle);
        Some(Self {
            axis: inverse * turn * (1.0 / angle),
            angle,
            slide,
        })
    }
}
```

A normal M8 bolt advances by 1.25 mm in each turn. Give it three and a quarter turns:

```rust
// An M8 bolt advances by 1.25 mm per turn. Give it three and a quarter turns.
let axis = M::point([5.0, 0.0, 0.0]).vee(M::direction([0.0, 0.0, 1.0]));
let turns = 3.25;
let screw = Screw {
    axis,
    angle: turns * TAU,
    slide: turns * 1.25,
};
let bolt = Versor::from(screw);
println!("\naxis     {axis}");
println!("motor    {bolt:.4}");
let mark = M::point([9.0, 0.0, 0.0]);
println!("a mark   {:.4}", place(bolt.apply(mark))?);
// The turn and the slide, one after the other, in both orders.
let turn = Versor::<Pga3>::rotation(axis, screw.angle).ok_or("no axis")?;
let slide = Versor::<Pga3>::translation([0.0, 0.0, screw.slide]);
println!("turn, then slide: {:.4}", slide * turn);
println!("slide, then turn: {:.4}", turn * slide);
```

```text
axis     -5 e02 + e12
motor    -0.7071 - 3.5355 e02 + 0.7071 e12 + 1.4363 e03 - 1.4363 e0123
a mark   5.0000 e1 + 4.0000 e2 + 4.0625 e3
turn, then slide: -0.7071 - 3.5355 e02 + 0.7071 e12 + 1.4363 e03 - 1.4363 e0123
slide, then turn: -0.7071 - 3.5355 e02 + 0.7071 e12 + 1.4363 e03 - 1.4363 e0123
```

The mark on the head has moved by a quarter turn, from $(9, 0)$ to $(5, 4)$, and up by
$3.25 \cdot 1.25 = 4.0625$ mm. The two orders of turning and sliding give the same motor.
Note that the motor has forgotten the three complete turns. It knows where things end up,
not how they got there.

### A number with a slide in it

The factor $\theta - d\thinspace I$ is made of an ordinary number and a multiple of something that
squares to zero. We met such numbers in Chapter 11, under the name of dual numbers. For them
every power series stops early, because $I^2 = 0$. In particular

$$
\cos(\varphi + \delta\thinspace I) = \cos\varphi - \delta\thinspace \sin\varphi\enspace I
$$

and similarly for the sine. With $\varphi = \theta/2$ and $\delta = -d/2$, the exponential
of a screw is therefore only the formula for a rotor, with a dual number as the angle:

$$
M = \cos\tfrac{\theta - dI}{2} - \sin\tfrac{\theta - dI}{2}\enspace L
$$

Written out, that is a motor with its eight coefficients:

$$
M = \cos\tfrac\theta2 + \tfrac d2 \sin\tfrac\theta2\thinspace I - \left(\sin\tfrac\theta2 - \tfrac d2 \cos\tfrac\theta2\thinspace I\right) L
$$

Compare it with the output above. The coefficient of `e0123` is
$\frac{4.0625}{2} \sin\frac\theta2 = -1.4363$.

## The theorem of Chasles

A crate is turned by 90° where it stands and then carried away. Its motion has no visible
axis. The theorem says that there is one, and in algebraic form the proof takes one line: *the
logarithm of a motor is a bivector, and every bivector of `Pga3` is a screw.* The logarithm
solves the last formula for $\Theta$:

```rust
impl Versor<Pga3> {
    /// The bivector `Θ` with `M = e^(-Θ/2)`, or `None` for an odd number of mirrors.
    ///
    /// Of the two motors `M` and `-M`, the one with the smaller angle is taken.
    pub fn log(self) -> Option<Multivector<Pga3>> {
        if self.is_odd() {
            return None;
        }
        let motor = Multivector::from(self);
        let motor = if motor.scalar() < 0.0 { -motor } else { motor };
        let bivector = motor.grade(2);
        let (cos, sin) = (motor.scalar(), bivector.norm());
        // For small angles the factor tends to 2, and the rest vanishes.
        if sin < 1e-8 {
            return Some(bivector * -2.0);
        }
        let angle = 2.0 * sin.atan2(cos);
        let along = motor[VOLUME] * (angle * cos / sin - 2.0) / (sin * sin);
        let factor = Multivector::from(angle / sin) + Multivector::term(VOLUME, along);
        Some(-(factor * bivector))
    }

    /// The motion a fraction `t` of the way from `self` to `target`, along a screw.
    ///
    /// `None` if one of the two contains a mirror and the other does not.
    pub fn interpolate(self, target: Self, t: f64) -> Option<Self> {
        let step = (target * self.inverse()).log()?;
        Some(Self::exp(step * t) * self)
    }
}
```

The number part and the size of the bivector part give the angle, as for `Rotor3`. The
coefficient of $I$ gives the slide. `factor` is a dual number again, by which the bivector
part has to be multiplied. For very small angles the code cannot divide by the sine, but in
this case the bivector itself is the answer, up to the factor $-2$. That is also the branch
for pure translations. The tests approach the limit from both sides.

Now split the logarithm into axis, angle and slide. This is `Screw::of` in the listing
above, and here is the crate:

```rust
// A crate is turned by 90° where it stands, then carried to another place.
let up = M::point([0.0; 3]).vee(M::direction([0.0, 0.0, 1.0]));
let turn = Versor::<Pga3>::rotation(up, FRAC_PI_2).ok_or("no axis")?;
let carried = Versor::<Pga3>::translation([3.0, 1.0, 2.0]) * turn;
let Screw { axis, angle, slide } = Screw::of(carried).ok_or("it does not turn")?;
println!("\ncarried  {carried:.3}");
println!("axis     {axis:.3}");
let foot = M::point([0.0; 3]).onto(axis).ok_or("no line")?;
println!("through  {:.2}", place(foot)?);
println!("angle    {:.1}°, slide {slide:.2}", angle.to_degrees());
```

```text
carried  0.707 - 1.414 e01 + 0.707 e02 - 0.707 e12 - 0.707 e03 + 0.707 e0123
axis     2.000 e01 - 1.000 e02 + 1.000 e12
through  1.00 e1 + 2.00 e2
angle    90.0°, slide 2.00
```

The crate has turned around the vertical line through $(1, 2)$ and has been lifted by 2.
Check it with the corner at the origin: its position relative to the axis is $(-1, -2)$,
which a quarter turn changes to $(2, -1)$, so it arrives at $(3, 1)$, as it should.

A motion without a turn has no particular axis, and `Screw::of` returns `None` for it. Any
line in the direction of the shift would do.

## From one pose to another

Chapter 8 used the logarithm to interpolate between two attitudes. The same three lines work
for motors: take the motion from start to target, its logarithm, a fraction of it, and the
exponential of that. The result is an even movement along one screw:

```rust
let corner = M::point([1.0, 0.0, 0.0]);
let start = Versor::identity();
for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
    let motion = start.interpolate(carried, t).ok_or("a mirror")?;
    println!("t = {t:.2} {:.3}", place(motion.apply(corner))?);
}
```

```text
t = 0.00 1.000 e1
t = 0.25 1.765 e1 + 0.152 e2 + 0.500 e3
t = 0.50 2.414 e1 + 0.586 e2 + 1.000 e3
t = 0.75 2.848 e1 + 1.235 e2 + 1.500 e3
t = 1.00 3.000 e1 + 2.000 e2 + 2.000 e3
```

The usual alternative interpolates the rotation and the translation separately:

```rust
/// A pose as most programs store it: turn first, then shift.
#[derive(Clone, Copy)]
struct Pose {
    turn: Rotor3,
    shift: Vector3,
}

impl Pose {
    fn apply(self, point: Vector3) -> Vector3 {
        self.turn.rotate(point) + self.shift
    }

    /// Turns evenly while the origin moves along a straight line.
    fn interpolate(self, target: Self, t: f64) -> Self {
        Self {
            turn: self.turn.interpolate(target.turn, t),
            shift: self.shift + (target.shift - self.shift) * t,
        }
    }
}

impl From<Pose> for Motor {
    fn from(pose: Pose) -> Self {
        Self::translation(pose.shift) * Self::from(pose.turn)
    }
}
```

Both are correct at the ends, and they differ in between. Take two poses of a scanner that
are 400 mm apart and turned by 120°, and follow the origin of its coordinates:

```rust
// Two poses of a scanner, in millimeters: 400 mm apart, turned by 120°.
let start = Pose {
    turn: Rotor3::IDENTITY,
    shift: Vector3::default(),
};
let end = Pose {
    turn: Rotor3::exp(Bivector3::E12 * 120_f64.to_radians()),
    shift: Vector3::new(400.0, 0.0, 0.0),
};
println!("\nt     separate      motor");
for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
    let straight = start.interpolate(end, t).apply(Vector3::default());
    let motor = Motor::from(start).interpolate(end.into(), t);
    let screw = motor.and_then(|m| place(m, Vector3::default()));
    let screw = screw.ok_or("no point")?;
    // `{:<14}` would reach the numbers, not the whole text: format it first.
    println!("{t:.2}  {:<14}{screw:.1}", format!("{straight:.1}"));
}
```

```text
t     separate      motor
0.00  0             0
0.25  100.0 e1      84.5 e1 - 84.5 e2
0.50  200.0 e1      200.0 e1 - 115.5 e2
0.75  300.0 e1      315.5 e1 - 84.5 e2
1.00  400.0 e1      400.0 e1
```

The separate method moves the origin along a straight line. The motor takes it along an arc
that is 115 mm away from the line in the middle. Which one is better? It depends on what you
want. If a hand has to pass through a slot, a straight line for the *right point* is what
you need, and the motor is the wrong choice.

The straight line has a hidden condition, however. It is straight only for the point that
somebody has chosen as the origin of the scanner. Let another programmer put the origin into
the lens, 150 mm away, and describe the same two poses:

```rust
// Describe the same two poses with the origin at another place of the scanner.
let lens = Vector3::new(0.0, 150.0, 0.0);
let moved = |pose: Pose| Pose {
    shift: pose.apply(lens),
    ..pose
};
let half = |a: Pose, b: Pose| a.interpolate(b, 0.5);
let by_body = half(start, end).apply(lens);
let by_lens = half(moved(start), moved(end)).apply(Vector3::default());
println!("\nlens halfway, separate  {by_body:.1} or {by_lens:.1}");
let half = |a: Pose, b: Pose| Motor::from(a).interpolate(b.into(), 0.5);
let by_body = half(start, end).and_then(|m| place(m, lens));
let by_lens = half(moved(start), moved(end));
let by_lens = by_lens.and_then(|m| place(m, Vector3::default()));
let (Some(by_body), Some(by_lens)) = (by_body, by_lens) else {
    return Err("no point");
};
println!("lens halfway, motor     {by_body:.1} or {by_lens:.1}");
```

```text
lens halfway, separate  70.1 e1 + 75.0 e2 or 135.0 e1 + 37.5 e2
lens halfway, motor     70.1 e1 - 40.5 e2 or 70.1 e1 - 40.5 e2
```

With the separate method, the lens is in two different places, 75 mm apart, for the same
poses and the same $t$. The motion depends on a choice that has nothing to do with the
scanner. The screw does not depend on it, because the axis belongs to the motion itself.

## Motors, matrices and dual quaternions

| | Motor | 3×4 matrix | Dual quaternion |
|---|---|---|---|
| Numbers stored | 8 | 12 | 8 |
| Multiplications to compose | 48 | 36 | 48 |
| Repairing rounding errors | one short formula | orthogonalization | one short formula |
| Acts on planes and lines | the same sandwich | other matrices | with extra rules |
| Interpolation | logarithm | after conversion | logarithm |

A motor has 64 products of coefficients to compute when it is multiplied by another one, and
a quarter of them vanish because of $\mathbf{e}_0^2 = 0$. A matrix is cheaper, and moving a
point by a matrix is much cheaper than any sandwich. Chapter 22 measures both. So the advice
of Chapter 9 stands: compose, invert and interpolate with motors, and convert to a matrix
once when a million points are waiting.

```rust
impl Versor<Pga3> {
    /// The motion as three rows of a matrix: the turned basis vectors and the new
    /// origin.
    pub fn to_matrix(self) -> [[f64; 4]; 3] {
        type M = Multivector<Pga3>;
        let columns = [
            M::direction([1.0, 0.0, 0.0]),
            M::direction([0.0, 1.0, 0.0]),
            M::direction([0.0, 0.0, 1.0]),
            M::point([0.0, 0.0, 0.0]),
        ]
        .map(|element| self.apply(element).complement());
        // The weight of the moved origin, which is negative for a mirror.
        let weight = columns[3][Blade::vector(0)];
        [1, 2, 3].map(|row| columns.map(|c| c[Blade::vector(row)] / weight))
    }

    /// The versor that does the same as a matrix, or `None` if it is not a rigid
    /// motion.
    ///
    /// A matrix that contains a mirror gives an odd versor.
    pub fn from_matrix(rows: [[f64; 4]; 3]) -> Option<Self> {
        let [e1, e2, e3] = [0, 1, 2].map(Multivector::<G3>::basis);
        let map = LinearMap::from_fn(|v: Multivector<G3>| {
            let [x, y, z] = [e1, e2, e3].map(|e| v.scalar_product(e));
            let [a, b, c] = rows.map(|r| r[0] * x + r[1] * y + r[2] * z);
            e1 * a + e2 * b + e3 * c
        });
        let turn = Multivector::from(Versor::<G3>::from_map(&map)?);
        let shift = Self::translation(rows.map(|row| row[3]));
        Some(shift * Self::from_checked(embed(turn)))
    }
}
```

`from_matrix` finds the rotation with the mirrors of Chapter 16, so it recognizes matrices
that are not rigid motions. Robots and cameras deliver their poses in this format:

```rust
// A pose from the file of a robot: millimeters, one row per coordinate.
let rows = [
    [0.0, -0.6, 0.8, 350.0],
    [1.0, 0.0, 0.0, -120.0],
    [0.0, 0.8, 0.6, 500.0],
];
let motor = Motor::from_matrix(rows).ok_or("not a rigid motion")?;
println!("motor          {motor:.3}");
let point = Vector3::new(10.0, 20.0, 30.0);
println!(
    "by motor       {:.3}",
    place(motor, point).ok_or("no point")?
);
let [x, y, z] = rows.map(|[a, b, c, d]| Vector3::new(a, b, c).dot(point) + d);
println!("by matrix      {:.3}", Vector3::new(x, y, z));
```

```text
motor          0.632 + 6.325 e01 + 69.570 e02 - 0.632 e12 - 232.427 e03 + 0.316 e13 - 0.316 e23 + 194.480 e0123
by motor       362.000 e1 - 110.000 e2 + 534.000 e3
by matrix      362.000 e1 - 110.000 e2 + 534.000 e3
```

**Dual quaternions** are the same algebra under another name, as quaternions were in Chapter 9.
The even elements of `Pga3` are pairs of quaternions, $q + q'\thinspace I$, and William Kingdon
Clifford, who gave our algebras their other name, wrote about them in 1873. If you have a
good library for dual quaternions, you have motors. What it usually lacks are the planes,
lines and points that a motor moves, in the same algebra.

### Rounding errors

Eight numbers for a motion that has six degrees of freedom: two conditions must hold, and
$M\widetilde{M} = 1$ contains both, one for the coefficient of 1 and one for that of $I$.
After many multiplications they hold only approximately. The remedy is to divide by the
square root of $M\widetilde{M}$, which is a dual number once more:

```rust
impl Versor<Pga3> {
    /// The motor nearest to an even element, to repair accumulated rounding errors.
    ///
    /// `None` if there is nothing to repair, because the element has the size zero.
    pub fn normalize(element: Multivector<Pga3>) -> Option<Self> {
        let element = element.even();
        // M M̃ = a + b I should be 1. Divide by its square root.
        let square = element * element.reverse();
        let (a, b) = (square.scalar(), square[VOLUME]);
        (a > 1e-24).then(|| {
            let correction =
                Multivector::from(1.0) + Multivector::term(VOLUME, -b / (2.0 * a));
            Self::from_checked(correction * element * (1.0 / a.sqrt()))
        })
    }
}
```

```rust
// A hundred thousand small steps, each with rounding errors.
let axis = M::point([30.0, 0.0, 0.0]).vee(M::direction([1.0, 2.0, 2.0]));
let step = Motor::rotation(axis, 0.01).ok_or("no axis")?;
let many = (0..100_000).fold(Motor::identity(), |all, _| step * all);
let error = |motor: Motor| {
    let motor = M::from(motor);
    (motor * motor.reverse() - M::from(1.0))
        .terms()
        .fold(0.0, |max: f64, (_, x)| max.max(x.abs()))
};
println!("\ndrift          {:.0e}", error(many));
let repaired = Motor::normalize(many.into()).ok_or("size zero")?;
println!("repaired       {:.0e}", error(repaired));
```

```text
drift          5e-13
repaired       1e-15
```

After 100,000 steps the error is still tiny, and one repair removes it.

## At work: a bolt, a robot's wrist, a scanner

**Computer science.** You have seen the main uses already. The pose of a camera or a robot's
hand is a motor. The step from one joint of an arm to the next is a motor, and the whole arm
is a product of motors (Volume 4, Chapter 9). Two scans of the same object, taken from two
positions, differ by a motor, and finding it is a problem in Volume 4, Chapter 10.

**Physics.** Bivectors of `Pga3` describe more than positions. A moving rigid body has at
every moment a rate $\Theta$, the logarithm of a tiny motion divided by the time. By the
theorem of Chasles, at every moment it moves along a screw, whose axis may change from
moment to moment. For a wheel that rolls on the road, the axis is the line on which it
touches the ground, and that is why the lower part of a photographed wheel looks sharper
than the upper part.

Forces belong here as well. A force acts along a *line*, and it makes a difference along
which one: push a door near its hinge. A line with a size is exactly a force with its line
of action. Add several of them, and the sum is in general not a line but a screw: a force
and a torque around the same axis, which engineers call a *wrench*. Volume 2, Chapter 8
builds the mechanics of rigid bodies on this pair of screws.

> [!TIP]
> The view `cargo run --example screw` in `viewer/` shows a plate between two poses, with
> its axis and the two paths of this chapter.

## Common confusions

**"Is $\mathbf{e} _{12}$ now a plane or a line?"** In `Pga3` it is the line in which the
planes $x = 0$ and $y = 0$ cross, the third axis. As the generator of a rotation, it turns
in the plane perpendicular to the line. The picture of a bivector as a turning plane and
that of an axis have become two views of one blade.

**"Is the screw the shortest path?"** It is an even motion with constant speed and constant
rate of turning. "Shortest" has no meaning here before you say how many millimeters are
worth one degree.

**"Can a motor turn by 270°?"** `log` takes the smaller angle, 90° in the other direction. A
motor stores the result of a motion. If you need full turns, as for the bolt, keep the
`Screw`.

**"Why does the compiler reject `Multivector::plane`?"** `Pga3` and the algebra of the next
chapter both have a function with this name. Say which one you mean:
`Multivector::<Pga3>::plane`. A type alias such as `M` in the examples does it for a whole
file.

## Summary

- In `Pga3`, vectors are planes, bivectors with $L \wedge L = 0$ are lines, and elements of
  grade 3 are points. Wedge to cross, vee to join.
- A motor is an even versor. It contains rotation and translation in eight numbers and moves
  planes, lines and points by the same sandwich.
- $M = e^{-\Theta/2}$ with $\Theta = (\theta - dI)L$ is a turn by $\theta$ around $L$ with a
  slide by $d$ along it.
- Every rigid motion is such a screw. The logarithm finds it.
- Interpolation along the screw does not depend on the choice of the origin.
- Matrices compose and move points faster. Motors are smaller, easy to repair and to
  interpolate. Dual quaternions are motors.

## Exercises

1. Which line do the planes $x = 1$ and $z = 2$ have in common? Write it as a bivector, and
   find its direction and the point nearest to the origin.
   *Hint:* $(\mathbf{e}_1 - \mathbf{e}_0) \wedge (\mathbf{e}_3 - 2\thinspace \mathbf{e}_0)$.

2. Show that $I = \mathbf{e} _{0123}$ commutes with $\mathbf{e} _{12}$ and with
   $\mathbf{e} _{01}$, but not with $\mathbf{e}_1$. What is $I^2$?
   *Hint:* count how many vectors have to change places.

3. Write a function for the distance between any two lines that also works if they are
   parallel.
   *Hint:* take a point on the first line. For a line $L$ of size 1, what is the size of
   $L \vee P$?

4. A spiral staircase makes one turn in 3 m of height. A person walks from the bottom to a
   door 7 m higher. Describe the motion with a `Screw`, and find out which angle `Screw::of`
   reports for the motor. Why?
   *Hint:* 7 m are $2\frac13$ turns.

5. Compose two half turns around the third axis and around a parallel axis at the distance
   $a$. Then do the same with two axes that cross at a right angle, and with two that pass
   each other at a right angle at the distance $a$. Which motions do you get?
   *Hint:* the motor is the product of the two lines, up to its sign. `Screw::of` checks
   your answer.

6. Take the motor of a crate, disturb all eight coefficients by a thousandth, and compare
   `normalize` with what you get if you only divide by the norm. Move two points and the
   line through them with both elements. What is different?
   *Hint:* look at $M\widetilde{M}$, and at $L \wedge L$ for the moved line.
