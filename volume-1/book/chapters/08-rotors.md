# Chapter 8 · Rotors

Take a book. Lay it on the table with the cover up and the spine to the left. Turn it a
quarter turn on the table, then tip it a quarter turn over its right edge. Now start again
and do the two steps in the other order. The book ends up in a different position.

In the plane this could not happen. All rotations took place in the same plane, their angles
simply added, and the order did not matter. In space every rotation brings its own plane
with it, and combining two of them is a real calculation. It is also a practical one.
Satellites, cameras, telescopes and robot hands must be turned from one **attitude**, the
way in which a body is oriented in space, to another, and the programs that do it need a
representation of rotations that composes well, does not break at special angles, and can be
repaired when rounding errors pile up.

We have that representation already. Two mirrors made a rotor in Chapter 6, and nothing in
the derivation was restricted to the plane.

**In this chapter you will learn:**

- why the sandwich $R\thinspace \mathbf{x}\thinspace \widetilde{R}$ rotates in space, and why one factor alone
  does not;
- how to write a rotation as the exponential of a bivector, and how to get the bivector
  back;
- how two rotations combine into one, and where its plane and angle come from;
- how to find the shortest rotation between two directions, and how to divide it into steps;
- why a full turn has the rotor $-1$;
- how rounding errors accumulate, and how to remove them.

## The sandwich in space

A rotation in space happens in a plane. Describe the plane by a unit bivector $B$, one with
$B^2 = -1$, and let $\theta$ be the angle, counted in the direction in which $B$ turns. The
rotor is the one of Chapter 6, with $B$ in place of the only plane we had there:

$$
R = \cos\frac{\theta}{2} - B\sin\frac{\theta}{2}, \qquad
\mathbf{x}' = R\thinspace \mathbf{x}\thinspace \widetilde{R}
$$

Why does it work? Split $\mathbf{x}$ into the part along the plane and the part across it,
as at the end of Chapter 7.

![A rotor turns the part of a vector along its plane by the angle θ and leaves the part across the plane alone.](../images/ch08-rotor.svg)

- The part $\mathbf{x} _\perp$ **across** the plane is perpendicular to both vectors that
  make up $B$. Moving it past $B$ costs two signs, which cancel. So it commutes with $B$ and
  with $R$, and
  $R\thinspace \mathbf{x} _\perp\widetilde{R} = \mathbf{x} _\perp R\widetilde{R} = \mathbf{x} _\perp$.
  It stays as it is.
- The part $\mathbf{x} _\parallel$ **along** the plane anticommutes with $B$, just as in two
  dimensions. So $R\thinspace \mathbf{x} _\parallel = \mathbf{x} _\parallel\widetilde{R}$, and
  $R\thinspace \mathbf{x} _\parallel\widetilde{R} = \mathbf{x} _\parallel\widetilde{R}^2$. The element
  $\widetilde{R}^2 = \cos\theta + B\sin\theta$ turns it by the whole angle, as in Chapter 5.

That is what a rotation does: turn the shadow in the plane, and keep the height above it.

> [!TIP]
> If you want to turn this picture with the mouse, run `cargo run --example rotor` in the
> directory `viewer/`. The first build takes a few minutes, because it compiles a graphics
> engine. The book does not depend on it.

Now you can see why Chapter 5's formula with a single factor is not enough. Multiply
$\mathbf{e}_3$ by $\cos\theta + \mathbf{e} _{12}\sin\theta$ from the right:

$$
\mathbf{e}_3(\cos\theta + \mathbf{e}_{12}\sin\theta) = \mathbf{e}_3\cos\theta + I\sin\theta
$$

The vector has shrunk, and a volume has appeared. The sandwich avoids this because the two
halves of the angle work together on the part in the plane and against each other on the
part across it.

## Plane and angle in one object

The formula for $R$ is again the exponential function, for the same reason as in the plane:
the powers of $B$ repeat the pattern $1, B, -1, -B$. Combine the plane $B$ and the angle
$\theta$ in one bivector $\Theta = \theta B$, whose size is the angle, and write

$$
R = e^{-\Theta/2}
$$

Every bivector gives a rotation. This matters more than it seems. Bivectors can be added and
scaled, they have three independent components, and none of them is forbidden. Rotors have
four components and the condition that their length is 1. So the exponential translates from
a space where we can calculate freely to the space where the rotations are.

In the library:

```rust
/// A rotation of space, stored as `cos(θ/2) - sin(θ/2) B` with a unit bivector `B`.
///
/// The field is private: every constructor makes sure that the length is 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotor3(Even3);

impl Rotor3 {
    /// The rotation that does nothing.
    pub const IDENTITY: Self = Self(Even3::ONE);

    /// The rotation by `angle` in a plane, in the direction the plane turns.
    ///
    /// Only the direction of `plane` matters; `None` if it is zero.
    pub fn new(plane: Bivector3, angle: f64) -> Option<Self> {
        Some(Self::exp(plane.normalized()? * angle))
    }

    /// The rotation `e^(-Θ/2)` with plane and angle given by one bivector `Θ`.
    pub fn exp(turn: Bivector3) -> Self {
        let angle = turn.area();
        let half = angle / 2.0;
        // sin(θ/2)/θ tends to 1/2 for small angles.
        let factor = if angle > 1e-8 {
            half.sin() / angle
        } else {
            0.5
        };
        Self(Even3 {
            scalar: half.cos(),
            bivector: turn * -factor,
        })
    }

    /// The rotated vector `R v R̃`.
    pub fn rotate(self, vector: Vector3) -> Vector3 {
        (self.0 * vector * self.0.reverse()).vector
    }

    /// The rotated plane `R B R̃`.
    pub fn rotate_plane(self, plane: Bivector3) -> Bivector3 {
        (self.0 * plane * self.0.reverse()).bivector
    }

    /// The opposite rotation.
    pub fn inverse(self) -> Self {
        Self(self.0.reverse())
    }
}

/// Composition: `(second * first)` rotates by `first`, then by `second`.
impl Mul for Rotor3 {
    type Output = Self;

    fn mul(self, first: Self) -> Self {
        Self(self.0 * first.0)
    }
}
```

`Rotor3` follows `Rotor2`: a newtype with a private field, so that every value outside the
module is a rotation. The constructor `new` returns an `Option`, because the zero bivector
names no plane. The constructor `exp` needs no `Option`, because the zero bivector is a
perfectly good *turn*: none at all. It does need care near zero. The unit bivector is
$\Theta$ divided by its size, and dividing two tiny numbers is dangerous, so `exp`
calculates $\sin(\theta/2)/\theta$ and replaces it by its limit $\frac12$ for very small
angles.

Rotating a plane uses the same sandwich as rotating a vector. If $\mathbf{a}$ and
$\mathbf{b}$ are both rotated, then the $\widetilde{R}$ of the first meets the $R$ of the
second in the product, and they cancel:

$$
(R\thinspace \mathbf{a}\thinspace \widetilde{R})(R\thinspace \mathbf{b}\thinspace \widetilde{R}) =
R\thinspace (\mathbf{a}\mathbf{b})\thinspace \widetilde{R}
$$

So one formula rotates vectors, areas, volumes, and other rotors. The last case is useful:
if $S$ is a rotation in some plane, then $R\thinspace S\thinspace \widetilde{R}$ is the rotation by the same
angle in the rotated plane.

## Two rotations make one

If $R_1$ acts first and $R_2$ second, the sandwich becomes
$R_2 R_1\thinspace \mathbf{x}\thinspace \widetilde{R_1}\widetilde{R_2}$, so the combined rotation has the
rotor $R_2 R_1$. The product of two rotors of length 1 has length 1, and it is even. In
space every such element has the form $\cos\frac{\theta}{2} - B\sin\frac{\theta}{2}$ for
some plane and some angle. Two rotations, one after the other, are always the same as a *single*
one. Euler proved this in 1775 with a clever drawing on a sphere, and here it is a statement
about which components a product has.

Consider a satellite with its antenna along $\mathbf{e}_1$. One command turns it by 90° in
the plane $\mathbf{e} _{12}$ (yaw), another by 90° in the plane $\mathbf{e} _{31}$ (pitch).
The program `code/examples/ch08_attitude.rs` gives both commands in both orders:

```rust
let yaw = turn(Bivector3::E12, FRAC_PI_2);
let pitch = turn(Bivector3::E31, FRAC_PI_2);
let antenna = Vector3::E1;
println!("yaw, then pitch: {:.1}", (pitch * yaw).rotate(antenna));
println!("pitch, then yaw: {:.1}", (yaw * pitch).rotate(antenna));

// Any two rotations make one: here is its plane and its angle.
let both = (pitch * yaw).log();
println!(
    "one turn of {:.0}° in the plane {:.3}",
    both.area().to_degrees(),
    both.normalized().expect("a real turn")
);
```

```text
yaw, then pitch: 1.0 e2
pitch, then yaw: -1.0 e3
one turn of 120° in the plane 0.577 e23 + 0.577 e31 + 0.577 e12
```

Follow the first line by hand. Yaw turns $\mathbf{e}_1$ into $\mathbf{e}_2$, and pitch,
which turns $\mathbf{e}_3$ toward $\mathbf{e}_1$, leaves $\mathbf{e}_2$ alone. In the second
line pitch comes first and turns $\mathbf{e}_1$ into $-\mathbf{e}_3$, and yaw has no effect
on that.

The third line is Euler's theorem at work, and it is easy to verify. Both cosines and sines
of 45° are $1/\sqrt2$, so

$$
R_2 R_1 = \frac12(1 - \mathbf{e}_{31})(1 - \mathbf{e}_{12}) =
\frac12(1 - \mathbf{e}_{23} - \mathbf{e}_{31} - \mathbf{e}_{12})
$$

because $\mathbf{e} _{31}\mathbf{e} _{12} = \mathbf{e}_3\mathbf{e}_2 = -\mathbf{e} _{23}$. The
number in front is $\cos\frac{\theta}{2} = \frac12$, so the angle is 120°. The plane is the
one that treats all three axes alike, and the rotation passes them around in a circle.

> [!WARNING]
> $e^{A}e^{B} = e^{A+B}$ holds for numbers, and it holds for bivectors of the *same* plane.
> For different planes it is wrong. Otherwise the order of rotations would not matter, since
> $A + B = B + A$.

## Getting the bivector back

The opposite of the exponential is the logarithm. Given a rotor $s + C$ with a number $s$
and a bivector $C$, the angle follows from $s = \cos\frac{\theta}{2}$ and
$|C| = \sin\frac{\theta}{2}$, and the plane is that of $-C$:

```rust
impl Rotor3 {
    /// The bivector `Θ` with `R = e^(-Θ/2)`, with an angle between 0 and π.
    pub fn log(self) -> Bivector3 {
        // R and -R are the same rotation: take the one with the shorter way.
        let Even3 { scalar, bivector } =
            if self.0.scalar < 0.0 { -self.0 } else { self.0 };
        let sine = bivector.area();
        let factor = if sine > 1e-8 {
            2.0 * sine.atan2(scalar) / sine
        } else {
            2.0
        };
        bivector * -factor
    }

    /// The rotation a fraction `t` of the way from `self` to `target`.
    pub fn interpolate(self, target: Self, t: f64) -> Self {
        let step = (target * self.inverse()).log();
        Self::exp(step * t) * self
    }
}
```

As in Chapter 5, `atan2` uses both numbers. The obvious formula $\theta = 2\arccos s$ would
be a poor choice, because the cosine hardly changes near zero: for an angle of $10^{-9}$,
the number $s$ is so close to 1 that the computer stores exactly 1, and the angle is lost.
The sine still knows it.

The first lines of `log` choose between $R$ and $-R$, which describe the same rotation. With
a positive number part, the angle is at most 180°: every attitude can be reached without
turning further than that.

## At work: turning a satellite

An antenna points along $\mathbf{e}_1$ and must be directed to a ground station. Of all the
rotations that do this, we want the one with the smallest angle, in the plane of the two
directions. Chapter 6 tells us how to build it: two mirrors with half the angle between
them. Take the unit vector $\mathbf{a}$ as the first normal, and as the second the unit
vector halfway between $\mathbf{a}$ and $\mathbf{b}$, which is $(\mathbf{a} + \mathbf{b})$
divided by its length. Their product is

$$
R = \frac{(\mathbf{a} + \mathbf{b})\thinspace \mathbf{a}}{|\mathbf{a} + \mathbf{b}|} =
\frac{1 + \mathbf{b}\mathbf{a}}{|1 + \mathbf{b}\mathbf{a}|}
$$

No angle was computed, no sine and no axis:

```rust
impl Rotor3 {
    /// The shortest rotation that turns the direction of `from` into that of `to`.
    ///
    /// `None` if a vector is zero, or if they are opposite: then every plane through
    /// them gives a different shortest rotation. If they are nearly opposite, the plane
    /// is uncertain: an angle `δ` from the half turn, by about `1e-16 / δ`.
    pub fn between(from: Vector3, to: Vector3) -> Option<Self> {
        let (a, b) = (from.normalized()?, to.normalized()?);
        Self::normalize(Even3::ONE + b * a)
    }

    /// Scales an even element to length 1, to repair accumulated rounding errors.
    pub fn normalize(element: Even3) -> Option<Self> {
        let length = element.length_squared().sqrt();
        (length > 1e-12).then(|| Self(element / length))
    }
}
```

The method fails in one case, and it has to. If the directions are opposite, then
$1 + \mathbf{b}\mathbf{a} = 0$. Half a turn is needed, but there are infinitely many planes
to make it in, and a function should not pretend that one of them is the answer.

A real satellite cannot jump from one attitude to another. It is turned at a steady rate, so
we need the attitudes in between. Take the rotation that is still missing,
`target * self⁻¹`, find its bivector, do a fraction $t$ of it. That is the method
`interpolate` above, and the example uses it for a turn in four equal steps. (Engineers call
the turn of a satellite a *slew*.)

```rust
// Turn the antenna from its present direction to a ground station, in four steps.
let station = Vector3::new(-0.3, 0.8, 0.5);
let slew = Rotor3::between(antenna, station).expect("not opposite");
println!("slew by {:.2}°", slew.log().area().to_degrees());
for step in 0..=4 {
    let attitude = Rotor3::IDENTITY.interpolate(slew, f64::from(step) / 4.0);
    println!("  {:.3}", attitude.rotate(antenna));
}
```

```text
slew by 107.64°
  1.000 e1
  0.892 e1 + 0.384 e2 + 0.240 e3
  0.590 e1 + 0.684 e2 + 0.428 e3
  0.161 e1 + 0.837 e2 + 0.523 e3
  -0.303 e1 + 0.808 e2 + 0.505 e3
```

Interpolating the *components* of the antenna's direction instead, and scaling the result to
length 1, would pass through the same directions, but faster in the middle than at the ends.
For a complete attitude it would be worse: three axes treated in this way do not stay
perpendicular. Animation programs know the correct method under the name *slerp*, for
spherical linear interpolation.

### Why not three angles?

It is tempting to store an attitude as yaw, pitch and roll. People understand these angles,
and for displaying an attitude to a person they are the right choice. For calculating they
are not. When the pitch reaches 90°, yaw and roll turn in the same plane, and one direction
of motion is lost. Close to this position, a small turn of the satellite can demand a huge
change of the angles. This is **gimbal lock**, named after the nested rings that hold a
gyroscope, where it is a mechanical fact. Any description of rotations by three numbers has
such a place somewhere. Rotors have none. They pay for it with a fourth number and the
condition on the length.

## Small turns add up

We saw that rotations in different planes do not commute. For very small ones the difference
is very small too. If $\Theta$ is tiny, then $R \approx 1 - \Theta/2$, and

$$
\mathbf{x}' \approx \mathbf{x} + \frac12(\mathbf{x}\Theta - \Theta\mathbf{x}) =
\mathbf{x} + \mathbf{x} \rfloor \Theta
$$

where terms with $\Theta^2$ have been left out. The contraction of Chapter 7 is the small
displacement. In this approximation two turns $\Theta_1$ and $\Theta_2$ give the
displacement for $\Theta_1 + \Theta_2$, in either order. That is why *angular velocities*
can be added like vectors although rotations cannot. A body that turns by the bivector
$\Omega$ per second moves each of its points with the velocity

$$
\dot{\mathbf{x}} = \mathbf{x} \rfloor \Omega
$$

In vector notation this is $\mathbf{w} \times \mathbf{x}$, where the vector $\mathbf{w}$
along the axis takes the place of the plane. Volume 2 starts from here.

## A full turn is minus one

Put $\theta = 360°$ into the formula. The half angle is 180°, its cosine is $-1$ and its
sine is 0. The rotor of a full turn is not 1 but $-1$:

```rust
let full = turn(Bivector3::E12, TAU);
let twice = turn(Bivector3::E12, 2.0 * TAU);
println!("one full turn: {full:.3}, two: {twice:.3}");
```

```text
one full turn: -1.000, two: 1.000
```

Every vector is back where it was, since the two signs in the sandwich cancel. The rotor
remembers that something has happened, and only a second full turn makes it forget. This is
more than an artifact of the notation. Hold a full cup on your flat palm and turn it by
360°, always in the same direction, keeping it upright. Your arm is now twisted. Continue in
the same direction for another 360°, passing the cup over your head this time, and your arm
is straight again. An object that is *connected* to its surroundings returns to its initial
state after two turns, not after one. Chapter 9 comes back to this, with particles in place
of cups.

## Rounding errors

Every multiplication of floating-point numbers makes a tiny error. A satellite's computer
updates its attitude many times per second, so the errors get their chance. The example
composes a million small rotations:

```rust
// A million small turns: rounding errors change the length, and are repaired.
let target = Vector3::new(1000.0, 1.0, 2.0);
let small = Rotor3::between(Vector3::E1, target).expect("not opposite");
let many = (0..1_000_000).fold(Rotor3::IDENTITY, |sum, _| small * sum);
let length = Even3::from(many).length_squared().sqrt();
println!("length after a million turns: 1 {:+.0e}", length - 1.0);
let repaired = Rotor3::normalize(many.into()).expect("nearly 1");
let length = Even3::from(repaired).length_squared().sqrt();
println!(
    "after repair: within 1e-15: {}",
    (length - 1.0).abs() < 1e-15
);
```

```text
length after a million turns: 1 -1e-11
after repair: within 1e-15: true
```

After a million steps the length is wrong in the eleventh decimal place. That is harmless,
but it would continue to grow. `normalize` divides by the length and has the error under
control again. For a rotation matrix the same repair is more work: its nine numbers must
satisfy six conditions, and dividing by one length does not restore them.

Normalizing repairs the *length*. It cannot know whether the plane and the angle have also
drifted. For that a satellite looks at the stars.

> [!TIP]
> The type `Rotor3` promises length 1, and a million products break the promise by
> $10^{-11}$. This is the usual compromise with floating-point numbers. In a program that
> runs for a long time, normalize once in a while, not after each product.

## Common confusions

**"Rotation about an axis or in a plane?"** In space both descriptions work, since every
plane has one normal. `axis.plane()` translates. The plane is the more basic idea: in two
dimensions there is no axis, and in four there is no single one.

**"In which direction does it turn?"** A positive angle in the plane $\mathbf{e} _{12}$ turns
$\mathbf{e}_1$ toward $\mathbf{e}_2$. Seen from the tip of $\mathbf{e}_3$, that is
counterclockwise. Many formulas in the literature have a plus sign in the exponent and the
reverse on the left. They are the same rotation with another convention.

**"Fixed axes or the satellite's own?"** In $R_2 R_1$, both planes are given in the fixed
directions of space. If the second command is given in the satellite's own directions, it
must be rotated along: $(R_1 R_2 \widetilde{R_1})R_1 = R_1 R_2$. The order is reversed,
which confuses everybody at least once.

## Summary

- A rotation by $\theta$ in the plane of the unit bivector $B$ is
  $\mathbf{x}' = R\thinspace \mathbf{x}\thinspace \widetilde{R}$ with $R = e^{-\theta B/2}$. The part across
  the plane does not move.
- The same sandwich rotates vectors, planes, volumes and rotors.
- $R_2 R_1$ is first $R_1$, then $R_2$. The product is again a rotor, so two rotations are
  always one.
- $\frac{1 + \mathbf{b}\mathbf{a}}{|1 + \mathbf{b}\mathbf{a}|}$ is the shortest rotation
  from the unit vector $\mathbf{a}$ to $\mathbf{b}$. The logarithm gives its bivector, and a
  fraction of the bivector is a fraction of the way.
- $R$ and $-R$ are the same rotation, and the rotor of a full turn is $-1$.
- Dividing by the length repairs rounding errors.

## Exercises

1. Which rotation is first a half turn in the plane $\mathbf{e} _{12}$, then a half turn in
   the plane $\mathbf{e} _{23}$?
   *Hint:* the rotor of a half turn is $-B$. Multiply the two bivectors.

2. Two half turns in planes that meet at an angle $\alpha$ make a rotation. By which angle?
   *Hint:* write the planes as $I\mathbf{m}$ and $I\mathbf{n}$ with unit normals. What is
   the number in their product?

3. Let the satellite turn by a small angle $h$ in $\mathbf{e} _{12}$, by $h$ in
   $\mathbf{e} _{31}$, then back by $h$ in $\mathbf{e} _{12}$ and back by $h$ in
   $\mathbf{e} _{31}$. Compute the `log` of the result for $h = 0.1$ and $h = 0.01$. In which
   plane is the satellite turned, and how does the angle depend on $h$?
   *Hint:* expect an angle close to $h^2$ in the third plane. A falling cat uses a related
   effect to turn without pushing against anything.

4. Recover the rotor from the images $\mathbf{f}_1, \mathbf{f}_2, \mathbf{f}_3$ of the three
   basis vectors. Show that
   $1 + \mathbf{f}_1\mathbf{e}_1 + \mathbf{f}_2\mathbf{e}_2 + \mathbf{f}_3\mathbf{e}_3$ is a
   multiple of $R$, and write the function.
   *Hint:* $\mathbf{f}_k = R\thinspace \mathbf{e}_k\widetilde{R}$. For $\widetilde{R} = s - C$,
   calculate
   $\mathbf{e}_1\widetilde{R}\mathbf{e}_1 + \mathbf{e}_2\widetilde{R}\mathbf{e}_2 + \mathbf{e}_3\widetilde{R}\mathbf{e}_3$
   first. When does the method fail?

5. Write a property test: for random rotors $R$ and vectors $\mathbf{a}$, $\mathbf{b}$, the
   rotation keeps the dot product, and `rotate_plane` of $\mathbf{a} \wedge \mathbf{b}$ is
   the outer product of the rotated vectors.
   *Hint:* `Rotor3::exp` turns any random bivector into a rotor.
