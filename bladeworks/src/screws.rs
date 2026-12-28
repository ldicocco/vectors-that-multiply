//! Rigid bodies that move and turn, with one equation for both (Volume 2, Chapter 8).
//!
//! Velocity, momentum and force are bivectors of [`Pga3`]: lines, or sums of lines.

use crate::algebra::Pga3;
use crate::blade::Blade;
use crate::mechanics::Inertia;
use crate::multivector::Multivector;
use crate::pga3::embed;
use crate::space::{Bivector3, Vector3};
use crate::versor::Versor;

// ANCHOR: screws
/// The velocity of a body that turns at `rate` around the origin and moves with
/// `velocity`: the screw `Ω + e0 ∧ v`.
pub fn velocity_screw(rate: Bivector3, velocity: Vector3) -> Multivector<Pga3> {
    let shift = Multivector::<Pga3>::basis(0) * embed(Multivector::from(velocity));
    embed(Multivector::from(rate)) + shift
}

/// A force that acts at a point: the line `P ∨ F` along which it pulls.
pub fn force_at(point: Vector3, force: Vector3) -> Multivector<Pga3> {
    Multivector::<Pga3>::point(point).vee(Multivector::<Pga3>::direction(force))
}

/// A torque without a force: a line at infinity.
pub fn pure_torque(torque: Bivector3) -> Multivector<Pga3> {
    embed(Multivector::from(torque)).complement()
}
// ANCHOR_END: screws

// The components of a screw, as bit patterns of blades: `e0` is bit 0.
const YZ: [u32; 1] = [0b1100];
const ZX: [u32; 1] = [0b1010];
const XY: [u32; 1] = [0b0110];
const SHIFT: [u32; 3] = [0b0011, 0b0101, 0b1001];

// ANCHOR: body
/// A rigid body whose place and attitude are one motor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovingBody {
    /// The mass.
    pub mass: f64,
    /// The inertia for turning about the center of mass.
    pub inertia: Inertia,
    /// The motion from the body's frame to space. The frame's origin is the center of
    /// mass.
    pub pose: Versor<Pga3>,
    /// The momentum, a sum of lines in space.
    pub momentum: Multivector<Pga3>,
}

impl MovingBody {
    /// The momentum of a velocity screw, both in the body's frame.
    ///
    /// Six numbers are scaled, and the complement exchanges turning and shifting.
    pub fn momentum_of(self, velocity: Multivector<Pga3>) -> Multivector<Pga3> {
        velocity.map(|blade, x| x * self.weight(blade)).complement()
    }

    /// The velocity screw in the body's frame.
    pub fn velocity(self) -> Multivector<Pga3> {
        let momentum = self.pose.inverse().apply(self.momentum);
        let velocity = momentum.uncomplement();
        velocity.map(|blade, x| x / self.weight(blade))
    }

    /// The mass for a shift, or the moment of inertia for turning in a plane.
    fn weight(self, blade: Blade) -> f64 {
        match [blade.bits()] {
            YZ => self.inertia.yz,
            ZX => self.inertia.zx,
            XY => self.inertia.xy,
            _ => self.mass,
        }
    }

    /// The kinetic energy `½ V ∨ P`, of moving and turning together.
    pub fn energy(self) -> f64 {
        let momentum = self.pose.inverse().apply(self.momentum);
        0.5 * self.velocity().vee(momentum).scalar()
    }
}
// ANCHOR_END: body

// ANCHOR: step
impl MovingBody {
    /// A force, a line in space, acts for a time `dt`.
    pub fn kick(self, force: Multivector<Pga3>, dt: f64) -> Self {
        Self {
            momentum: self.momentum + force * dt,
            ..self
        }
    }

    /// Free motion. The momentum does not change at all.
    ///
    /// The energy is a sum of four parts: moving, and turning in each principal plane.
    /// Under one part alone, the velocity screw is constant and the motion is exact.
    pub fn coast(self, dt: f64) -> Self {
        let half = dt / 2.0;
        self.follow(&SHIFT, dt)
            .follow(&YZ, half)
            .follow(&ZX, half)
            .follow(&XY, dt)
            .follow(&ZX, half)
            .follow(&YZ, half)
    }

    /// Moves the body along some components of its velocity screw.
    fn follow(self, blades: &[u32], dt: f64) -> Self {
        let chosen = |blade: Blade, x| {
            if blades.contains(&blade.bits()) {
                x
            } else {
                0.0
            }
        };
        Self {
            pose: self.pose * Versor::exp(self.velocity().map(chosen) * dt),
            ..self
        }
    }

    /// One step under a force that depends on the pose.
    pub fn step(
        self,
        dt: f64,
        force: impl Fn(Versor<Pga3>) -> Multivector<Pga3>,
    ) -> Self {
        let half = dt / 2.0;
        let moved = self.kick(force(self.pose), half).coast(dt);
        moved.kick(force(moved.pose), half)
    }
}
// ANCHOR_END: step

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::mechanics::RigidBody;
    use crate::random::Random;
    use crate::space::Rotor3;

    type M = Multivector<Pga3>;

    /// Half of `ab - ba`.
    fn commutator(a: M, b: M) -> M {
        a.bracket(b) * 0.5
    }

    fn body(random: &mut Random) -> MovingBody {
        let resting = MovingBody {
            mass: 1.7,
            inertia: Inertia {
                yz: 1.0,
                zx: 2.0,
                xy: 2.5,
            },
            pose: Versor::<Pga3>::translation(random.vector3())
                * Versor::from(Rotor3::exp(random.vector3().plane())),
            momentum: M::zero(),
        };
        // About one radian per unit of time.
        let velocity = velocity_screw(random.vector3().plane(), random.vector3()) * 0.1;
        let momentum = resting.pose.apply(resting.momentum_of(velocity));
        MovingBody {
            momentum,
            ..resting
        }
    }

    #[test]
    fn the_momentum_is_the_sum_of_the_momenta_of_the_parts() {
        let mut random = Random::new(160);
        for _ in 0..20 {
            // Opposite points on the axes, so that the center of mass is the origin.
            let half = [0; 3].map(|_| random.between(0.5, 2.0));
            let axes = [Vector3::E1, Vector3::E2, Vector3::E3];
            let parts: Vec<Vector3> = axes
                .into_iter()
                .zip(half)
                .flat_map(|(axis, size)| [axis * size, axis * -size])
                .collect();
            let points: Vec<_> = parts.iter().map(|&x| (1.0, x)).collect();
            let moment = |plane: Bivector3| -> f64 {
                points
                    .iter()
                    .map(|(m, x)| m * x.contract(plane).length_squared())
                    .sum()
            };
            let whole = MovingBody {
                mass: 6.0,
                inertia: Inertia {
                    yz: moment(Bivector3::E23),
                    zx: moment(Bivector3::E31),
                    xy: moment(Bivector3::E12),
                },
                pose: Versor::identity(),
                momentum: M::zero(),
            };
            let (rate, velocity) = (random.vector3().plane(), random.vector3());
            let screw = velocity_screw(rate, velocity);
            let momenta = parts.iter().map(|&x| {
                // Ṗ = P × V is the velocity of the point, as a direction.
                let moving = commutator(M::point(x), screw);
                assert_close!(moving, M::direction(velocity + x.contract(rate)));
                force_at(x, velocity + x.contract(rate))
            });
            assert_close!(whole.momentum_of(screw), momenta.sum::<M>());
        }
    }

    #[test]
    fn forces_add_up_like_their_lines() {
        let mut random = Random::new(161);
        for _ in 0..20 {
            let [x, y, f] = std::array::from_fn(|_| random.vector3());
            // Along its line, a force can be moved.
            assert_close!(force_at(x + f * 0.7, f), force_at(x, f));
            // A pair of opposite forces is a torque.
            let pair = force_at(x, f) - force_at(y, f);
            assert_close!(pair, pure_torque((x - y).wedge(f)));
            // Power is V ∨ F, for a turn and for a shift.
            let (rate, v) = (random.vector3().plane(), random.vector3());
            let power = velocity_screw(rate, v).vee(force_at(x, f)).scalar();
            assert_close!(power, f.dot(v + x.contract(rate)));
        }
    }

    #[test]
    fn one_equation_contains_newtons_and_eulers() {
        let mut random = Random::new(162);
        for _ in 0..20 {
            let start = body(&mut random);
            let torque = random.vector3().plane();
            let place = random.vector3();
            let force = force_at(place, random.vector3()) + pure_torque(torque);
            let dt = 1e-5;
            let in_body = |b: MovingBody| b.pose.inverse().apply(b.momentum);
            let [after, before] =
                [dt, -dt].map(|dt| in_body(start.step(dt, |_| force)));
            let change = (after - before) * (0.5 / dt);
            // Ṗ = V × P + F, everything seen from the body.
            let expected = commutator(start.velocity(), in_body(start))
                + start.pose.inverse().apply(force);
            assert!(crate::Approx::deviation(&change, &expected) < 1e-6);
        }
    }

    #[test]
    fn a_free_body_moves_straight_and_turns_as_in_chapter_7() {
        let mut random = Random::new(163);
        let start = body(&mut random);
        let origin = M::point([0.0; 3]);
        let place = |b: MovingBody| {
            let position = b.pose.apply(origin).position();
            Vector3::from(position.expect("a finite point"))
        };
        // Split the motion: attitude from the images of the axes, momentum from Ω.
        let attitude = |b: MovingBody| {
            let [x, y, z] = [Vector3::E1, Vector3::E2, Vector3::E3].map(|e| {
                let moved = b.pose.apply(M::point(e)).position();
                Vector3::from(moved.expect("a finite point")) - place(b)
            });
            [x, y, z]
        };
        let turning = {
            let rate = start.velocity();
            let part = |bits| rate[Blade::from_bits(bits)];
            // The engine stores `e13`.
            Bivector3::new(part(0b1100), -part(0b1010), part(0b0110))
        };
        let [x, y, _] = attitude(start);
        let alone = RigidBody {
            inertia: start.inertia,
            attitude: crate::orbit::aim(x, y).expect("two axes"),
            momentum: start.inertia.momentum(turning),
        };
        let end = (0..4_000).fold(start, |b, _| b.coast(0.001));
        let alone = (0..4_000).fold(alone, |b, _| b.free_step(0.001));
        for (axis, e) in attitude(end).into_iter().zip([Vector3::E1, Vector3::E2]) {
            assert!((axis - alone.attitude.rotate(e)).length() < 1e-5);
        }
        assert_eq!(end.momentum, start.momentum);
        assert!((end.energy() - start.energy()).abs() < 1e-6);
        // The center of mass moves on a straight line.
        let halfway = (0..2_000).fold(start, |b, _| b.coast(0.001));
        let middle = (place(start) + place(end)) / 2.0;
        assert!((place(halfway) - middle).length() < 1e-5);
    }

    #[test]
    fn the_energy_is_that_of_the_motion_and_of_the_rotation() {
        let inertia = Inertia {
            yz: 1.0,
            zx: 2.0,
            xy: 2.5,
        };
        let (rate, velocity) =
            (Bivector3::new(0.3, -0.2, 0.5), Vector3::new(1.0, 2.0, -1.0));
        let mut body = MovingBody {
            mass: 1.7,
            inertia,
            pose: Versor::identity(),
            momentum: M::zero(),
        };
        body.momentum = body.momentum_of(velocity_screw(rate, velocity));
        let turning = 0.09 * 1.0 + 0.04 * 2.0 + 0.25 * 2.5;
        assert_close!(
            body.energy(),
            0.5 * (1.7 * velocity.length_squared() + turning)
        );
    }
}
