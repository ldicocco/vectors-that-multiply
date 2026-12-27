# Chapter 7 · Rigid Bodies

Throw a book into the air, spinning it about its longest or its shortest axis, and it comes
down spinning about the same axis. Spin it about the axis in between, and it does something
odd: halfway through, it flips over. A wing nut in a space station does the same, again and
again, at regular intervals, with nothing touching it.

A rigid body has only three ways to turn, no force acts on it, and still its motion is this
rich. The equation behind it is one of the shortest in mechanics. It fits in one line, and
in this chapter we derive it in two.

**In this chapter you will learn:**

- how inertia turns a rate of turning into an angular momentum, as a map from planes to
  planes;
- how to derive the equation $\dot M = \Omega \times M$;
- how to see a free motion as the intersection of a sphere and an ellipsoid;
- why the middle axis is unstable, and when the next flip will come;
- how a symmetric body moves, and what a wobbling plate has to do with quantum physics.

## Inertia

A body turns about its center of mass with the rate $\Omega$. A piece with the mass $m$ at
the place $\mathbf{x}$ has the velocity $\mathbf{x} \rfloor \Omega$ (Chapter 2), and the
angular momentum $\mathbf{x} \wedge m\thinspace (\mathbf{x} \rfloor \Omega)$ (Chapter 4). The sum
over all pieces is the spin of the body:

$$
\mathcal{I}(\Omega) = \sum_i m_i\thinspace \mathbf{x}_i \wedge (\mathbf{x}_i \rfloor \Omega)
$$

This is a linear map. It takes a plane and gives a plane. For one piece it is easy to see
what it does. If $\mathbf{x}$ lies in the plane of turning, then
$\mathbf{x} \wedge (\mathbf{x} \rfloor \Omega) = \mathbf{x}^2\thinspace \Omega$. If $\mathbf{x}$ is
perpendicular to the plane, it is on the axis, does not move, and contributes nothing.

In general, $\mathcal{I}(\Omega)$ is not parallel to $\Omega$. If a wheel is mounted at an
angle on its axle, the angular momentum points to one side, and the axle shakes. But the map
is symmetric, and Volume 1, Chapter 15 showed that a symmetric map has perpendicular axes on
which it is only a stretch. Every body, whatever its shape, has three perpendicular planes
in which

$$
\mathcal{I}(\mathbf{e}_{23}) = I_1\thinspace \mathbf{e}_{23}, \qquad \mathcal{I}(\mathbf{e}_{31}) = I_2\thinspace \mathbf{e}_{31}, \qquad \mathcal{I}(\mathbf{e}_{12}) = I_3\thinspace \mathbf{e}_{12}
$$

They are its **principal planes**, and the three numbers are the **principal moments of
inertia**. In a frame that is fixed in the body and aligned with these planes, three numbers
are all we ever need to know about the body:

```rust
/// The inertia of a rigid body, in the planes of its principal axes.
///
/// Each number is the moment of inertia for turning *in* that plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inertia {
    /// For turning in the plane `e23`.
    pub yz: f64,
    /// For turning in the plane `e31`.
    pub zx: f64,
    /// For turning in the plane `e12`.
    pub xy: f64,
}

impl Inertia {
    /// The angular momentum of the rate `Ω`: a linear map from planes to planes.
    pub fn momentum(self, rate: Bivector3) -> Bivector3 {
        Bivector3::new(self.yz * rate.yz, self.zx * rate.zx, self.xy * rate.xy)
    }

    /// The rate of turning that has this angular momentum.
    pub fn rate(self, momentum: Bivector3) -> Bivector3 {
        Bivector3::new(
            momentum.yz / self.yz,
            momentum.zx / self.zx,
            momentum.xy / self.xy,
        )
    }

    /// The kinetic energy `½ Ω · 𝓘(Ω)`.
    pub fn energy(self, rate: Bivector3) -> f64 {
        0.5 * rate.inner(self.momentum(rate))
    }
}
```

The names of the fields are planes, not axes, because a moment of inertia belongs to a plane
of turning. For a solid box, the moments are in every table of formulas. For anything else,
they can be computed from a list of mass points:

```rust
impl Inertia {
    /// A solid box with sides along the axes, such as a book.
    pub fn of_box(mass: f64, [x, y, z]: [f64; 3]) -> Self {
        let share = |a: f64, b: f64| mass * (a * a + b * b) / 12.0;
        Self {
            yz: share(y, z),
            zx: share(z, x),
            xy: share(x, y),
        }
    }

    /// The inertia of mass points around the origin, and the rotor that turns the basis
    /// vectors into its principal axes.
    ///
    /// `None` if the numbers are not finite.
    pub fn of_points(points: &[(f64, Vector3)]) -> Option<(Self, Rotor3)> {
        // The spread of the mass, `S(a) = Σ m (a · x) x`, is a symmetric map.
        let spread = LinearMap::<G3>::from_fn(|a| {
            points
                .iter()
                .map(|&(mass, x)| (mass, Multivector::from(x)))
                .fold(Multivector::zero(), |sum, (mass, x)| {
                    sum + x * (mass * a.scalar_product(x))
                })
        });
        let found = spread.principal_axes()?;
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| found.axes[i].1);
        // Turning in a plane moves the mass that is spread along its two axes.
        let inertia = Self {
            yz: y + z,
            zx: z + x,
            xy: x + y,
        };
        let part = |bits| found.rotor[Blade::from_bits(bits)];
        let rotor = Even3 {
            scalar: part(0),
            // The engine stores `e13`, and `space` stores `e31`.
            bivector: Bivector3::new(part(0b110), -part(0b101), part(0b011)),
        };
        Some((inertia, Rotor3::normalize(rotor)?))
    }
}
```

The second function takes a detour that is worth a look. The map
$S(\mathbf{a}) = \sum m\thinspace (\mathbf{a}\cdot\mathbf{x})\thinspace \mathbf{x}$ says how much mass is
spread out along a direction. It is a map from vectors to vectors, and from it follows the
inertia:

$$
\mathcal{I}(\mathbf{a} \wedge \mathbf{b}) = S(\mathbf{a}) \wedge \mathbf{b} + \mathbf{a} \wedge S(\mathbf{b})
$$

(Exercise 1.) On the principal axes, this says that the moment for a plane is the sum of the
spreads along its two axes. For a flat body in the plane $\mathbf{e} _{12}$ the spread along
$\mathbf{e}_3$ is zero, and so $I_3 = I_1 + I_2$. For no body can one of the moments be
larger than the sum of the other two. If a data sheet claims otherwise, it is wrong.

## The equation of motion

In space, the angular momentum $L$ of a free body is constant. In the frame of the body,
where the inertia is simple, the same bivector is

$$
M = \widetilde{R}\thinspace L\thinspace R
$$

and it moves, because the frame turns. The product rule with $\dot R = -\frac12 R\thinspace \Omega$
and $\dot{\widetilde{R}} = \frac12\thinspace \Omega\widetilde{R}$ gives

$$
\dot M = \tfrac12\thinspace \Omega\thinspace \widetilde{R}LR - \tfrac12\thinspace \widetilde{R}LR\thinspace \Omega = \tfrac12\thinspace (\Omega M - M\Omega)
$$

and that is it:

$$
\dot M = \Omega \times M, \qquad \Omega = \mathcal{I}^{-1}(M)
$$

> [!NOTE]
> The $\times$ between two bivectors is the commutator product,
> $A \times B = \frac12(AB - BA)$. It is *minus* the plane of the cross product of their
> axes. In a book with vectors, the same equation is
> $\dot{\vec M} = \vec M \times \vec\Omega$.

The equation does not contain the attitude $R$. The momentum in the body lives its own life.
Once we know $\Omega(t)$, the attitude follows from $\dot R = -\frac12 R\thinspace \Omega$. If a
torque acts, it is added on the right, seen from the body.

In the three principal planes, we get Euler's equations of 1758. Each contains the
difference of two moments:

$$
\dot M_1 = \Big(\frac{1}{I_3} - \frac{1}{I_2}\Big)M_2M_3, \qquad \dot M_2 = \Big(\frac{1}{I_1} - \frac{1}{I_3}\Big)M_3M_1, \qquad \dot M_3 = \Big(\frac{1}{I_2} - \frac{1}{I_1}\Big)M_1M_2
$$

You can read off two facts. If the body turns exactly in one of its principal planes, two of
the $M_i$ are zero, all right sides are zero, and the motion goes on forever. And for a cube
or a ball, all moments are equal, and $M$ is always constant. Seen as a rigid body, a cube
is a ball.

## A sphere and an ellipsoid

The motion of a free body can be understood without solving anything. Two quantities are
constant. The first is the size of the angular momentum, since turning a bivector does not
change its area:

$$
M_1^2 + M_2^2 + M_3^2 = \lVert L\rVert^2
$$

The second is the energy, $\frac12\thinspace \Omega\cdot M$:

$$
\frac{M_1^2}{2I_1} + \frac{M_2^2}{2I_2} + \frac{M_3^2}{2I_3} = E
$$

Bivectors in space have three components, so we can draw $M$ as a point in a space with
three axes, one for each principal plane. The first equation says that it lies on a sphere,
the second that it lies on an ellipsoid. So $M$ moves on the curve in which the two surfaces
intersect. Different energies belong to different ellipsoids and give different curves on
the same sphere:

![The curves of constant energy on the sphere of angular momentum: closed loops around the planes of the smallest and the largest moment, and two crossing curves through the middle one.](../images/ch07-sphere.svg)

The picture explains the flying book at a glance. Around the axis $\mathbf{e} _{12}$, the
plane of the largest moment, the curves are small loops. If the body starts near it, it
stays near it. The same is true for the smallest moment, $\mathbf{e} _{23}$. But at the
middle one the curves cross. A body that starts there *exactly* stays. A body that starts
right beside it is on a curve that leads far away, past the opposite point of the sphere,
and back.

This is the flip. The angular momentum in *space* does not move at all. Seen from the body,
it wanders from one side to the other, and that means that the body has turned over.

> [!TIP]
> The picture is a **phase portrait**, like the one of the pendulum in Chapter 15, but on a
> sphere. Chapter 18 explains why every motion of a free body is a curve on such a sphere.

The energy also says something about the long run. A real body is not perfectly rigid. It
bends a little, warms up and loses energy, while the angular momentum stays the same. On the
sphere, it slowly moves toward the curve of the lowest energy, and that is the loop around
the *largest* moment. The first American satellite, Explorer 1, was a slim rocket stage that
was meant to spin about its long axis, the one with the smallest moment. Soon after the
launch it tumbled end over end.

## At work: the next flip

When does the wing nut flip? Close to the crossing point, two of the components are small.
In the first order, their equations are linear, and small deviations grow by the factor
$e^{\lambda t}$ with

$$
\lambda = \Omega_2\thinspace \sqrt{\frac{(I_2 - I_1)(I_3 - I_2)}{I_1I_3}}
$$

The example models a wing nut as six mass points, four in the hub and two in the wings:

```rust
/// The inertia of a wing nut, modeled as a few mass points, in grams and centimeters.
fn wing_nut() -> Option<Inertia> {
    let hub = [Vector3::E1, -Vector3::E1, Vector3::E3, -Vector3::E3];
    let hub = hub.map(|x| (2.0, x * 0.4));
    // The wings lean toward the end of the screw, the axis e2.
    let wings = [1.0, -1.0].map(|side| (1.0, Vector3::new(1.5 * side, 1.2, 0.0)));
    let points = [hub.as_slice(), &wings].concat();

    let mass: f64 = points.iter().map(|(m, _)| m).sum();
    let center = points
        .iter()
        .fold(Vector3::default(), |sum, &(m, x)| sum + x * (m / mass));
    let from_center: Vec<_> = points.iter().map(|&(m, x)| (m, x - center)).collect();
    // `of_points` also finds the principal axes. Here they are e1, e2 and e3.
    Inertia::of_points(&from_center).map(|(inertia, _)| inertia)
}
```

It starts the nut with a slight tilt, follows it with the function `free_step` that Chapter
11 will explain, and notes the times at which the rate in the middle plane changes its sign:

```rust
/// The times at which the body flips, if it starts with a rate of `(1, tilt)` in its
/// middle plane and in the plane of the largest moment.
fn flips(inertia: Inertia, tilt: f64, end: f64) -> Vec<f64> {
    let dt = 0.001;
    let start = RigidBody {
        inertia,
        attitude: Rotor3::IDENTITY,
        momentum: inertia.momentum(Bivector3::new(0.0, 1.0, tilt)),
    };
    let steps = (end / dt).round() as u32;
    let (_, times) =
        (1..=steps).fold((start, Vec::new()), |(body, mut times), step| {
            let next = body.free_step(dt);
            if body.momentum.zx * next.momentum.zx < 0.0 {
                times.push(f64::from(step) * dt);
            }
            (next, times)
        });
    times
}
```

```text
moments: yz 2.94, zx 5.78, xy 7.44
tilt      first flip   from flip to flip
0.1         7.15       14.31  14.31  14.31  14.31
0.01       12.14       24.28  24.28  24.28  24.28
0.001      17.10       34.21  34.21  34.21  34.21
0.0001     22.07       44.13  44.13  44.13  44.13
```

The wing nut keeps time like a clock. A smaller tilt delays the flips, but not much. Each
time the tilt is divided by ten, the interval grows by the same amount, about 9.9. This is
typical of an exponential. To grow ten times larger, a deviation needs the time
$\ln(10)/\lambda$, no matter how small it was. Between two flips, the deviation has to grow
and to shrink again, so we expect twice this time:

```text
growth 0.4640, 2 ln(10) / growth = 9.92
```

Even if the tilt were only as large as an atom, the nut would flip after a few dozen units
of time. An unstable equilibrium is a mathematical idea. No body can be in it for long.

**For computer science:** the state is the attitude and the *momentum*, not the attitude and
the rate. The rate would work just as well in the equations. But the momentum is what is
conserved, and in the variables of this program the conservation is exact: each partial step
turns $R$ and $M$ by the same rotor, so that $RM\widetilde{R}$ cannot change. Choose the
variables of a simulation in such a way that what is constant in nature is simple in the
program.

## The symmetric top

Many bodies have an axis of symmetry: a wheel, a rocket, a plate, the Earth. Then two
moments are equal. We call them $A$, and the third one, for turning in the plane
$\mathbf{e} _{12}$ around the axis of symmetry, $C$. Now the equation can be solved
completely.

The third of Euler's equations says $\dot M_3 = 0$, so the rate $\omega_3$ in the plane
$\mathbf{e} _{12}$ is constant. We write the rate as a multiple of $M$ and a correction:

$$
\Omega = \frac{M}{A} + \omega_3\Big(1 - \frac{C}{A}\Big)\thinspace \mathbf{e}_{12}
$$

Insert this into $\dot R = -\frac12 R\thinspace \Omega$, and use $R\thinspace M = L\thinspace R$:

$$
\dot R = -\frac12\thinspace \frac{L}{A}\thinspace R - \frac12\thinspace R\enspace \omega_3\Big(1 - \frac{C}{A}\Big)\thinspace \mathbf{e}_{12}
$$

On the left of $R$ stands a constant bivector, and on the right stands another one. The
solution is a product of two exponentials, one on each side:

$$
R(t) = e^{-Lt/(2A)}\enspace R_0\enspace e^{-\omega_3\left(1 - C/A\right)\mathbf{e}_{12}\thinspace t/2}
$$

So the free motion of a symmetric body is made of two steady rotations. The factor on the
right turns the body in its own plane of symmetry. The factor on the left turns everything
in the plane of $L$. It leads the axis of the body around on a cone, and is called **precession**.
In textbooks, the same result takes three angles, three differential equations and several
pages.

```rust
/// The attitude after a time, if the moments `yz` and `zx` are equal.
fn exact(start: RigidBody, time: f64) -> Rotor3 {
    let Inertia { yz: a, xy: c, .. } = start.inertia;
    let precession = start.space_momentum() / a;
    let in_body = Bivector3::E12 * (start.rate().xy * (1.0 - c / a));
    Rotor3::exp(precession * time) * start.attitude * Rotor3::exp(in_body * time)
}
```

The comparison with `free_step` shows that both agree, and that the steps have the order 2:

```text
after 10 units of time
   100 steps: angle between both 9e-3
  1000 steps: angle between both 9e-5
 10000 steps: angle between both 9e-7
```

## At work: a wobbling plate

In the 1940s somebody in the cafeteria of Cornell University threw a plate into the air. It
wobbled, and Richard Feynman, who sat there, noticed that the wobble and the rotation of the
emblem on the rim had different speeds. He worked out why, for fun. As he told it later,
this brought him back to physics, and to the work that earned him the Nobel Prize.

A plate is flat, so $C = 2A$. If it wobbles only slightly, $L$ is almost in the plane of the
plate, with the size $C\omega_3$. The left factor of our formula turns with the rate
$C\omega_3/A = 2\omega_3$, the right one with $\omega_3(1 - 2) = -\omega_3$. The example
follows a plate that makes one turn per second. It prints where a mark on the rim is, and to
which side the plate leans:

```text
time   mark on the rim   tilt of the plate against the plane of L
0.000         0.0°           leans to 180.0°
0.125        45.0°           leans to 270.0°
0.250        90.0°           leans to   0.0°
0.375       135.0°           leans to  90.0°
0.500       180.0°           leans to 180.0°
0.625       225.0°           leans to 270.0°
0.750       270.0°           leans to   0.0°
0.875       315.0°           leans to  90.0°
1.000         0.0°           leans to 180.0°
```

The mark goes around once. The direction in which the plate leans goes around *twice*. So
the wobble is twice as fast as the spin. (In his memoirs, Feynman remembered it the other
way round. It is easy to mix up.)

For the Earth, $C$ is larger than $A$ by only one part in 305. If its axis of rotation is
not exactly its axis of symmetry, the second factor should lead the pole around in a circle
once in 305 days. Euler predicted this. The real period, discovered by Seth Chandler in
1891, is about 433 days, because the Earth is not rigid. The circle has a radius of a few
meters.

## Common confusions

**"The axis of rotation is constant, because no torque acts."** The angular momentum is
constant. The axis of rotation moves, in space and in the body, unless the body turns
exactly in a principal plane.

**"In the body's frame, the angular momentum is not conserved."** Its components change, but
only because the frame turns. Its size is constant in both.

**"The flip needs a disturbance during the flight."** A disturbance at the beginning is
enough. From then on, the motion is determined, and it is periodic.

**"The product in $\Omega \times M$ is a cross product."** It is the commutator product, and
it has the opposite sign. A program with the wrong sign is hard to recognize, because $M$
then runs along the same curves of the sphere backward. The middle axis is still unstable,
and the energy is still constant. Only the momentum in space, $RM\widetilde{R}$, gives the
mistake away: it is no longer constant.

## Summary

- Inertia is a symmetric linear map from planes to planes. It has three principal planes,
  and for each of them one number.
- In the frame of the body, $\dot M = \Omega \times M$, and $\dot R = -\frac12R\thinspace \Omega$.
- $M$ moves on the intersection of a sphere and an ellipsoid. Turning in the planes of the
  largest and of the smallest moment is stable, and in the middle one it is not.
- The time between flips grows with the logarithm of the disturbance.
- A symmetric body moves with a product of two exponentials: precession on the left, spin on
  the right.

## Exercises

1. Show that
   $\mathcal{I}(\mathbf{a} \wedge \mathbf{b}) = S(\mathbf{a}) \wedge \mathbf{b} + \mathbf{a} \wedge S(\mathbf{b})$.
   *Hint:*
   $\mathbf{x} \rfloor (\mathbf{a} \wedge \mathbf{b}) = (\mathbf{x}\cdot\mathbf{a})\thinspace \mathbf{b} - (\mathbf{x}\cdot\mathbf{b})\thinspace \mathbf{a}$.

2. A book has the sides 24 cm, 16 cm and 3 cm. Calculate the three moments per mass, and the
   rate $\lambda$ for one turn per second. How large must the tilt be so that the book flips
   during a flight of 0.8 s?
   *Hint:* `Inertia::of_box`. The deviation has to grow to the size of the rate itself.

3. Show with the product rule that $\Omega \cdot M$ is constant for a free body.
   *Hint:* $\Omega\cdot(\Omega \times M) = 0$, and the inertia is symmetric.

4. Which curves would the picture of the sphere have for a symmetric body? What becomes of
   the crossing points?
   *Hint:* the ellipsoid has an axis of symmetry.

5. Let `ch07_flip` start in the plane of the largest moment with a tilt of 0.1 toward the
   middle plane. What does the function `flips` find? What does the momentum do instead?
   *Hint:* it moves on a small loop.

6. A rocket stage is a cylinder that is ten times as long as it is wide. Compare the rate of
   precession with the rate of spin. Why does its tumbling look so different from the wobble
   of a plate?
   *Hint:* for a solid cylinder, $C = \frac12mr^2$ and $A = \frac14mr^2 + \frac1{12}ml^2$.
