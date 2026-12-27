//! A satellite that is turned by the gradient of gravity (Volume 2, Chapter 20).
//!
//! The center of mass follows a circle around the Earth, in the plane `e12`. The
//! satellite turns about its center of mass.

use crate::mechanics::{Inertia, RigidBody};
use crate::space::{Bivector3, Rotor3};

// ANCHOR: satellite
/// A rigid satellite on a circular orbit in the plane `e12`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Satellite {
    /// The satellite, seen from its center of mass.
    pub body: RigidBody,
    /// How fast the satellite goes around the Earth, as an angle per time.
    pub orbit: f64,
    /// The time since the satellite was above `e1`.
    pub time: f64,
}

impl Satellite {
    /// The horizontal plane below the satellite. Its axis is the vertical.
    pub fn horizon(self) -> Bivector3 {
        let (sin, cos) = (self.orbit * self.time).sin_cos();
        Bivector3::new(cos, sin, 0.0)
    }

    /// The horizontal plane in the frame of the body.
    fn seen(self) -> Bivector3 {
        self.body.attitude.inverse().rotate_plane(self.horizon())
    }

    /// The torque of gravity in the frame of the body: `3 n² 𝓘(H) × H`.
    pub fn torque(self) -> Bivector3 {
        let horizon = self.seen();
        let momentum = self.body.inertia.momentum(horizon);
        momentum.commutator(horizon) * (3.0 * self.orbit * self.orbit)
    }
}
// ANCHOR_END: satellite

// ANCHOR: conserved
impl Satellite {
    /// The part of the potential energy that depends on the attitude: `3 n² ½ H · 𝓘(H)`.
    pub fn potential(self) -> f64 {
        3.0 * self.orbit * self.orbit * self.body.inertia.energy(self.seen())
    }

    /// The conserved quantity: the energy of turning, minus the rate of the orbit times
    /// the angular momentum in the plane of the orbit.
    pub fn budget(self) -> f64 {
        let energy = self.body.energy() + self.potential();
        energy - self.orbit * self.body.space_momentum().xy
    }
}
// ANCHOR_END: conserved

// ANCHOR: step
impl Satellite {
    /// One step: half a step of free rotation, the whole torque, another half step.
    pub fn step(self, dt: f64) -> Self {
        let half = dt / 2.0;
        let middle = Self {
            body: self.body.free_step(half),
            time: self.time + half,
            ..self
        };
        Self {
            body: middle.body.kick(middle.torque(), dt).free_step(half),
            time: middle.time + half,
            ..self
        }
    }
}
// ANCHOR_END: step

// ANCHOR: released
impl Satellite {
    /// A satellite whose axis `e1` points away from the Earth, at the time zero.
    ///
    /// The rate is the one that a passenger sees who looks at the Earth all the time.
    pub fn released(inertia: Inertia, orbit: f64, rate: Bivector3) -> Self {
        Self {
            body: RigidBody {
                inertia,
                attitude: Rotor3::IDENTITY,
                momentum: inertia.momentum(rate + Bivector3::E12 * orbit),
            },
            orbit,
            time: 0.0,
        }
    }

    /// The cosine of the angle between the axis `e1` of the satellite and the vertical.
    pub fn uprightness(self) -> f64 {
        // The angle between two axes is the angle between their planes.
        self.seen().yz
    }
}
// ANCHOR_END: released

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::random::Random;
    use crate::space::Vector3;

    const INERTIA: Inertia = Inertia {
        yz: 0.2,
        zx: 1.0,
        xy: 1.1,
    };

    fn direction(random: &mut Random) -> Vector3 {
        let mut part = || random.between(-1.0, 1.0);
        Vector3::new(part(), part(), part())
    }

    #[test]
    fn the_torque_is_the_sum_of_all_forces() {
        let mut random = Random::new(201);
        // Forty mass points within about a meter, 7000 km from the center of the Earth,
        // in meters and in units with k = 1.
        let mut points: Vec<(f64, Vector3)> = (0..40)
            .map(|_| (random.between(0.5, 2.0), direction(&mut random)))
            .collect();
        let mass: f64 = points.iter().map(|(m, _)| m).sum();
        let center = points
            .iter()
            .fold(Vector3::default(), |sum, &(m, x)| sum + x * (m / mass));
        points.iter_mut().for_each(|(_, x)| *x = *x - center);

        let distance = 7e6;
        let up = direction(&mut random).normalized().expect("a direction");
        let sum = points.iter().fold(Bivector3::default(), |sum, &(m, y)| {
            let place = up * distance + y;
            sum + y.wedge(place * (-m / place.length().powi(3)))
        });
        let (inertia, axes) = Inertia::of_points(&points).expect("finite masses");
        let seen = axes.inverse().rotate_plane(up.plane());
        let turn = inertia.momentum(seen).commutator(seen);
        let formula = turn * (3.0 / distance.powi(3));
        let error = (axes.rotate_plane(formula) - sum).area() / sum.area();
        assert!(error < 1e-6, "{error}");
    }

    #[test]
    fn the_torque_is_the_slope_of_the_potential() {
        let mut random = Random::new(202);
        let turn = |random: &mut Random| {
            let (a, b) = (direction(random), direction(random));
            a.wedge(b)
        };
        for _ in 0..20 {
            let mut at = Satellite::released(INERTIA, 0.7, Bivector3::default());
            at.time = random.between(0.0, 9.0);
            at.body.attitude = Rotor3::exp(turn(&mut random));
            let small = turn(&mut random) * 1e-5;
            let turned = |by: Bivector3| {
                let mut at = at;
                at.body.attitude = at.body.attitude * Rotor3::exp(by);
                at.potential()
            };
            let work = -(turned(small) - turned(-small)) / 2.0;
            assert!((work - at.torque().inner(small)).abs() < 1e-13);
        }
    }

    #[test]
    fn the_budget_is_constant_up_to_the_order_of_the_step() {
        let rate = Bivector3::new(0.3, 0.4, 1.2);
        let start = Satellite::released(INERTIA, 1.0, rate);
        let change = |steps: u32| {
            let dt = 5.0 / f64::from(steps);
            let end = (0..steps).fold(start, |at, _| at.step(dt));
            (end.budget() - start.budget()).abs()
        };
        let (coarse, fine) = (change(500), change(1000));
        assert!(coarse < 1e-3, "{coarse}");
        assert!((3.5..4.5).contains(&(coarse / fine)), "{coarse} {fine}");
    }

    #[test]
    fn a_satellite_at_rest_keeps_pointing_at_the_earth() {
        let start = Satellite::released(INERTIA, 1.0, Bivector3::default());
        let end = (0..10_000).fold(start, |at, _| at.step(0.01));
        assert_close!(end.uprightness(), 1.0);
    }
}
