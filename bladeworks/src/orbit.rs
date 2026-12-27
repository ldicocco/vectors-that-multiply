//! Orbits and attitudes of satellites (Volume 1, Chapter 23).

use std::f64::consts::{PI, TAU};

use crate::dual::{Dual, find_root};
use crate::scalar::Real;
use crate::space::{Bivector3, Rotor3, Vector3};

// ANCHOR: aim
/// The rotation that turns `e1` into the direction `first`, and `e2` as close to `second`
/// as that allows.
///
/// `None` if the two do not span a plane.
pub fn aim(first: Vector3, second: Vector3) -> Option<Rotor3> {
    let first = first.normalized()?;
    // What `second` says beyond `first`.
    let second = second - first * first.dot(second);
    if second.length() < 1e-12 {
        return None;
    }
    // `between` has no answer for opposite directions. Any half turn will do there,
    // because the second step corrects it.
    let half_turn = |plane| Rotor3::new(plane, PI);
    let look =
        Rotor3::between(Vector3::E1, first).or_else(|| half_turn(Bivector3::E12))?;
    let roll = Rotor3::between(look.rotate(Vector3::E2), second)
        .or_else(|| half_turn(first.plane()))?;
    Some(roll * look)
}
// ANCHOR_END: aim

// ANCHOR: orbit
/// An ellipse around a center of gravity, and the motion along it.
///
/// Lengths and times are in the units of `gravity`, for example km³/s².
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    frame: Rotor3,
    half_axis: f64,
    eccentricity: f64,
    gravity: f64,
}

/// Where a satellite is, and how fast it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    /// The position, seen from the center of gravity.
    pub position: Vector3,
    /// The velocity.
    pub velocity: Vector3,
}

impl Orbit {
    /// The orbit whose lowest point lies in the direction `frame` turns `e1` into, and
    /// whose plane is the image of `e12`.
    ///
    /// `half_axis` is half of the ellipse's length. `None` unless it and `gravity` are
    /// positive and the eccentricity lies between 0 (included) and 1 (excluded).
    pub fn new(
        frame: Rotor3,
        half_axis: f64,
        eccentricity: f64,
        gravity: f64,
    ) -> Option<Self> {
        let is_ellipse = (0.0..1.0).contains(&eccentricity);
        (is_ellipse && half_axis > 0.0 && gravity > 0.0).then_some(Self {
            frame,
            half_axis,
            eccentricity,
            gravity,
        })
    }

    /// The plane of the orbit, as a unit area that turns with the satellite.
    pub fn plane(&self) -> Bivector3 {
        self.frame.rotate_plane(Bivector3::E12)
    }

    /// The time for one revolution, by Kepler's third law.
    pub fn period(&self) -> f64 {
        TAU * (self.half_axis.powi(3) / self.gravity).sqrt()
    }
}
// ANCHOR_END: orbit

// ANCHOR: at
impl Orbit {
    /// Position and velocity at a time, counted from a passage through the lowest point.
    ///
    /// `None` if Newton's method does not settle. The tests have not seen that happen for
    /// eccentricities up to 0.95.
    pub fn at(&self, time: f64) -> Option<State> {
        let e = self.eccentricity;
        // Kepler's equation: this function of the angle grows evenly with the time.
        let clock = |angle: Dual| angle - Dual::from(e) * angle.sin();
        let rate = TAU / self.period();
        let hand = (rate * time + PI).rem_euclid(TAU) - PI;
        let angle =
            find_root(|x| clock(x) - Dual::from(hand), hand + e * hand.signum())?;

        // The angle as a function of time: its slope is the rate over the clock's slope.
        let angle = Dual {
            value: angle,
            slope: rate / clock(Dual::variable(angle)).slope,
        };
        let width = self.half_axis * (1.0 - e * e).sqrt();
        let along = Dual::from(self.half_axis) * (angle.cos() - Dual::from(e));
        let across = Dual::from(width) * angle.sin();
        let place = |x, y| self.frame.rotate(Vector3::new(x, y, 0.0));
        Some(State {
            position: place(along.value, across.value),
            velocity: place(along.slope, across.slope),
        })
    }
}
// ANCHOR_END: at

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;
    use crate::{Approx, assert_close};

    #[test]
    fn aiming_turns_both_directions() {
        let mut random = Random::new(111);
        let directions = [Vector3::E1, -Vector3::E1, Vector3::E2, -Vector3::E3];
        for i in 0..200 {
            let first = directions.get(i).copied().unwrap_or(random.vector3());
            let second = random.vector3();
            let rotor = aim(first, second).expect("they span a plane");
            assert_close!(rotor.rotate(Vector3::E1).cross(first), Vector3::default());
            assert!(rotor.rotate(Vector3::E1).dot(first) > 0.0);
            // `second` has no part along the third axis, and a positive one along `e2`.
            assert_close!(rotor.rotate(Vector3::E3).dot(second), 0.0);
            assert!(rotor.rotate(Vector3::E2).dot(second) > 0.0);
        }
        // Both steps are half turns.
        let back = aim(-Vector3::E1, Vector3::E2).expect("they span a plane");
        assert_close!(back.rotate(Vector3::E2), Vector3::E2);
        assert_eq!(aim(Vector3::E1, Vector3::E1 * 2.0), None);
        assert_eq!(aim(Vector3::default(), Vector3::E1), None);
    }

    /// Orbits of all shapes, in units in which the period is 2π for `half_axis` 1.
    fn orbits(random: &mut Random) -> impl Iterator<Item = Orbit> {
        std::iter::repeat_with(|| {
            let frame = Rotor3::exp(random.vector3().plane() / 5.0);
            let [half_axis, e] = [random.between(0.5, 2.0), random.between(0.0, 0.95)];
            Orbit::new(frame, half_axis, e, 1.0).expect("an ellipse")
        })
    }

    #[test]
    fn the_satellite_obeys_newton_and_kepler() {
        let mut random = Random::new(112);
        let orbits: Vec<_> = orbits(&mut random).take(100).collect();
        for orbit in orbits {
            let period = orbit.period();
            let mut areas = Vec::new();
            for time in [-0.37, 0.0, 0.01, 0.2, 0.499, 0.5, 0.77, 3.3] {
                let State { position, velocity } =
                    orbit.at(time * period).expect("it settles");
                // The distance and the speed fit the energy -1/(2a).
                let energy = velocity.length_squared() / 2.0 - 1.0 / position.length();
                let expected = -0.5 / orbit.half_axis;
                assert!((energy - expected).abs() < 1e-9 / (1.0 - orbit.eccentricity));
                areas.push(position.wedge(velocity));
            }
            for area in &areas {
                assert_close!(*area, areas[0]);
                assert_close!(area.normalized(), Some(orbit.plane()));
            }
        }
    }

    #[test]
    fn velocity_is_the_change_of_position() {
        let mut random = Random::new(113);
        let orbits: Vec<_> = orbits(&mut random).take(50).collect();
        for orbit in orbits.into_iter().filter(|o| o.eccentricity < 0.8) {
            let (time, h) = (random.between(0.0, 6.0), 1e-5);
            let [before, now, after] =
                [time - h, time, time + h].map(|t| orbit.at(t).expect("it settles"));
            let change = (after.position - before.position) / (2.0 * h);
            assert!(change.deviation(&now.velocity) < 1e-5);
        }
    }

    #[test]
    fn a_circular_orbit_at_400_km_takes_92_minutes() {
        let orbit = Orbit::new(Rotor3::IDENTITY, 6771.0, 0.0, 398_600.4);
        let orbit = orbit.expect("a circle");
        assert!((orbit.period() / 60.0 - 92.4).abs() < 0.1);
        let start = orbit.at(0.0).expect("it settles");
        assert_close!(start.position, Vector3::E1 * 6771.0);
        assert!((start.velocity.length() - 7.6726).abs() < 1e-4);
        assert_eq!(Orbit::new(Rotor3::IDENTITY, 1.0, 1.0, 1.0), None);
    }
}
