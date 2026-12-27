# Appendix B · Integrators at a Glance

> [!NOTE]
> **Sketch.** The text of this appendix is a full draft. Missing are the fourth-order step in
> the library and a program, `appb_compare`, whose measured errors will replace the
> qualitative columns. *Library:* `mechanics`.

This appendix compares the methods that the volume uses to step an equation of motion
$\dot y = f(y)$ through time, with a step of length $h$. Chapter 3 introduces them, Chapter 17
explains why some behave better than others over long times.

## The methods

| Method | Order | Rates per step | Long runs | Needs |
|---|---|---|---|---|
| Euler | 1 | 1 | energy grows | nothing |
| midpoint | 2 | 2 | slow drift | nothing |
| Runge–Kutta 4 | 4 | 4 | very slow drift | nothing |
| kick, drift | 1 | 1 | energy bounded | $H = T(p) + V(q)$ |
| leapfrog | 2 | 1 | energy bounded | $H = T(p) + V(q)$ |
| Yoshida 4 | 4 | 3 | energy bounded | $H = T(p) + V(q)$ |
| rotor midpoint | 2 | 2 | rotor stays a rotor | $\dot R = -\frac12 R\thinspace \Omega_B$ |
| body splitting | 2 | 5 rotors | energy bounded, momentum exact | a free rigid body |

**Order** $n$ means that halving the step divides the error at a fixed time by about $2^n$.
**Rates per step** counts evaluations of $f$, or of the force; leapfrog reuses the force at the end
of one step as the force at the beginning of the next. (`leapfrog_step` evaluates it twice, for
simplicity.) "Energy bounded" holds for steps well below the stability limit, and for very long
but not infinite times.

## Methods for any equation

**Euler.** $y' = y + h\thinspace f(y)$. Useful to explain integrators and for nothing else.

**Midpoint.** $y' = y + h\thinspace f\negthinspace \left(y + \frac{h}{2}f(y)\right)$.

**Runge–Kutta 4.** Four rates, with the weights 1, 2, 2, 1. In the library it works for every state
that can be added and scaled, among them `Vector2`, `Vector3` and `Even3`:

```rust
/// One step of the classical fourth-order Runge–Kutta method for `ẏ = f(y)`.
pub fn rk4_step<S>(state: S, dt: f64, rate: impl Fn(S) -> S) -> S
where
    S: Copy + Add<Output = S> + Mul<f64, Output = S>,
{
    let k1 = rate(state);
    let k2 = rate(state + k1 * (dt / 2.0));
    let k3 = rate(state + k2 * (dt / 2.0));
    let k4 = rate(state + k3 * dt);
    state + (k1 + k2 * 2.0 + k3 * 2.0 + k4) * (dt / 6.0)
}
```

Use it when forces depend on velocities, when there is friction, or when a short and accurate run is
needed. It does not know about energy, area or the length of a rotor; watch them.

## Methods for energies in two parts

Suppose $H = T(p) + V(q)$. A **kick** changes only the momentum, $p \mapsto p - h\thinspace V'(q)$; a **drift**
changes only the position, $q \mapsto q + h\thinspace T'(p)$. Each is exact for its part of the energy, and
each is a shear, which preserves the area of phase space (Chapter 15).

**Kick, drift.** Order 1, also called the symplectic Euler method. One changed line separates it
from Euler's: the drift uses the *new* momentum.

**Leapfrog**, also known as Störmer–Verlet: half a kick, a drift, half a kick.

```rust
/// One leapfrog step for `H = T(p) + V(q)`: half a kick, a drift, half a kick.
pub fn leapfrog_step(
    state: Vector2,
    dt: f64,
    velocity: impl Fn(f64) -> f64,
    force: impl Fn(f64) -> f64,
) -> Vector2 {
    let Vector2 { x: q, y: p } = state;
    let p = p + force(q) * (dt / 2.0);
    let q = q + velocity(p) * dt;
    Vector2::new(q, p + force(q) * (dt / 2.0))
}
```

**Yoshida's fourth-order method** (planned): three leapfrog steps in a row, with the lengths
$w_1h$, $w_0h$, $w_1h$, where

$$
w_1 = \frac{1}{2 - \sqrt[3]{2}} \approx 1.351207, \qquad w_0 = 1 - 2w_1 \approx -1.702414 .
$$

All three keep $\mathbf{x}\wedge\mathbf{p}$ constant, up to rounding, if the force is central: a kick
adds a multiple of $\mathbf{x}$ to $\mathbf{p}$, a drift a multiple of $\mathbf{p}$ to $\mathbf{x}$, and
the outer product removes both.

## Methods for rotors

**Add and normalize.** Use `rk4_step` on $R$ as an `Even3` with the rate $-\frac12 R\thinspace \Omega_B$, and
`Rotor3::normalize` from time to time.

**Turn.** Multiply by a rotor, $R \mapsto R\thinspace e^{-h\thinspace \Omega_B/2}$, with $\Omega_B$ at the middle of the
step. The result is a rotor whatever $h$ is, and the method is exact for a constant $\Omega_B$.

**Splitting for a free body.** The energy is a sum of three parts, one per principal plane, and each
part alone gives a plain rotation. `RigidBody::free_step` chains five of them:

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

The angular momentum in space is conserved up to rounding, because it is only ever rotated together
with the body.

## A test case that can be solved by hand

For the oscillator $\dot q = p$, $\dot p = -q$ the exact motion is a circle in the phase plane.
Every method multiplies the state by a fixed matrix, and its fate can be read off:

| Method | What it conserves or loses per step | Stable for |
|---|---|---|
| Euler | $q^2 + p^2$ grows by the factor $1 + h^2$ | never |
| midpoint | $q^2 + p^2$ grows by the factor $1 + \frac14h^4$ | never |
| Runge–Kutta 4 | factor $1 - \frac{1}{72}h^6 + \frac{1}{576}h^8$ | $h \le 2\sqrt2$ |
| kick, drift | $q^2 + p^2 - h\thinspace q\thinspace p$ is constant | $h < 2$ |
| leapfrog | $p^2 + \left(1 - \frac14h^2\right)q^2$ is constant | $h < 2$ |

For a frequency $\omega$ read $h\omega$ in the place of $h$. A rule of thumb follows: with
Runge–Kutta or leapfrog, take at least 20 to 30 steps per period of the *fastest* oscillation in the
system, and then check by halving the step.

## Choosing

1. **Is there friction, a driving force, or a force that depends on velocity?** Runge–Kutta 4.
2. **Is the run short, a few dozen periods?** Runge–Kutta 4.
3. **Is it long, with $H = T + V$?** Leapfrog. If the energy error is too large, Yoshida's method
   before a smaller step.
4. **Does something turn?** Turn it with rotors. For a free body, `free_step`; with torque, a kick
   for the momentum before and after it.
5. **Are there close encounters?** Change the variables (Chapter 6), not only the step.

## Checks that belong in every simulation

- Halve the step and compare. The ratio of the errors must be about $2^n$ for a method of order $n$;
  if it is not, there is a mistake, usually a force evaluated at the wrong time.
- Print the relative error of the energy, and of every other conserved quantity, at regular intervals.
  Bounded and oscillating is good; growing steadily is a drift.
- Run forward, then backward with $-h$. Leapfrog, Yoshida's method and `free_step` return to the
  start up to rounding.
- For chaotic systems (Chapter 19) none of this makes the *path* correct after a long time. Compare
  averages.

## Open questions

- The rates-per-step column for the rotor midpoint depends on how $\Omega_B$ at the middle is found.
- Add an implicit midpoint method? It preserves area for every $H$, not only for sums.
