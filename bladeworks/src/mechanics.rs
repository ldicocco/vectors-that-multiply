//! Tools for Volume 2: integrators, rigid bodies and phase space.

use std::ops::{Add, Mul};

use crate::algebra::G3;
use crate::blade::Blade;
use crate::dual::{Dual, gradient};
use crate::linear::LinearMap;
use crate::multivector::Multivector;
use crate::plane::{Bivector2, Vector2};
use crate::space::{Bivector3, Even3, Rotor3, Vector3};

// ANCHOR: euler
/// One step of Euler's method for `ẏ = f(y)`: straight on at the present rate.
pub fn euler_step<S>(state: S, dt: f64, rate: impl Fn(S) -> S) -> S
where
    S: Copy + Add<Output = S> + Mul<f64, Output = S>,
{
    state + rate(state) * dt
}
// ANCHOR_END: euler

// ANCHOR: midpoint
/// One step of the midpoint method: the rate is taken half a step ahead.
pub fn midpoint_step<S>(state: S, dt: f64, rate: impl Fn(S) -> S) -> S
where
    S: Copy + Add<Output = S> + Mul<f64, Output = S>,
{
    let middle = euler_step(state, dt / 2.0, &rate);
    state + rate(middle) * dt
}
// ANCHOR_END: midpoint

// ANCHOR: rk4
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
// ANCHOR_END: rk4

// ANCHOR: hamilton
/// Hamilton's equations in the phase plane: `ẋ = I ∇H`, with `x = q e1 + p e2`.
pub fn hamilton_flow(hamiltonian: impl Fn(Dual, Dual) -> Dual, at: Vector2) -> Vector2 {
    Bivector2::I * gradient(hamiltonian, at)
}
// ANCHOR_END: hamilton

// ANCHOR: leapfrog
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
// ANCHOR_END: leapfrog

// ANCHOR: motion
/// Position and velocity, or their rates: the state of whatever `X` describes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion<X> {
    /// Where it is.
    pub position: X,
    /// How fast that changes.
    pub velocity: X,
}

impl<X: Add<Output = X>> Add for Motion<X> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            position: self.position + rhs.position,
            velocity: self.velocity + rhs.velocity,
        }
    }
}

impl<X: Mul<f64, Output = X>> Mul<f64> for Motion<X> {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self {
        Self {
            position: self.position * rhs,
            velocity: self.velocity * rhs,
        }
    }
}
// ANCHOR_END: motion

// ANCHOR: kick
impl<X: Copy + Add<Output = X> + Mul<f64, Output = X>> Motion<X> {
    /// Changes the velocity and leaves the position alone.
    pub fn kick(self, acceleration: X, dt: f64) -> Self {
        Self {
            velocity: self.velocity + acceleration * dt,
            ..self
        }
    }

    /// Changes the position and leaves the velocity alone.
    pub fn drift(self, dt: f64) -> Self {
        Self {
            position: self.position + self.velocity * dt,
            ..self
        }
    }

    /// One leapfrog step: half a kick, a drift, half a kick.
    pub fn leapfrog(self, dt: f64, acceleration: impl Fn(X) -> X) -> Self {
        let half = dt / 2.0;
        let moved = self.kick(acceleration(self.position), half).drift(dt);
        moved.kick(acceleration(moved.position), half)
    }
}
// ANCHOR_END: kick

// ANCHOR: many
/// Several things of the same kind, added and scaled one by one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Many<T, const N: usize>(pub [T; N]);

impl<T: Copy + Add<Output = T>, const N: usize> Add for Many<T, N> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + rhs.0[i]))
    }
}

impl<T: Mul<f64, Output = T>, const N: usize> Mul<f64> for Many<T, N> {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self {
        Self(self.0.map(|x| x * rhs))
    }
}
// ANCHOR_END: many

// ANCHOR: fourth
/// Three steps of a symmetric second-order method that make one of fourth order
/// (Yoshida 1990). The middle step goes backward in time.
pub fn fourth_order_step<S>(state: S, dt: f64, step: impl Fn(S, f64) -> S) -> S {
    let outer = 1.0 / (2.0 - 2.0_f64.cbrt());
    let inner = 1.0 - 2.0 * outer;
    [outer, inner, outer]
        .into_iter()
        .fold(state, |state, part| step(state, part * dt))
}
// ANCHOR_END: fourth

// ANCHOR: inertia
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
// ANCHOR_END: inertia

// ANCHOR: shapes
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
// ANCHOR_END: shapes

// ANCHOR: body
/// A rigid body that turns about its center of mass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidBody {
    /// The inertia, in the body's own frame.
    pub inertia: Inertia,
    /// The rotation from the body's frame to the frame of space.
    pub attitude: Rotor3,
    /// The angular momentum, in the body's own frame.
    pub momentum: Bivector3,
}

impl RigidBody {
    /// The rate of turning in the body's own frame.
    pub fn rate(self) -> Bivector3 {
        self.inertia.rate(self.momentum)
    }

    /// The kinetic energy.
    pub fn energy(self) -> f64 {
        self.inertia.energy(self.rate())
    }

    /// The angular momentum as seen from space, which a free body conserves.
    pub fn space_momentum(self) -> Bivector3 {
        self.attitude.rotate_plane(self.momentum)
    }
}
// ANCHOR_END: body

// ANCHOR: splitting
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
// ANCHOR_END: splitting

// ANCHOR: torque
impl RigidBody {
    /// A torque, given in the body's frame, acts for a time `dt`.
    pub fn kick(self, torque: Bivector3, dt: f64) -> Self {
        Self {
            momentum: self.momentum + torque * dt,
            ..self
        }
    }

    /// One step under a torque that depends on the attitude: half a kick, free rotation,
    /// half a kick.
    pub fn step(self, dt: f64, torque: impl Fn(Rotor3) -> Bivector3) -> Self {
        let half = dt / 2.0;
        let turned = self.kick(torque(self.attitude), half).free_step(dt);
        turned.kick(torque(turned.attitude), half)
    }
}
// ANCHOR_END: torque

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::random::Random;
    use crate::scalar::{Real, Scalar};

    #[test]
    fn hamilton_flow_keeps_the_energy_constant() {
        let pendulum = |q: Dual, p: Dual| p * p * Dual::from(0.5) + Dual::ONE - q.cos();
        let at = Vector2::new(0.7, -1.2);
        let flow = hamilton_flow(pendulum, at);
        assert_close!(flow, Vector2::new(at.y, -at.x.sin()));
        assert_close!(flow.dot(gradient(pendulum, at)), 0.0);
    }

    fn body() -> RigidBody {
        let inertia = Inertia {
            yz: 1.0,
            zx: 2.0,
            xy: 3.0,
        };
        RigidBody {
            inertia,
            attitude: Rotor3::IDENTITY,
            momentum: inertia.momentum(Bivector3::new(0.3, 1.0, 0.2)),
        }
    }

    /// The error of an oscillator after one period, in `steps` steps.
    fn error(steps: u32, step: impl Fn(Vector2, f64) -> Vector2) -> f64 {
        let dt = std::f64::consts::TAU / f64::from(steps);
        let end = (0..steps).fold(Vector2::E1, |state, _| step(state, dt));
        (end - Vector2::E1).length()
    }

    #[test]
    fn methods_have_the_order_that_the_book_claims() {
        let rate = |x: Vector2| Vector2::new(x.y, -x.x);
        let leapfrog = |x, dt| leapfrog_step(x, dt, |p| p, |q| -q);
        let ratio = |step: &dyn Fn(Vector2, f64) -> Vector2, power: i32| {
            let ratio = error(400, step) / error(800, step);
            assert!((ratio / 2f64.powi(power) - 1.0).abs() < 0.05, "{ratio}");
        };
        ratio(&|x, dt| euler_step(x, dt, rate), 1);
        ratio(&|x, dt| midpoint_step(x, dt, rate), 2);
        ratio(&|x, dt| rk4_step(x, dt, rate), 4);
        ratio(&leapfrog, 2);
        ratio(&|x, dt| fourth_order_step(x, dt, leapfrog), 4);
    }

    #[test]
    fn leapfrog_for_vectors_agrees_with_leapfrog_in_the_phase_plane() {
        let start = Motion {
            position: Many([1.0, -0.4]),
            velocity: Many([0.0, 0.7]),
        };
        let force = |q: f64| -q.sin();
        let end = start.leapfrog(0.1, |Many(q)| Many(q.map(force)));
        for i in 0..2 {
            let state = Vector2::new(start.position.0[i], start.velocity.0[i]);
            let state = leapfrog_step(state, 0.1, |p| p, force);
            assert_close!(end.position.0[i], state.x);
            assert_close!(end.velocity.0[i], state.y);
        }
    }

    #[test]
    fn principal_axes_give_the_angular_momentum_of_the_points() {
        let mut random = Random::new(120);
        for _ in 0..20 {
            let points: [(f64, Vector3); 5] =
                std::array::from_fn(|_| (random.between(0.1, 2.0), random.vector3()));
            let (inertia, axes) = Inertia::of_points(&points).expect("finite");
            let rate = random.vector3().plane();
            // L = Σ x ∧ m v, with v = x ⌋ Ω.
            let sum = points.iter().fold(Bivector3::default(), |sum, &(mass, x)| {
                sum + x.wedge(x.contract(rate)) * mass
            });
            let in_body = axes.inverse().rotate_plane(rate);
            let momentum = axes.rotate_plane(inertia.momentum(in_body));
            assert!(momentum.deviation(&sum) < 1e-8 * sum.area());
        }
    }

    #[test]
    fn a_box_is_made_of_many_points() {
        // Eight corners of a box with sides 1/√3 have the inertia of the full unit box.
        let side = |i: u32, bit: u32| if i & bit == 0 { -0.5 } else { 0.5 };
        let shrink = 1.0 / 3f64.sqrt();
        let corners: [_; 8] = std::array::from_fn(|i| {
            let i = u32::try_from(i).expect("small");
            let corner = Vector3::new(3.0 * side(i, 1), 2.0 * side(i, 2), side(i, 4));
            (0.125, corner * shrink)
        });
        let (found, _) = Inertia::of_points(&corners).expect("finite");
        let expected = Inertia::of_box(1.0, [3.0, 2.0, 1.0]);
        assert_close!(found.yz, expected.yz);
        assert_close!(found.zx, expected.zx);
        assert_close!(found.xy, expected.xy);
    }

    #[test]
    fn a_heavy_top_keeps_energy_and_vertical_momentum() {
        // Weight times distance to the center of mass, which lies along e3.
        let weight = 2.0;
        let up = |attitude: Rotor3| attitude.inverse().rotate(Vector3::E3);
        let torque = |attitude| Vector3::E3.wedge(up(attitude) * -weight);
        let energy =
            |top: RigidBody| top.energy() + weight * top.attitude.rotate(Vector3::E3).z;
        let start = RigidBody {
            attitude: Rotor3::exp(Bivector3::E31 * 0.5),
            momentum: Bivector3::new(0.1, 0.0, 9.0),
            ..body()
        };
        let end = (0..5_000).fold(start, |top, _| top.step(0.002, torque));
        assert!((energy(end) - energy(start)).abs() < 1e-3);
        assert!((end.space_momentum().xy - start.space_momentum().xy).abs() < 1e-10);
        // Something has happened.
        assert!((end.space_momentum() - start.space_momentum()).area() > 1.0);
    }

    #[test]
    fn free_rotation_conserves_momentum_and_nearly_energy() {
        let start = body();
        let end = (0..10_000).fold(start, |body, _| body.free_step(0.01));
        assert_close!(end.space_momentum(), start.space_momentum());
        assert!((end.energy() - start.energy()).abs() < 1e-4);
    }

    #[test]
    fn free_rotation_follows_eulers_equation() {
        // Ṁ = Ω × M, with the commutator product.
        let start = body();
        let dt = 1e-5;
        let change =
            (start.free_step(dt).momentum - start.free_step(-dt).momentum) / (2.0 * dt);
        assert!(change.deviation(&start.rate().commutator(start.momentum)) < 1e-8);
    }

    use crate::Approx;
}
