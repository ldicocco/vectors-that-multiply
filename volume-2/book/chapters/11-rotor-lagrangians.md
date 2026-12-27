# Chapter 11 · Lagrangians with Rotors

A pendulum has one angle, and its Lagrangian is a function of that angle. How many angles
has a satellite? Three, says the textbook, and brings Euler angles: turn about the third
axis, then about the new first axis, then about the new third axis. The kinetic energy of a
symmetric body becomes

$$
L = \frac{A}{2}\left(\dot\theta^2 + \dot\varphi^2\sin^2\theta\right) + \frac{C}{2}\left(\dot\psi + \dot\varphi\cos\theta\right)^2
$$

For a body without symmetry it fills two lines. The three equations that follow are correct,
and nobody can read the motion from them. When $\theta = 0$, two of the angles mean the same
thing and the equations break down, although nothing special happens to the satellite.

The method of Lagrange does not demand angles. It demands a description of the configuration
and a way to vary it. The configuration of a rigid body is a rotation, and we have a good
description of rotations. This chapter puts the rotor itself into the Lagrangian. It is the
first of two tests that this volume was planned around. If the algebra did not work here,
there would be little reason to use it for analytical mechanics at all.

**In this chapter you will learn:**

- how to write the Lagrangian of a rigid body without coordinates;
- how to vary a rotor so that it stays a rotor;
- how Euler's equation of motion follows in three lines;
- how gravity enters, and why a torque is the change of an energy with the attitude;
- how to test the principle of stationary action with a program, and why "least" is the
  wrong word;
- why a spinning tennis racket flips over.

## The Lagrangian

A body turns about a fixed point or about its center of mass. Its attitude at the time $t$
is the rotor $R(t)$: a point that has the fixed position $\mathbf{r}$ in the body is at
$R\thinspace \mathbf{r}\thinspace \widetilde{R}$ in space.

The body's rate of turning, as seen in the body, is a bivector $\Omega$ with

$$
\dot R = -\frac12 R\thinspace \Omega, \qquad \Omega = -2\thinspace \widetilde{R}\thinspace \dot R
$$

The second form is the first one, solved for $\Omega$ by multiplying with $\widetilde{R}$
from the left. It says that $\Omega$ is not a new variable. It is computed from the path
$R(t)$, like a velocity from a position.

The kinetic energy is quadratic in the rate. The inertia $\mathcal{I}$ is a linear map that
turns the rate into the angular momentum $M = \mathcal{I}(\Omega)$ (Chapter 7), and

$$
T = \frac12\thinspace \Omega \cdot \mathcal{I}(\Omega) = \frac12\thinspace \Omega \cdot M
$$

Here the dot between two bivectors is the sum of the products of their components,
$A \cdot B = -\langle AB \rangle$. The minus sign makes the square of a bivector positive.
In the library it is `inner`:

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

Without outside forces the Lagrangian is the kinetic energy alone:

$$
L = \frac12\thinspace \Omega \cdot \mathcal{I}(\Omega), \qquad \Omega = -2\thinspace \widetilde{R}\thinspace \dot R
$$

It holds for every body, symmetric or not, and in every attitude. There is no sine in it.

## Varying a rotor

The principle of stationary action compares the true path with neighboring paths that have
the same ends. For a position one adds a small vector,
$\mathbf{x} + \varepsilon\thinspace \mathbf{h}(t)$. For a rotor, adding does not work:
$R + \varepsilon S$ has in general not the length 1, so it is no rotation.

The remedy is to do what rotors do. Follow the attitude $R$ by a small extra turn:

$$
R_\varepsilon(t) = R(t)\thinspace e^{-\varepsilon\thinspace \eta(t)/2}
$$

The bivector $\eta(t)$ is arbitrary, apart from being zero at both ends. Every neighbor of
the path can be reached in this way, and every one is a path of rotors. The three components
of $\eta$ are the three directions in which a body can be turned. No constraint is left
over.

> [!NOTE]
> The other way is to add anything to $R$ and to enforce $R\widetilde{R} = 1$ with a
> Lagrange multiplier. Chapter 13 does it. It gives the same equation after more work, and
> the comparison is instructive.

What happens to the rate $\Omega$? To first order in $\varepsilon$, the change of $R$ is
$\delta R = -\frac12 R\eta$, and that of $\widetilde{R}$ is
$\delta\widetilde{R} = \frac12\eta\widetilde{R}$. Insert both into
$\Omega = -2\widetilde{R}\dot R$ and use the product rule, keeping the order of the factors:

$$
\delta\Omega = -2\left(\delta\widetilde{R}\thinspace \dot R + \widetilde{R}\thinspace \delta\dot R\right) = -\eta\thinspace \widetilde{R}\dot R + \widetilde{R}\dot R\thinspace \eta + \dot\eta
$$

Now $\widetilde{R}\dot R$ is $-\frac12\Omega$, and so

$$
\delta\Omega = \dot\eta + \frac12\left(\eta\thinspace \Omega - \Omega\thinspace \eta\right) = \dot\eta + \eta \times \Omega
$$

> [!IMPORTANT]
> This is the one formula of the chapter to remember. For a position, the change of the
> velocity is just $\dot{\mathbf{h}}$. For a rotation there is a second term, the commutator
> product, because rotations do not commute. Everything that makes the motion of rigid
> bodies strange comes from this term.

## Euler's equation

The rest is short. Since $\mathcal{I}$ is symmetric, the change of the energy is
$\delta T = \delta\Omega \cdot M$. The action changes by

$$
\delta S = \int \left(\dot\eta + \eta \times \Omega\right) \cdot M\thinspace dt
$$

Two steps free $\eta$ from its companions. Integrating the first term by parts moves the dot
over to $M$, with a minus sign, and the boundary terms vanish because $\eta$ is zero at the
ends. In the second term, factors can be moved around in a circle inside a scalar part, and

$$
(\eta \times \Omega) \cdot M = -\frac12\langle \eta\thinspace \Omega M - \Omega\thinspace \eta M \rangle = -\frac12\langle \eta\thinspace (\Omega M - M\Omega) \rangle = \eta \cdot (\Omega \times M)
$$

Together:

$$
\delta S = \int \eta \cdot \left(-\dot M + \Omega \times M\right) dt
$$

This must be zero for *every* $\eta(t)$. If the bracket were different from zero at some
moment, we could choose an $\eta$ that has the same direction there and is zero elsewhere,
and the integral would not vanish. So

$$
\dot M = \Omega \times M
$$

This is Euler's equation for the free rigid body, and Chapter 7 found the same one from
Newton's laws. In components, with the principal moments $I_1$, $I_2$, $I_3$ for turning in
the planes $\mathbf{e} _{23}$, $\mathbf{e} _{31}$ and $\mathbf{e} _{12}$:

$$
I_1\dot\Omega_1 = (I_2 - I_3)\thinspace \Omega_2\Omega_3, \qquad I_2\dot\Omega_2 = (I_3 - I_1)\thinspace \Omega_3\Omega_1, \qquad I_3\dot\Omega_3 = (I_1 - I_2)\thinspace \Omega_1\Omega_2
$$

What about angular momentum in space? The body's $M$ corresponds to $R\thinspace M\thinspace \widetilde{R}$
there. Differentiate it, and the terms from $\dot R$ cancel $\Omega \times M$ exactly. The
angular momentum in space is constant, as it must be. Seen from the body it moves because
the body turns under it.

### Is that new?

No. Euler found the equation in the 18th century, and in 1901 Henri Poincaré derived
equations of motion with exactly this kind of variation, for any group of transformations.
They are called Euler–Poincaré equations. Books that use rotation matrices or the language
of Lie groups have the same formula $\dot\eta + [\Omega, \eta]$, up to signs that depend on
conventions.

What the algebra adds is that no new theory is needed. The rotor, the rate, the variation,
the commutator and the energy live in the same eight-dimensional algebra that also contains
the vectors to be rotated. The derivation used the product rule and
$\langle AB \rangle = \langle BA \rangle$, and nothing else.

## Gravity: the heavy top

Now let the body be held at one point, like a child's top on the floor. Its center of mass
is at $\mathbf{r}$ in the body, and at the height
$\mathbf{e}_3 \cdot (R\thinspace \mathbf{r}\thinspace \widetilde{R})$ in space. The potential energy is

$$
V(R) = m g\enspace \mathbf{e}_3 \cdot (R\thinspace \mathbf{r}\thinspace \widetilde{R})
$$

How does it change when the attitude varies? The small extra turn acts first on
$\mathbf{r}$, and moves it by $\mathbf{r} \rfloor \eta$ (Volume 1, Chapter 8). It is easier
to calculate in the body, where "up" is the vector
$\mathbf{u} = \widetilde{R}\thinspace \mathbf{e}_3 R$:

$$
\delta V = m g\enspace \mathbf{u} \cdot (\mathbf{r} \rfloor \eta) = \eta \cdot (\mathbf{r} \wedge m g\thinspace \mathbf{u})
$$

With $L = T - V$ there is one more term beside $\eta$, and the equation of motion becomes

$$
\dot M = \Omega \times M + \mathbf{r} \wedge \mathbf{F}, \qquad \mathbf{F} = -m g\thinspace \mathbf{u}
$$

$\mathbf{F}$ is the weight, seen from the body, and $\mathbf{r} \wedge \mathbf{F}$ is its
torque. We did not put a torque in. It is what the variation of the potential energy with
the attitude turns out to be. The same calculation covers every potential that depends on
the attitude: a compass needle in a magnetic field, a satellite in a gravitational field
that is weaker at its far end.

Compare this with the Euler angles. The equation holds for the upright top as well, where
$\theta = 0$. The state of the simulation is $R$ and $M$, and neither has a forbidden value.

## Testing the principle

We have derived Euler's equation from the action. Is the action of the true motion really
stationary? A program can check it without any variation on paper: compute the action of a
path, disturb the path a little, and compute it again.

The program `code/examples/ch11_stationary_action.rs` represents a path as a list of
attitudes at equal intervals of time. The action is a sum over the intervals:

```rust
/// The action of a path of attitudes: the kinetic energy, summed over time.
fn action(path: &[Rotor3], dt: f64) -> f64 {
    path.windows(2)
        .map(|pair| {
            // The turn from one attitude to the next, seen from the body.
            let rate = (pair[0].inverse() * pair[1]).log() / dt;
            INERTIA.energy(rate) * dt
        })
        .sum()
}
```

`windows(2)` gives each pair of neighbors. The rotor `pair[0].inverse() * pair[1]` is the
turn from one attitude to the next, in the body's directions, and its logarithm divided by
the time is the rate. The function knows nothing of Euler's equation.

A disturbance is a small extra turn, as in the derivation:

```rust
/// Shifts a path by a small extra turn that vanishes at both ends.
fn vary(path: &[Rotor3], size: f64) -> Vec<Rotor3> {
    let last = (path.len() - 1) as f64;
    path.iter()
        .enumerate()
        .map(|(i, &attitude)| {
            let t = i as f64 / last;
            let eta =
                Bivector3::new((PI * t).sin(), (2.0 * PI * t).sin(), t * (1.0 - t));
            attitude * Rotor3::exp(eta * size)
        })
        .collect()
}
```

The three components of $\eta$ are different functions of time. All are zero at the
beginning and at the end. Then we estimate the slope of the action with respect to the size
of the disturbance:

```rust
fn report(name: &str, path: &[Rotor3], dt: f64) {
    let at = |size: f64| action(&vary(path, size), dt);
    let size = 1e-3;
    let slope = (at(size) - at(-size)) / (2.0 * size);
    // Three decimals, and no minus sign in front of a zero.
    let slope = (slope * 1000.0).round() / 1000.0 + 0.0;
    println!("{name}: S = {:.4}, dS = {slope:.3}", action(path, dt));
}
```

And we compare two paths. One is the true motion, computed with Euler's equation. The other
has the same first and last attitude, but turns from one to the other at a constant rate in
a single plane:

```rust
let dt = DURATION / f64::from(STEPS);
let start = RigidBody {
    inertia: INERTIA,
    attitude: Rotor3::IDENTITY,
    momentum: INERTIA.momentum(Bivector3::new(0.3, 1.0, 0.2)),
};

// The motion that follows Ṁ = Ω × M.
let true_motion: Vec<Rotor3> =
    std::iter::successors(Some(start), |b| Some(b.free_step(dt)))
        .take(STEPS as usize + 1)
        .map(|body| body.attitude)
        .collect();

// A rival with the same ends: one steady turn from the first to the last attitude.
let (first, last) = (true_motion[0], true_motion[STEPS as usize]);
let steady: Vec<Rotor3> = (0..=STEPS)
    .map(|i| first.interpolate(last, f64::from(i) / f64::from(STEPS)))
    .collect();

report("true motion", &true_motion, dt);
report("steady turn", &steady, dt);
```

```text
true motion: S = 4.4200, dS = 0.000
steady turn: S = 1.1840, dS = -0.222
```

The slope at the true motion is zero to three decimal places, and at its rival it is not.
That is the principle.

Now look at the actions themselves. The steady turn has the *smaller* one, by far.
"Principle of least action" is a famous name and a wrong one. Nature does not look for the
cheapest path. The true motion is one at which the action is *stationary*, and over a long
time it is often a saddle: some disturbances raise the action, others lower it. Only over
short times is it a minimum.

> [!TIP]
> This kind of test finds mistakes in signs. When this chapter was prepared, the equation
> $\dot M = -\Omega \times M$ was tried as well. It looks just as plausible, and it
> conserves the energy and the size of $M$. The slope of its action was far from zero.

## A method that respects rotations

The program needs a computed motion. A general method such as Runge–Kutta from Chapter 3
would treat the four components of $R$ as independent numbers. It would leave the rotors
after one step, by a little, and it would have to be brought back.

The library uses a method made for the purpose. The energy is a sum of three parts, one for
each principal plane, and the motion under *one* part alone is a plain rotation in that
plane, with a rate that does not change. So each part can be solved exactly. A step chains
them in a symmetric order:

```rust
impl RigidBody {
    /// One step of free rotation that conserves the angular momentum exactly.
    ///
    /// The energy is a sum of three parts, one per principal plane, and the motion
    /// under one part alone is a plain rotation. The step chains five of them.
    pub fn free_step(self, dt: f64) -> Self {
        let Inertia { yz, zx, xy } = self.inertia;
        let half = dt / 2.0;
        self.turn(|m| Bivector3::new(m.yz / yz, 0.0, 0.0), half)
            .turn(|m| Bivector3::new(0.0, m.zx / zx, 0.0), half)
            .turn(|m| Bivector3::new(0.0, 0.0, m.xy / xy), dt)
            .turn(|m| Bivector3::new(0.0, m.zx / zx, 0.0), half)
            .turn(|m| Bivector3::new(m.yz / yz, 0.0, 0.0), half)
    }

    /// Turns the body for a time `dt` at the rate that `rate` finds in its momentum.
    fn turn(self, rate: impl Fn(Bivector3) -> Bivector3, dt: f64) -> Self {
        let step = Rotor3::exp(rate(self.momentum) * dt);
        Self {
            attitude: self.attitude * step,
            // Space sees the same momentum: the body's frame turned under it.
            momentum: step.inverse().rotate_plane(self.momentum),
            ..self
        }
    }
}
```

Each partial motion is a rotor, so the attitude stays a rotation. Each one turns the body's
frame under the angular momentum, which therefore stays constant in space, up to rounding.
The energy is not conserved exactly, but its error stays small instead of growing. Chapters
17 and 18 explain why, and this property is related to the subject of Chapter 15.

There is another way, and it is worth knowing that it exists. The action in our program is a
sum. One can demand that this *sum* be stationary, and not the integral. The result is an
equation between three neighboring attitudes, and solving it for the third gives a step of a
simulation. Such methods are called variational integrators. They inherit the conservation
laws from the symmetries of the sum.

## At work: the racket that flips

Hold a tennis racket with its face up, and toss it so that it turns about the axis that lies
in the face, across the handle. When you catch it, the other face is up. It has made half a
turn that you did not ask for. In 1985 the cosmonaut Vladimir Dzhanibekov saw the same with
a wing nut that had come off its bolt in a space station: it flew along spinning, flipped
over, flew on, and flipped back.

The equations in components explain the beginning. Let the body turn mainly in the *middle*
plane, $\Omega_2 = 1$, with the moments 1, 2 and 3 and small values of $\Omega_1$ and
$\Omega_3$. The first and the third equation become

$$
\dot\Omega_1 = -\Omega_3, \qquad \dot\Omega_3 = -\frac13\thinspace \Omega_1, \qquad \text{so} \qquad \ddot\Omega_1 = +\frac13\thinspace \Omega_1
$$

The solutions are exponentials, and one of them grows, by the factor $e$ every $\sqrt3$
units of time. The smallest disturbance is enough. If you do the same with the largest or
the smallest moment, the sign is negative, and the disturbance only oscillates.

The exponential growth describes only the start. The program
`code/examples/ch11_tennis_racket.rs` follows the whole motion, beginning with a disturbance
of a thousandth:

```rust
let inertia = Inertia {
    yz: 1.0,
    zx: 2.0,
    xy: 3.0,
};
// Turning in the plane e31, the middle one, with a slight wobble.
let mut body = RigidBody {
    inertia,
    attitude: Rotor3::IDENTITY,
    momentum: inertia.momentum(Bivector3::new(0.001, 1.0, 0.0)),
};
let (energy, momentum) = (body.energy(), body.space_momentum());

println!("time   rate in the body              axis seen from space");
let steps_per_row = 400;
for row in 0..=9 {
    // Two decimals, and no minus sign in front of a zero.
    let Bivector3 { yz, zx, xy } = body.rate();
    let [yz, zx, xy] = [yz, zx, xy].map(|x| (x * 100.0).round() / 100.0 + 0.0);
    let axis = body.attitude.rotate(Vector3::E2);
    println!("{:3}    {yz:5.2} {zx:5.2} {xy:5.2}    {axis:.2}", 4 * row);
    body = (0..steps_per_row).fold(body, |body, _| body.free_step(0.01));
}
```

```text
time   rate in the body              axis seen from space
  0     0.00  1.00  0.00    1.00 e2
  4     0.01  1.00  0.00    1.00 e2
  8     0.05  1.00 -0.03    0.05 e1 + 1.00 e2 + 0.02 e3
 12     0.48  0.88 -0.28    -0.42 e1 + 0.88 e2 + 0.22 e3
 16     0.68 -0.74 -0.39    0.15 e1 - 0.74 e2 - 0.66 e3
 20     0.08 -1.00 -0.04    0.04 e1 - 1.00 e2 + 0.06 e3
 24     0.01 -1.00  0.00    -0.01 e1 - 1.00 e2
 28     0.00 -1.00  0.00    -1.00 e2
 32     0.00 -1.00  0.00    -1.00 e2
 36     0.03 -1.00  0.02    -1.00 e2 + 0.03 e3
```

For eight units of time nothing seems to happen. Then the body flips within a few units, and
its axis points the other way. It stays like that for a while, and at the end of the table
the small components begin to grow again.

![A body that turns in its middle plane keeps its rate for a long time, flips over quickly, and later flips back.](../images/ch11-tennis-racket.svg)

The view `racket` in the directory `viewer/` shows the same motion in three dimensions, and
lets you start it in the other two planes.

Does the flip violate the conservation of angular momentum? The program checks it:

```rust
let drift = (body.space_momentum() - momentum).area();
println!("momentum changed by less than 1e-10: {}", drift < 1e-10);
println!("energy changed by less than 1e-4:    {}", {
    (body.energy() - energy).abs() < 1e-4
});
```

```text
momentum changed by less than 1e-10: true
energy changed by less than 1e-4:    true
```

It does not. The angular momentum in space stays where it was. It is the *body* that turns
over under it, so that the same momentum now belongs to the opposite rate in the body's
frame.

## What the test has shown

This volume keeps a list of evidence, and Chapter 21 will weigh it. For this chapter:

- **In favor.** One Lagrangian for all bodies and all attitudes, without coordinates that
  fail somewhere. A derivation of three lines. The formulas go into the program almost
  unchanged, and torque comes out as a bivector by itself.
- **Neutral.** The physics is the same, and so is the structure of the derivation in modern
  books with matrices or Lie groups.
- **Against.** Where a single angle describes the system, such as a wheel or a hinge, the
  rotor is too much. One should then write the Lagrangian with the angle, as in Chapter 9.
  And for a body with symmetries, the Euler angles lead directly to the conserved
  quantities.

## Common confusions

**"Why is the extra turn on the right?"** On the right it is given in the body's directions,
where $\mathcal{I}$ is constant. An extra turn on the left, given in space, is also
possible. It leads to the statement that the angular momentum in space is constant.

**"Is $\eta \times \Omega$ a cross product?"** It is the commutator product of two
bivectors, again a bivector. If you replace the planes by their normals, it becomes the
cross product with a minus sign. So Euler's equation in vectors reads
$\dot{\mathbf{m}} = \mathbf{m} \times \mathbf{w}$.

**"Which momentum belongs to $R$?"** In coordinates, it would be the derivative of $L$ with
respect to $\dot R$. Chapter 10 calculates it as $2M\widetilde{R}$, the angular momentum in
a wrapping. We did not need it, because we varied in the direction of $\eta$ from the start.

## Summary

- The Lagrangian of a free rigid body is $L = \frac12\Omega \cdot \mathcal{I}(\Omega)$ with
  $\Omega = -2\widetilde{R}\dot R$.
- A rotor is varied by a small extra turn, $R\thinspace e^{-\varepsilon\eta/2}$. The rate then
  changes by $\delta\Omega = \dot\eta + \eta \times \Omega$.
- Stationary action gives $\dot M = \Omega \times M$. A potential adds the torque.
- The action of the true motion is stationary, and usually not the least.
- Turning in the plane of the middle moment of inertia is unstable: small disturbances grow
  exponentially, and the body flips.

## Exercises

1. Vary with an extra turn on the left, $e^{-\varepsilon\zeta/2}R$, and show that $\Omega$
   changes by $\widetilde{R}\thinspace \dot\zeta R$. Which conservation law follows for the free
   body?
   *Hint:* there is no commutator term this time.
   $\delta S = \int \dot\zeta \cdot (R M\widetilde{R})\thinspace dt$.

2. Show directly that $R\thinspace M\thinspace \widetilde{R}$ is constant if $\dot M = \Omega \times M$.
   *Hint:* $\dot R = -\frac12 R\Omega$ and
   $\dot{\widetilde{R}} = \frac12\Omega\widetilde{R}$.

3. Change `ch11_stationary_action.rs` so that the duration is 0.5 instead of 4. Compare the
   actions of the two paths again.
   *Hint:* for short times the true motion has the smaller one.

4. A compass needle has the magnetic moment $\mathbf{k}$, a vector fixed in the body, and
   the energy $-\mathbf{k} \cdot \mathbf{b}$ in a field along the vector $\mathbf{b}$.
   Derive its torque.
   *Hint:* repeat the calculation for the heavy top with other letters.

5. Start the racket in the plane of the largest moment, with the same disturbance, and then
   in that of the smallest. How large do the other components become?
   *Hint:* look at the sign of the product $(I_2 - I_3)(I_1 - I_2)$ and at what replaces it
   when another plane is the main one.
