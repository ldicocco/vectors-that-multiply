//! Orbits and attitudes of satellites (Volume 1, Chapter 23; Volume 2, Chapters 5 and
//! 6).

use std::f64::consts::{PI, TAU};
use std::ops::{Add, Mul};

use crate::dual::{Dual, find_root};
use crate::scalar::Real;
use crate::space::{Bivector3, Even3, Rotor3, Vector3};

// ANCHOR: aim
/// The rotation that turns `e1` into the direction `first`, and `e2` as close to
/// `second` as that allows.
///
/// `None` if the two do not span a plane.
pub fn aim(first: Vector3, second: Vector3) -> Option<Rotor3> {
    let (first, second) = (first.normalized()?, second.normalized()?);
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
    /// Position and velocity at a time, counted from a passage through the lowest
    /// point.
    ///
    /// `None` if Newton's method does not settle. The tests have not seen that happen
    /// for eccentricities up to 0.95.
    pub fn at(&self, time: f64) -> Option<State> {
        let e = self.eccentricity;
        // Kepler's equation: this function of the angle grows evenly with the time.
        let clock = |angle: Dual| angle - Dual::from(e) * angle.sin();
        let rate = TAU / self.period();
        let hand = (rate * time + PI).rem_euclid(TAU) - PI;
        let angle =
            find_root(|x| clock(x) - Dual::from(hand), hand + e * hand.signum())?;

        // The angle as a function of time: its slope is the rate over the clock's
        // slope.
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

// ANCHOR: conserved
/// What does not change along an orbit.
impl State {
    /// The angular momentum per mass, `h = x ∧ v`: twice the area swept per second.
    pub fn area_rate(self) -> Bivector3 {
        self.position.wedge(self.velocity)
    }

    /// The energy per mass, `½ v² - k/r`.
    pub fn energy(self, gravity: f64) -> f64 {
        0.5 * self.velocity.length_squared() - gravity / self.position.length()
    }

    /// The vector `h v / k - x / r`. It points to the lowest point of the orbit, and
    /// its length is the eccentricity.
    pub fn eccentricity(self, gravity: f64) -> Vector3 {
        let turned = (self.area_rate() * self.velocity).vector;
        turned / gravity - self.position / self.position.length()
    }
}
// ANCHOR_END: conserved

// ANCHOR: through
impl Orbit {
    /// The orbit of a satellite that is seen in this state, and the time since its last
    /// passage through the lowest point.
    ///
    /// `None` if the satellite is too fast to return, or falls straight down.
    pub fn through(state: State, gravity: f64) -> Option<(Self, f64)> {
        let half_axis = -gravity / (2.0 * state.energy(gravity));
        let toward = state.eccentricity(gravity);
        let e = toward.length();
        // A circle has no lowest point: start counting here.
        let (lowest, e) = if e < 1e-12 {
            (state.position, 0.0)
        } else {
            (toward, e)
        };
        // A quarter turn onward, in the direction of the motion.
        let ahead = lowest.contract(state.area_rate());
        let orbit = Self::new(aim(lowest, ahead)?, half_axis, e, gravity)?;

        let Vector3 { x, y, .. } = orbit.frame.inverse().rotate(state.position);
        let width = (1.0 - e * e).sqrt();
        let angle = (y / width).atan2(x + half_axis * e);
        let turned = (angle - e * angle.sin()).rem_euclid(TAU);
        Some((orbit, turned / TAU * orbit.period()))
    }

    /// The eccentricity, between 0 and 1.
    pub fn eccentricity(&self) -> f64 {
        self.eccentricity
    }

    /// Half of the ellipse's length.
    pub fn half_axis(&self) -> f64 {
        self.half_axis
    }
}
// ANCHOR_END: through

// ANCHOR: root
/// The square root of a motion around a center of gravity.
///
/// The position is `x = U e1 Ũ`. The clock `s` runs fast near the center, `dt = r ds`,
/// so equal steps of `s` are short steps in time there. With this clock, `U` swings
/// like a weight on a spring: `U'' = ½ E U`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Root {
    /// The even element `U`: a rotation, and a stretch by the root of the distance.
    pub value: Even3,
    /// The change of `U` with `s`.
    pub rate: Even3,
    /// The energy per mass.
    pub energy: f64,
    /// The time that has passed.
    pub time: f64,
}

impl Root {
    /// The root of a state, at the time 0. `None` at the center of gravity.
    pub fn of(state: State, gravity: f64) -> Option<Self> {
        let State { position, velocity } = state;
        let half_turn = || Rotor3::new(Bivector3::E12, PI);
        let turn = (position.length() > 0.0)
            .then(|| Rotor3::between(Vector3::E1, position).or_else(half_turn))??;
        let value = Even3::from(turn) * position.length().sqrt();
        Some(Self {
            value,
            rate: velocity * value * Vector3::E1 * 0.5,
            energy: state.energy(gravity),
            time: 0.0,
        })
    }

    /// The state in ordinary variables. The velocity is not finite at the center.
    pub fn state(self) -> State {
        let Self { value, rate, .. } = self;
        let back = Vector3::E1 * value.reverse();
        State {
            position: (value * back).vector,
            velocity: (rate * back).vector * (2.0 / value.length_squared()),
        }
    }
}
// ANCHOR_END: root

// ANCHOR: advance
impl Root {
    /// The exact motion while the clock `s` advances by `ds`. No step is too long.
    pub fn advance(self, ds: f64) -> Self {
        let Self {
            value, rate, time, ..
        } = self;
        // The solutions of f'' = λ f that start like 1 and like s.
        let lambda = self.energy / 2.0;
        let w = lambda.abs().sqrt();
        let (cos, sin) = if (w * ds).abs() < 1e-4 {
            let z = lambda * ds * ds;
            (1.0 + z / 2.0, ds * (1.0 + z / 6.0))
        } else if lambda < 0.0 {
            ((w * ds).cos(), (w * ds).sin() / w)
        } else {
            ((w * ds).cosh(), (w * ds).sinh() / w)
        };
        // The time is the integral of r = U Ũ.
        let sine_squares = if (w * ds).abs() < 1e-2 {
            let z = lambda * ds * ds;
            ds.powi(3) * (1.0 / 3.0 + z / 15.0 + 2.0 * z * z / 315.0)
        } else {
            (cos * sin - ds) / (2.0 * lambda)
        };
        let mixed = (value * rate.reverse()).scalar;
        Self {
            value: value * cos + rate * sin,
            rate: value * (lambda * sin) + rate * cos,
            time: time
                + value.length_squared() * (ds + cos * sin) / 2.0
                + mixed * sin * sin
                + rate.length_squared() * sine_squares,
            ..self
        }
    }
}
// ANCHOR_END: advance

// ANCHOR: disturbed
impl Add for Root {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            value: self.value + rhs.value,
            rate: self.rate + rhs.rate,
            energy: self.energy + rhs.energy,
            time: self.time + rhs.time,
        }
    }
}

impl Mul<f64> for Root {
    type Output = Self;

    fn mul(self, s: f64) -> Self {
        Self {
            value: self.value * s,
            rate: self.rate * s,
            energy: self.energy * s,
            time: self.time * s,
        }
    }
}

impl Root {
    /// The change of everything with the clock `s`, if a small acceleration `extra`
    /// acts besides the attraction of the center. Nothing here is divided by the
    /// distance.
    pub fn change(self, extra: Vector3) -> Self {
        let distance = self.value.length_squared();
        // The velocity times the distance.
        let motion = (self.rate * (Vector3::E1 * self.value.reverse())).vector * 2.0;
        let push = extra * self.value * Vector3::E1 * distance;
        Self {
            value: self.rate,
            rate: (self.value * self.energy + push) * 0.5,
            energy: motion.dot(extra),
            time: distance,
        }
    }
}
// ANCHOR_END: disturbed

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mechanics::{Motion, rk4_step};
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

    fn random_state(random: &mut Random) -> State {
        State {
            position: random.vector3() + Vector3::E1 * 0.5,
            velocity: random.vector3() * 0.3,
        }
    }

    #[test]
    fn an_orbit_is_found_from_a_single_state() {
        let mut random = Random::new(121);
        let gravity = 3.0;
        for _ in 0..200 {
            let state = random_state(&mut random);
            let Some((orbit, time)) = Orbit::through(state, gravity) else {
                assert!(state.energy(gravity) >= 0.0);
                continue;
            };
            let again = orbit.at(time).expect("Kepler's equation");
            assert!((again.position - state.position).length() < 1e-7);
            assert!((again.velocity - state.velocity).length() < 1e-5);
            // The lowest point, from the eccentricity vector.
            let lowest = orbit.at(0.0).expect("Kepler's equation").position;
            let toward = state.eccentricity(gravity);
            assert!(
                lowest
                    .normalized()
                    .zip(toward.normalized())
                    .is_some_and(|(a, b)| (a - b).length() < 1e-6)
            );
        }
    }

    #[test]
    fn a_circle_starts_where_it_is_seen() {
        let state = State {
            position: Vector3::E2 * 4.0,
            velocity: Vector3::E3 * 0.5,
        };
        let (orbit, time) = Orbit::through(state, 1.0).expect("a circle");
        assert_close!(orbit.eccentricity(), 0.0);
        assert_close!(time, 0.0);
        assert_close!(orbit.at(0.0).expect("a circle").position, state.position);
    }

    #[test]
    fn the_root_of_an_orbit_moves_like_the_orbit() {
        let mut random = Random::new(122);
        let gravity = 2.0;
        for _ in 0..100 {
            let state = random_state(&mut random);
            let root = Root::of(state, gravity).expect("not at the center");
            let back = root.state();
            assert!((back.position - state.position).length() < 1e-12);
            assert!((back.velocity - state.velocity).length() < 1e-9);

            let later = root.advance(0.7);
            let State { position, velocity } = later.state();
            assert_close!(later.state().area_rate(), state.area_rate());
            let energy = later.state().energy(gravity);
            assert!(
                (energy - state.energy(gravity)).abs()
                    < 1e-6 * (1.0 + 1.0 / position.length())
            );
            // One long step equals many short ones, in position and in time.
            let steps = (0..1000).fold(root, |root, _| root.advance(0.0007));
            assert!((steps.time - later.time).abs() < 1e-9);
            assert!((steps.state().position - position).length() < 1e-9);
            // And the same time on the ellipse of Chapter 23, if it is one.
            if let Some((orbit, time)) = Orbit::through(state, gravity) {
                let expected = orbit.at(time + later.time).expect("Kepler's equation");
                assert!((expected.position - position).length() < 1e-6);
                assert!((expected.velocity - velocity).length() < 1e-4);
            }
        }
    }

    #[test]
    fn a_disturbed_root_moves_like_a_disturbed_orbit() {
        let mut random = Random::new(123);
        let gravity = 2.0;
        for _ in 0..20 {
            let start = State {
                position: random.vector3().normalized().expect("a direction"),
                velocity: random.vector3() * 0.2,
            };
            let wind = random.vector3() * 0.05;
            let root = Root::of(start, gravity).expect("not at the center");
            let end = (0..2_000).fold(root, |root, _| {
                rk4_step(root, 0.0005, |root| root.change(wind))
            });
            let motion = Motion {
                position: start.position,
                velocity: start.velocity,
            };
            let direct = (0..20_000).fold(motion, |motion, _| {
                rk4_step(motion, end.time / 20_000.0, |at| {
                    let r = at.position.length();
                    Motion {
                        position: at.velocity,
                        velocity: wind - at.position * (gravity / r.powi(3)),
                    }
                })
            });
            let state = end.state();
            assert!((state.position - direct.position).length() < 1e-7);
            assert!((state.energy(gravity) - end.energy).abs() < 1e-7);
        }
    }

    #[test]
    fn the_root_in_space_is_the_matrix_of_kustaanheimo_and_stiefel() {
        let mut random = Random::new(124);
        for _ in 0..20 {
            let [a, b, c, d] = std::array::from_fn(|_| random.between(-1.0, 1.0));
            let root = Even3 {
                scalar: a,
                bivector: Bivector3::new(-d, c, -b),
            };
            let expected = Vector3::new(
                a * a - b * b - c * c + d * d,
                2.0 * (a * b - c * d),
                2.0 * (a * c + b * d),
            );
            let x = root * Vector3::E1 * root.reverse();
            assert_close!(x.vector, expected);
        }
    }

    #[test]
    fn a_parabola_is_no_special_case() {
        let gravity = 1.0;
        for energy in [-1e-9, 0.0, 1e-9] {
            let speed = 2f64.sqrt() + energy;
            let state = State {
                position: Vector3::E1,
                velocity: Vector3::E2 * speed,
            };
            let root = Root::of(state, gravity).expect("not at the center");
            let far = root.advance(3.0).state();
            assert!((far.energy(gravity)).abs() < 1e-7);
            // The orbit equation for e = 1: r + x = h²/k.
            assert!((far.position.length() + far.position.x - 2.0).abs() < 1e-7);
        }
    }

    #[test]
    fn aiming_does_not_depend_on_lengths() {
        let expected = aim(Vector3::E2, Vector3::E3);
        assert_close!(aim(Vector3::E2 * 1e-15, Vector3::E3 * 1e-15), expected);
        let nearly = Vector3::E1 * 1e5 + Vector3::E2 * 1e-9;
        assert_eq!(aim(Vector3::E1, nearly), None);
    }

    #[test]
    fn many_short_steps_make_a_long_one() {
        let state = State {
            position: Vector3::E1,
            velocity: Vector3::new(0.0, 1.1, 0.2),
        };
        let root = Root::of(state, 1.0).expect("not at the center");
        // On both sides of the limit where the series takes over.
        for (step, count) in [(1e-4, 10_000), (1e-2, 100)] {
            let short = (0..count).fold(root, |root, _| root.advance(step));
            let long = root.advance(step * f64::from(count));
            assert_close!(short.state().position, long.state().position);
            assert_close!(short.time, long.time);
        }
    }
}
