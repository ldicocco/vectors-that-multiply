//! Tools for Volume 2: integrators, rigid bodies and phase space.

use std::ops::{Add, Mul};

use crate::dual::{Dual, gradient};
use crate::plane::{Bivector2, Vector2};
use crate::space::{Bivector3, Rotor3};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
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
