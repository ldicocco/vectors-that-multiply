# Chapter 21 · Curves, Fields and a First Look at ∇

A railway engineer who lays a curve cares about two things: how fast the direction changes,
and in which plane. The first is a number, the curvature; the second is usually described by
an arrow perpendicular to the track, pointing out of the ground, where nothing is happening.
You know by now what this course will say about that arrow. The change of direction happens
in a plane, and the natural answer is a bivector.

The second half of the chapter goes from curves to fields: a temperature at every point of a
plate, a velocity at every point of a river. Their derivatives are described by three
operations, gradient, divergence and curl, that look unrelated when you first meet them.
They are one operation. The symbol $\nabla$ is a vector, and vectors multiply.

**In this chapter you will learn:**

- velocity, acceleration and curvature, with the curvature as a bivector;
- how a frame carried along a curve turns, and why there are two good ways to carry it;
- the gradient as the vector that contains all slopes;
- divergence and rotation as the two halves of one geometric product;
- what this chapter leaves for Volume 3.

## Curves

A point moves through space, and $\mathbf{x}(t)$ is its position at the time $t$. The
velocity is $\mathbf{v} = \dot{\mathbf{x}}$ and the acceleration
$\mathbf{a} = \dot{\mathbf{v}}$. What do two vectors do in this course? They are multiplied:

$$
\mathbf{v}\thinspace \mathbf{a} = \mathbf{v} \cdot \mathbf{a} + \mathbf{v} \wedge \mathbf{a}
$$

The number is positive if the acceleration points forward. It says how the *speed* changes.
The bivector is zero if the acceleration points exactly forward or backward. It says how the *direction*
changes, and in which plane.

To see this precisely, split the acceleration. Let $s$ be the speed, $\mathbf{T}$ the unit
vector forward, and $\mathbf{N}$ the unit vector toward the inside of the bend. On a circle
of radius $r$, the acceleration toward the inside is $s^2/r$, as you know from Chapter 5. In
general,

$$
\mathbf{a} = \dot{s}\thinspace \mathbf{T} + s^2 \kappa\thinspace \mathbf{N}
$$

where $\kappa$ is one over the radius of the circle that fits the curve best at this point.
This number is the **curvature**. With $\mathbf{v} = s\thinspace \mathbf{T}$, the outer product is
$\mathbf{v} \wedge \mathbf{a} = s^3 \kappa\thinspace \mathbf{T} \wedge \mathbf{N}$. The change of
speed has dropped out. Divide by $s^3$, and the speed is gone as well:

$$
K = \frac{\mathbf{v} \wedge \mathbf{a}}{|\mathbf{v}|^3} = \kappa\thinspace \mathbf{T} \wedge \mathbf{N}
$$

This bivector depends only on the shape of the curve. Its size is the curvature, its plane
is the plane of the best circle, and its orientation says to which side the curve bends.

The new module `calculus` computes it. Both derivatives come from the dual numbers of
Chapter 20:

```rust
/// The motion of a point at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Where the point is.
    pub position: Vector3,
    /// The first derivative.
    pub velocity: Vector3,
    /// The second derivative.
    pub acceleration: Vector3,
}

impl Moment {
    /// Differentiates a curve twice, with dual numbers whose parts are dual numbers.
    pub fn of(curve: impl Fn(Dual<Dual>) -> [Dual<Dual>; 3], time: f64) -> Self {
        let coordinates = curve(Dual::variable(Dual::variable(time)));
        Self {
            position: coordinates.map(|x| x.value.value).into(),
            velocity: coordinates.map(|x| x.value.slope).into(),
            acceleration: coordinates.map(|x| x.slope.slope).into(),
        }
    }

    /// The curvature `v ∧ a / |v|³`: one over the radius of the circle that fits best,
    /// in the plane of that circle.
    ///
    /// `None` if the point stands still.
    pub fn curvature(self) -> Option<Bivector3> {
        let speed = self.velocity.length();
        let area = self.velocity.wedge(self.acceleration);
        (speed > 0.0).then(|| area / speed.powi(3))
    }
}
```

A curve is given as a function from a number to three coordinates. The number is a dual
number of dual numbers. Of the four parts of the result, `value.value` is the position,
`value.slope` the first derivative and `slope.slope` the second.

## At work: how to lay a railway curve

**Physics and engineering.** A straight track shall go over into a curve with a radius of
400 m. The simplest construction is to join the straight line and the circle so that they
touch. There is no kink, and on the map it looks perfect. A second track begins with a *cubic
parabola*, $y = x^3/(6rl)$, over a length of $l = 60$ m:

```rust
/// The radius of the curve, and the length of the gentle beginning, in meters.
const RADIUS: f64 = 400.0;
const LENGTH: f64 = 60.0;

/// Straight on, then at once a circle that touches the straight line.
fn abrupt(x: Number) -> [Number; 3] {
    let zero = Number::from(0.0);
    let radius = Number::from(RADIUS);
    let y = if x < zero {
        zero
    } else {
        radius - (radius * radius - x * x).sqrt()
    };
    [x, y, zero]
}

/// Straight on, then a cubic parabola, whose bend grows with the distance.
fn gentle(x: Number) -> [Number; 3] {
    let zero = Number::from(0.0);
    let y = if x < zero {
        zero
    } else {
        x * x * x / Number::from(6.0 * RADIUS * LENGTH)
    };
    [x, y, zero]
}
```

![Two tracks and their curvature. The abrupt curve is a circle from the first point on, the gentle one bends more and more.](../images/ch21-track.svg)

A train passes both at 72 km/h, which is 20 m/s. The passengers feel the sideways
acceleration $s^2\kappa$:

```rust
// The train goes at 72 km/h.
let speed: f64 = 20.0;
let sideways = |curve: fn(Number) -> [Number; 3], x: f64| {
    let curvature = Moment::of(curve, x).curvature()?;
    Some(speed.powi(2) * curvature.inner(Bivector3::E12))
};
println!("     x   sideways acceleration (m/s²)");
println!("         abrupt   gentle");
for x in [-20.0, -0.1, 0.1, 20.0, 40.0, 60.0] {
    let abrupt = sideways(abrupt, x).ok_or("the train stands")?;
    let gentle = sideways(gentle, x).ok_or("the train stands")?;
    println!("{x:6.1}   {abrupt:5.3}    {gentle:5.3}");
}
```

```text
    x   sideways acceleration (m/s²)
        abrupt   gentle
-20.0   0.000    0.000
 -0.1   0.000    0.000
  0.1   1.000    0.002
 20.0   1.000    0.333
 40.0   1.000    0.666
 60.0   1.000    0.992
```

On the first track, the acceleration jumps from 0 to 1 m/s² at a single point. Everybody who
stands in the train is pushed sideways without a warning, and so are the rails. On the
second track, the same acceleration builds up over three seconds, and there is time to lean
into the curve. That is why railways and motorways have *transition curves*. On the map the
difference is small. The gentle track is only 1.5 m beside the straight line when the circle
begins.

(At 60 m the value is 0.992 and not 1, because the curvature of a cubic parabola grows only
approximately in proportion to the distance. The curve for which this holds exactly is the *clothoid*,
and it has no simple formula.)

We claimed that the curvature belongs to the track and not to the ride. Here is the test,
with the same place at three speeds, once with an additional acceleration forward:

```rust
// The curvature belongs to the track, not to the ride: go twice as fast,
// or speed up on the way, and it is the same.
let twice = |t: Number| gentle(Number::from(2.0) * t);
let hasty = |t: Number| gentle(t * t);
println!("\ncurvature at x = 36");
for moment in [
    Moment::of(gentle, 36.0),
    Moment::of(twice, 18.0),
    Moment::of(hasty, 6.0),
] {
    let curvature = moment.curvature().ok_or("no velocity")?;
    println!("speed {:4.1}: {curvature:.6}", moment.velocity.length());
}
```

```text
curvature at x = 36
speed  1.0: 0.001498 e12
speed  2.0: 0.001498 e12
speed 12.0: 0.001498 e12
```

## Frames along a curve

A camera moves along a path, or a cable is laid along a bent channel. Now it matters not
only where the curve goes, but also how the camera or the cable is turned around the
direction of the curve. We need a frame of three perpendicular unit vectors at every point,
whose first vector is $\mathbf{T}$.

Such a frame turns as it moves along. Chapter 8 described the velocity of a turning body
with a bivector, the rate of turning $\Omega$. The same formula holds here for each vector
of the frame:

$$
\dot{\mathbf{e}}_k = \mathbf{e}_k \rfloor \Omega
$$

If we measure the rate per meter of the curve, not per second, the first vector tells us a
part of $\Omega$. The direction $\mathbf{T}$ changes by $\kappa\thinspace \mathbf{N}$ per meter, and
since $\mathbf{T} \rfloor (\mathbf{T} \wedge \mathbf{N}) = \mathbf{N}$, the plane
$K = \kappa\thinspace \mathbf{T} \wedge \mathbf{N}$ does exactly that. What remains free is a
rotation in the plane perpendicular to $\mathbf{T}$. There are two natural choices.

**The frame of Frenet and Serret** takes $\mathbf{N}$, the direction toward the inside of
the bend, as the second vector. The third is $\mathbf{B} = \mathbf{T} \times \mathbf{N}$.
Its rate of turning is

$$
\Omega = \kappa\thinspace \mathbf{T} \wedge \mathbf{N} + \tau\thinspace \mathbf{N} \wedge \mathbf{B}
$$

The number $\tau$ is the **torsion**. It says how fast the curve leaves its own plane.
Textbooks write three equations at this place. They are the contractions of the three frame
vectors with this one bivector: $\dot{\mathbf{T}} = \kappa\thinspace \mathbf{N}$,
$\dot{\mathbf{N}} = -\kappa\thinspace \mathbf{T} + \tau\thinspace \mathbf{B}$ and
$\dot{\mathbf{B}} = -\tau\thinspace \mathbf{N}$. Check them, it takes three lines.

**The frame that does not twist** has $\Omega = K$ and nothing else. It turns as much as the
curve bends, and not at all around the direction of the curve.

The handrail of a spiral staircase is a helix, and a good example for both:

```rust
// Radius 1 m, and 3 m up in one turn.
let (radius, rise): (f64, f64) = (1.0, 3.0 / TAU);
let rail = |t: Dual<Dual>| {
    let [radius, rise] = [radius, rise].map(Dual::from);
    [radius * t.cos(), radius * t.sin(), rise * t]
};
let start = Moment::of(rail, 0.0);
let bend = start.curvature().ok_or("no velocity")?;
println!("velocity     {:.4}", start.velocity);
println!("acceleration {:.4}", start.acceleration);
println!(
    "curvature    {bend:.4}, best circle {:.4} m",
    1.0 / bend.area()
);
```

```text
velocity     1.0000 e2 + 0.4775 e3
acceleration -1.0000 e1
curvature    -0.3509 e31 + 0.7349 e12, best circle 1.2280 m
```

The acceleration points to the axis of the staircase, so this direction is $\mathbf{N}$. The
curvature lies mostly in the horizontal plane $\mathbf{e} _{12}$, tilted a little because the
rail rises. The best circle is larger than the staircase, with a radius of 1.23 m, since a
rising rail bends less than a level one.

Now carry a frame up without twisting it. This is easy with rotors. `Rotor3::between` finds
the rotation from one direction into the next, in the plane of the two, and this is the
plane $K$ of the bend. Multiply many small steps:

```rust
// Carry a frame up one turn. Each step turns it only as far as the rail bends.
let steps = 10_000_u32;
let direction = |i: u32| {
    let t = TAU * f64::from(i) / f64::from(steps);
    Moment::of(rail, t).velocity
};
let turn = (0..steps)
    .map(|i| Rotor3::between(direction(i), direction(i + 1)))
    .try_fold(Rotor3::exp(Bivector3::default()), |all, step| {
        Some(step? * all)
    })
    .ok_or("the rail turns back")?;
```

After one turn, the rail points in its first direction again, and $\mathbf{N}$ points to the
axis again. What about the frame that we have carried?

```rust
// After a full turn the rail points in the same direction again.
let along = start.velocity.normalized().ok_or("no velocity")?;
println!("\nalong the rail  {along:.4}");
println!("carried along   {:.4}", turn.rotate(along));
let twist = turn.log().inner(along.plane());
println!("the frame has turned by {:.2}°", twist.to_degrees());
let length_per_turn = TAU * start.velocity.length();
let torsion = rise / (radius * radius + rise * rise);
let expected = torsion * length_per_turn;
println!("torsion times length    {:.2}°", expected.to_degrees());
```

```text
along the rail  0.9024 e2 + 0.4309 e3
carried along   0.9024 e2 + 0.4309 e3
the frame has turned by -155.11°
torsion times length    155.11°
```

It has turned by $155°$ around the rail, *although no single step has turned it around the
rail*. Compared with it, the frame of Frenet and Serret turns the other way by the same
angle, and this angle is the torsion times the length.

This has practical consequences. If you clamp a cable to the rail and always keep the same
side toward the axis, you twist it by $155°$ in every turn. If you lay it without a twist,
the marks on its side wander around. For a camera that flies along a path, the frame of
Frenet and Serret is usually the wrong choice, for one more reason: on a straight piece, the
direction $\mathbf{N}$ does not exist, and where a curve changes from left to right it jumps
to the other side. The frame that does not twist has none of these problems. Its only
disadvantage is that you cannot compute it for a single point. You have to start somewhere
and go along the curve.

## The vector ∇

A **field** has a value at every point. The temperature of a plate is a field of numbers,
the velocity of water a field of vectors. Let us begin with numbers. How does the
temperature $f$ change if we start at a point and walk?

It depends on the direction. In the direction of $\mathbf{e}_1$, it is the partial
derivative of Appendix D, the ordinary derivative with the other coordinates held still. For
small steps the effects of the coordinates add up, so in the direction
$\mathbf{u} = u_1\mathbf{e}_1 + u_2\mathbf{e}_2 + u_3\mathbf{e}_3$ the slope is

$$
u_1 \frac{\partial f}{\partial x} + u_2 \frac{\partial f}{\partial y} + u_3 \frac{\partial f}{\partial z} = \mathbf{u} \cdot \nabla f
$$

A sum of products of components is a dot product. The second factor is the gradient
$\nabla f$, the vector with the slopes along the axes as components. It contains the slopes
in *all* directions. It points where the slope is largest, and perpendicular to it nothing
changes. The symbol itself, **nabla**, is what remains if you take away the function:

$$
\nabla = \mathbf{e}_1 \frac{\partial}{\partial x} + \mathbf{e}_2 \frac{\partial}{\partial y} + \mathbf{e}_3 \frac{\partial}{\partial z}
$$

This is an instruction, "differentiate and multiply by the basis vector", and it has the
form of a vector.

In code, first the slope in one direction. The coordinates get the direction as their slope,
and the field does the rest:

```rust
/// How fast a field changes if you start at `at` and walk along `direction`.
///
/// The field may have values of any grade: numbers, vectors, planes.
pub fn derivative_along<A: Algebra>(
    field: impl Fn(Multivector<A, Dual>) -> Multivector<A, Dual>,
    at: Multivector<A>,
    direction: Multivector<A>,
) -> Multivector<A> {
    let start = at.terms().zip(direction.terms());
    let start =
        start.map(|((blade, value), (_, slope))| (blade, Dual { value, slope }));
    let value = field(start.collect());
    value.terms().map(|(blade, x)| (blade, x.slope)).collect()
}
```

The function does not care whether the values of the field are numbers, vectors or planes.
The derivative of a multivector is a multivector. Now $\nabla$ is a sum over the basis
vectors:

```rust
/// The vector derivative `∇F`: the sum of `eₖ⁻¹` times the change of `F` along `eₖ`.
///
/// For a field of numbers it is the gradient. For a field of vectors its grade 0 is the
/// divergence, and its grade 2 the rotation, as a plane.
pub fn vector_derivative<A: Nondegenerate>(
    field: impl Fn(Multivector<A, Dual>) -> Multivector<A, Dual>,
    at: Multivector<A>,
) -> Multivector<A> {
    (0..)
        .take(A::BASIS.len())
        .map(Multivector::<A>::basis)
        .fold(Multivector::zero(), |sum, e| {
            // The square of `e` is 1 or -1, so its inverse is `e` times the square.
            let inverse = e * (e * e).scalar();
            sum + inverse * derivative_along(&field, at, e)
        })
}
```

The inverse of the basis vector makes no difference in the plane or in space, where
$\mathbf{e}_k^{-1} = \mathbf{e}_k$. In spacetime it does, and the function is ready for
Volume 3. The type bound `Nondegenerate` from Chapter 14 excludes algebras in which a basis
vector has no inverse.

### Divergence and rotation

What if the field $F$ consists of vectors? Then the product with the basis vectors is a
geometric product of vectors. In the plane, with
$F = F_1\thinspace \mathbf{e}_1 + F_2\thinspace \mathbf{e}_2$, there are four terms:

$$
\nabla F = \left(\frac{\partial F_1}{\partial x} + \frac{\partial F_2}{\partial y}\right) + \left(\frac{\partial F_2}{\partial x} - \frac{\partial F_1}{\partial y}\right)\mathbf{e}_{12}
$$

It has a number and a bivector, like every product of two vectors. So we can write

$$
\nabla F = \nabla \cdot F + \nabla \wedge F
$$

The number is called the **divergence**. If the water flows apart at a point, because there
is a spring, it is positive. The bivector is the **rotation** of the field. It says how fast
and in which plane the flow turns *at this point*. The textbooks for three dimensions use
the *curl* instead, the vector $\nabla \times F = -I\thinspace (\nabla \wedge F)$, by the same rule
that made a cross product from an outer product in Chapter 7. As always, the plane is more
direct, and it exists in every dimension.

Here are two results that you can predict. The field $F(\mathbf{x}) = \mathbf{x}$ points
away from the origin everywhere, and each coordinate contributes 1:

$$
\nabla\thinspace \mathbf{x} = 3
$$

in space, and 2 in the plane. In a body that turns at the rate $\Omega$, the point
$\mathbf{x}$ has the velocity $\mathbf{x} \rfloor \Omega$, and

$$
\nabla\thinspace (\mathbf{x} \rfloor \Omega) = 2\thinspace \Omega
$$

For $\Omega = \omega\thinspace \mathbf{e} _{12}$ the velocity is
$-\omega y\thinspace \mathbf{e}_1 + \omega x\thinspace \mathbf{e}_2$. Insert it into the formula above, and
both terms of the bracket give $\omega$. So the rotation of a field is *twice* the rate of
turning. This factor will remain with us. The tests of the module `calculus` check both
results at random points, and for random planes.

## At work: a disk, a whirlpool and a river

**Physics.** Does water that flows in circles turn? The question sounds silly. Put a small
wheel with paddles on the water, and look whether it turns *around itself* while it floats
along. The bivector $\nabla \wedge F$ answers this. The wheel turns at half this rate, by
the formula for the rigid body.

```rust
/// A turning disk: every point moves at the rate of 1 radian per second.
fn disk(x: D) -> D {
    x * D::unit_volume()
}

/// A whirlpool: the same directions, but the speed falls off as `1/r`.
fn whirlpool(x: D) -> D {
    x * D::unit_volume() * (Dual::from(1.0) / x.norm_squared())
}

/// A river that flows straight, faster toward the far bank.
fn river(x: D) -> D {
    D::basis(0) * x[Blade::vector(1)]
}

/// A spring in the middle, from which water runs in all directions.
fn spring(x: D) -> D {
    x * (Dual::from(1.0) / x.norm_squared())
}
```

![Three flows, with a small floating wheel. In the disk it turns, in the whirlpool it only travels around, and in the river it turns although the water flows straight.](../images/ch21-fields.svg)

The first field is a rotating disk of water, which moves like a solid body. The second one
is a whirlpool as it forms above a drain. The directions are the same, but the speed falls
off as one over the distance. The third is a river that flows straight, faster on one side
than on the other. The fourth is a spring.

```rust
let fields: [(&str, Field); 4] = [
    ("disk", disk),
    ("whirlpool", whirlpool),
    ("river", river),
    ("spring", spring),
];
let place = M::basis(0) * 2.0 + M::basis(1);
println!("∇F at the point {place}");
for (name, field) in fields {
    println!("{name:<10} {:.3}", vector_derivative(field, place));
}
```

```text
∇F at the point 2 e1 + e2
disk       2.000 e12
whirlpool  0
river      -1.000 e12
spring     0
```

The disk has the rotation 2, as expected. The *whirlpool has none*. A wheel in it travels
around the center, but keeps its orientation, like a cabin of a Ferris wheel. On its inner
side the water is faster, and on the outer side slower. This would turn it one way, the
curved path would turn it the other way, and with a speed that falls off as $1/r$ the two
effects cancel exactly.

In the straight river, on the other hand, a wheel turns, because one of its sides is in
faster water. The sign is negative, so it turns clockwise. Whether a flow turns and whether
its paths are curved are different questions.

If the whirlpool has no rotation anywhere, why does the water go around? Let us add up how
much of the flow goes along a closed path. For this sum, the **circulation**, the program
takes a circle of radius 1, once around the center and once beside it:

```rust
// How much of the flow goes along a circle, summed over small steps.
let circulation = |field: Field, center: M| {
    let steps = 1000_u32;
    let point = |i: u32| {
        let angle = TAU * f64::from(i) / f64::from(steps);
        center + M::basis(0) * angle.cos() + M::basis(1) * angle.sin()
    };
    let part = |i| {
        let (from, to) = (point(i), point(i + 1));
        let middle = (from + to) * 0.5;
        let value: D = middle.terms().map(|(b, x)| (b, x.into())).collect();
        let flow: M = field(value).terms().map(|(b, x)| (b, x.value)).collect();
        flow.scalar_product(to - from)
    };
    // In units of 2π, rounded; adding 0 turns a -0 into a 0.
    let sum = (0..steps).map(part).sum::<f64>() / TAU;
    (sum * 1000.0).round() / 1000.0 + 0.0
};
println!("\ncirculation / 2π   around the center   beside it");
for (name, field) in fields {
    let [here, there] =
        [M::zero(), M::basis(0) * 3.0].map(|center| circulation(field, center));
    println!("{name:<10}         {here:6.3}              {there:6.3}");
}
```

```text
circulation / 2π   around the center   beside it
disk                1.000               1.000
whirlpool           1.000               0.000
river              -0.500              -0.500
spring              0.000               0.000
```

For the disk and the river, the circulation is the rotation times the area of the circle, no
matter where it is. (The table shows it divided by $2\pi$. The area is $\pi$, so the disk
has $2\pi/2\pi = 1$.) For the whirlpool, it is zero for the circle beside the center and
$2\pi$ around it. All of the rotation sits in the one point where the formula divides by
zero. In a real whirlpool, a small core turns like the disk.

You have just seen a theorem: *what you collect along the edge is the sum of the derivative
inside.* In one dimension, this is the rule that an integral undoes a derivative. In its
general form, with $\nabla$, it contains the theorems of Gauss, Green and Stokes. Volume 3,
Chapter 2 is about it.

## The order matters

Since $\nabla$ is a vector and multivectors do not commute, there is a trap. It is safe to
pull a constant out of a derivative, but only on the *far* side. For the field
$F = \mathbf{x}$ and a constant vector $\mathbf{a}$ in space:

$$
\nabla(\mathbf{x}\thinspace \mathbf{a}) = 3\thinspace \mathbf{a}, \qquad \nabla(\mathbf{a}\thinspace \mathbf{x}) = -\mathbf{a}
$$

In the second case, $\mathbf{a}$ stands between the basis vectors, and
$\mathbf{e}_k\thinspace \mathbf{a}\thinspace \mathbf{e}_k$ is $\mathbf{a}$ if the two are parallel and
$-\mathbf{a}$ if they are perpendicular. One plus and two minuses remain. The product rule
needs the same care. Volume 3, Chapter 1 introduces a notation for it. In this volume,
`vector_derivative` always stands on the left and differentiates everything.

## What is left for later

In this chapter $\nabla$ is only defined and used. There is much more to it. The operator
can be *inverted*, which divergence alone and curl alone cannot. The fields with
$\nabla F = 0$ in the plane are an old acquaintance of mathematics, the complex functions
that have a derivative. In spacetime, the four equations of Maxwell become a single one,
$\nabla F = J$. All this is Part I and Part II of Volume 3.

## Common confusions

**"Is the curvature the rate of turning?"** Per meter, yes. Per second, multiply by the
speed. The acceleration contains the speed twice, once because you turn faster and once
because the velocity that turns is larger.

**"Which way does $\mathbf{T} \wedge \mathbf{N}$ turn?"** From forward toward the inside of
the bend. In the plane, a left bend is positive and a right bend negative, like the areas of
Chapter 3.

**"Is $\nabla$ really a vector?"** It multiplies like one, from the left. But it is an
operator that waits for a function, and $\nabla f$ and $f\thinspace \nabla$ are different things.

**"The water goes in circles, so the curl cannot be zero."** Curved paths are about how a
point moves. The rotation is about how a small neighborhood turns. The whirlpool has one
without the other, and the river has the other without the one.

## Summary

- The product $\mathbf{v}\thinspace \mathbf{a}$ says with its number how the speed changes, and with
  its bivector how the direction changes.
- $K = \mathbf{v} \wedge \mathbf{a}/|\mathbf{v}|^3$ is the curvature, with its plane. It
  depends on the curve and not on the speed.
- A frame along a curve has the rate of turning
  $\kappa\thinspace \mathbf{T} \wedge \mathbf{N} + \tau\thinspace \mathbf{N} \wedge \mathbf{B}$ if it follows
  the bend, and only the first term if it does not twist.
- $\nabla$ is a vector of derivatives. Applied to numbers it gives the gradient, applied to
  vectors the divergence and the rotation in one product.
- $\nabla\thinspace \mathbf{x} = 3$ in space, and $\nabla(\mathbf{x} \rfloor \Omega) = 2\thinspace \Omega$.
- A flow in circles may be without rotation, and a straight flow may have one.

## Exercises

1. What is the curvature of the parabola $y = x^2$ at its lowest point? Which circle fits
   best there? Do it by hand with $\mathbf{x} = t\thinspace \mathbf{e}_1 + t^2\thinspace \mathbf{e}_2$, and
   check it with `Moment::of`.
   *Hint:* at $t = 0$, $\mathbf{v} = \mathbf{e}_1$.

2. An ellipse has the half axes $a$ and $b$. Find the radius of the best circle at the end
   of the long axis and at the end of the short one.
   *Hint:* $\mathbf{x} = a\cos t\enspace \mathbf{e}_1 + b\sin t\enspace \mathbf{e}_2$.

3. The twist of a frame in one turn of a helix is $2\pi c/\sqrt{r^2 + c^2}$, where $2\pi c$
   is the rise per turn. What happens for a very flat and for a very steep helix? Explain
   both results without a formula.
   *Hint:* how does the direction $\mathbf{T}$ move in one turn?

4. Compute $\nabla F$ by hand for $F = x\thinspace \mathbf{e}_1 - y\thinspace \mathbf{e}_2$ and for
   $F = -y\thinspace \mathbf{e}_1 + x\thinspace \mathbf{e}_2$. Sketch both fields.
   *Hint:* one of them is a stream that hits a wall.

5. Show that the gradient of the distance $|\mathbf{x}|$ from the origin is the unit vector
   $\mathbf{x}/|\mathbf{x}|$. What is the gradient of $1/|\mathbf{x}|$? Check with
   `vector_derivative`.
   *Hint:* in which direction does the distance grow fastest, and how fast?

6. Change `circulation` so that the path is a square around the center, and then a circle of
   radius 3. What happens to the value for the whirlpool, and why?
   *Hint:* what is the rotation between the two paths?
