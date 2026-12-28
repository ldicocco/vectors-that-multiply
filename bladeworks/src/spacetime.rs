//! Spacetime, observers and motion near the speed of light (Volume 3, Chapters 8 to
//! 12).

use crate::algebra::{G3, Sta, blades};
use crate::blade::Blade;
use crate::fields::{Field, energy, split};
use crate::multivector::Multivector;
use crate::space::{Even3, Rotor3, Vector3};
use crate::versor::Versor;

// ANCHOR: event
/// An element of the algebra of spacetime.
pub type Spacetime = Multivector<Sta>;

/// The event at a time and a place, `t γ0 + x γ1 + y γ2 + z γ3`.
///
/// Times and lengths have the same unit: the speed of light is 1.
pub fn event(time: f64, place: Vector3) -> Spacetime {
    let [g0, g1, g2, g3] = [0, 1, 2, 3].map(Spacetime::basis);
    g0 * time + g1 * place.x + g2 * place.y + g3 * place.z
}

/// The way back: the time and the place, as numbers.
pub fn time_and_place(x: Spacetime) -> (f64, Vector3) {
    let [time, x, y, z] = [0, 1, 2, 3].map(|k| x[Blade::vector(k)]);
    (time, Vector3::new(x, y, z))
}
// ANCHOR_END: event

// ANCHOR: separation
/// What can travel from one event to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Separation {
    /// A clock. On the straight way, it shows this time.
    Time(f64),
    /// Light, and nothing else.
    Light,
    /// Nothing. Somebody finds the events simultaneous, at this distance.
    Space(f64),
}

impl Separation {
    /// Looks at the square of the vector between the events.
    pub fn of(step: Spacetime) -> Self {
        let square = (step * step).scalar();
        // The time and the distance are rounded. Are they equal up to that?
        let size: f64 = step.terms().map(|(_, x)| x * x).sum();
        if square.abs() <= 1e-12 * size {
            Self::Light
        } else if square > 0.0 {
            Self::Time(square.sqrt())
        } else {
            Self::Space((-square).sqrt())
        }
    }
}
// ANCHOR_END: separation

// ANCHOR: clock
/// The time that a clock shows after a journey from event to event.
///
/// `None` if a part of the journey is not slower than light. Whether each event is
/// later than the one before is not checked.
pub fn clock_time(journey: &[Spacetime]) -> Option<f64> {
    journey
        .windows(2)
        .map(|part| match Separation::of(part[1] - part[0]) {
            Separation::Time(time) => Some(time),
            Separation::Light | Separation::Space(_) => None,
        })
        .sum()
}
// ANCHOR_END: clock

// ANCHOR: observer
/// The velocity in spacetime of something that moves with `v`: a vector with square 1.
///
/// `None` from the speed of light on.
pub fn velocity(v: Vector3) -> Option<Spacetime> {
    let direction = event(1.0, v);
    let is_slow = (direction * direction).scalar() > 0.0;
    is_slow.then(|| direction / direction.norm())
}

/// The time and the place of an event for an observer: the two parts of `x u`.
pub fn observe(x: Spacetime, observer: Spacetime) -> (f64, Spacetime) {
    let product = x * observer;
    (product.scalar(), product.grade(2))
}
// ANCHOR_END: observer

// ANCHOR: space
/// A blade of space in spacetime: every factor `e_k` becomes `γ_k γ0`.
fn relative(blade: Blade) -> Spacetime {
    let g0 = Spacetime::basis(0);
    blade
        .factors()
        .map(|k| Spacetime::basis(k + 1) * g0)
        .product()
}

impl From<Multivector<G3>> for Spacetime {
    fn from(element: Multivector<G3>) -> Self {
        element.terms().map(|(blade, x)| relative(blade) * x).sum()
    }
}

/// A vector of space, or any other element, as the observer `γ0` finds it in spacetime.
pub fn in_spacetime(element: impl Into<Multivector<G3>>) -> Spacetime {
    element.into().into()
}

/// The even part of an element, as the observer `γ0` writes it in the algebra of space.
pub fn in_space(element: Spacetime) -> Multivector<G3> {
    let part = |blade| {
        let unit = relative(blade);
        // The square of a unit blade is 1 or -1, so its cube is its inverse.
        (unit * unit * unit * element).scalar()
    };
    blades::<G3>().into_iter().map(|b| (b, part(b))).collect()
}
// ANCHOR_END: space

// ANCHOR: boost
impl Versor<Sta> {
    /// The boost `e^(α/2)`. The vector `α` points along the motion, and its length is
    /// the rapidity.
    pub fn boost(rapidity: Vector3) -> Self {
        // `exp` computes `e^(-Θ/2)`.
        Self::exp(-in_spacetime(rapidity))
    }

    /// The velocity of somebody who was at rest before the motion: the image of `γ0`.
    pub fn velocity(self) -> Spacetime {
        self.apply(Spacetime::basis(0))
    }
}
// ANCHOR_END: boost

// ANCHOR: factor
/// The rapidity of a velocity in spacetime, as a vector of the observer `γ0`.
pub fn rapidity(velocity: Spacetime) -> Vector3 {
    // The length of `w` is the hyperbolic sine of the rapidity.
    let (_, w) = time_and_place(velocity);
    let sine = w.length();
    let factor = if sine > 1e-8 {
        sine.asinh() / sine
    } else {
        1.0
    };
    w * factor
}

impl Versor<Sta> {
    /// Takes a product of boosts and rotations apart: first a rotation, then a boost.
    ///
    /// `None` if the versor reverses the time or mirrors the space.
    pub fn boost_and_turn(self) -> Option<(Vector3, Rotor3)> {
        let rapidity = rapidity(self.velocity());
        let rest = Self::boost(rapidity).inverse() * self;
        let element = in_space(rest.into());
        let [_, axis] = split(element);
        let turn = Rotor3::normalize(Even3 {
            scalar: element.scalar(),
            bivector: axis.plane(),
        })?;
        Some((rapidity, turn))
    }
}

impl From<Rotor3> for Versor<Sta> {
    fn from(turn: Rotor3) -> Self {
        let element = Multivector::<G3>::from(Even3::from(turn));
        Self::from_checked(element.into())
    }
}
// ANCHOR_END: factor

// ANCHOR: momentum
/// The energy and momentum of a particle, from its mass and the momentum in space.
pub fn momentum(mass: f64, p: Vector3) -> Spacetime {
    event((mass * mass + p.dot(p)).sqrt(), p)
}

/// The mass that belongs to an energy and momentum: the length of the vector.
///
/// `None` if the momentum is larger than the energy. If the energy is almost a million
/// times the mass or more, rounding errors hide the mass, and the result is 0.
pub fn mass(p: Spacetime) -> Option<f64> {
    match Separation::of(p) {
        Separation::Time(mass) => Some(mass),
        Separation::Light => Some(0.0),
        Separation::Space(_) => None,
    }
}
// ANCHOR_END: momentum

// ANCHOR: traveler
/// Somebody who carries a clock and three axes along a worldline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traveler {
    /// Where and when the traveler is.
    pub place: Spacetime,
    /// The motion that takes the axes `γ0, γ1, γ2, γ3` to the traveler's own.
    pub frame: Versor<Sta>,
}

impl Traveler {
    /// Moves on for a short time of the traveler's clock.
    ///
    /// `rate` is the bivector `Ω` of the turn, `v̇ = Ω · v`, for an observer outside.
    pub fn step(self, time: f64, rate: impl Fn(Spacetime) -> Spacetime) -> Self {
        let half = |frame: Versor<Sta>| frame.velocity() * (time / 2.0);
        let middle = self.place + half(self.frame);
        let frame = Versor::exp(rate(middle) * -time) * self.frame;
        let place = middle + half(frame);
        Self { place, frame }
    }

    /// Moves on with an engine. The acceleration is the one that the traveler feels,
    /// as a vector of the traveler's own space.
    pub fn accelerate(self, time: f64, felt: Vector3) -> Self {
        let own = in_spacetime(felt);
        self.step(time, |_| self.frame.apply(own))
    }
}
// ANCHOR_END: traveler

// ANCHOR: field
/// The electric and the magnetic part of a field for an observer: the areas that
/// contain the direction `u`, and those that do not.
pub fn field_parts(field: Spacetime, u: Spacetime) -> [Spacetime; 2] {
    let mirrored = u * field * u;
    [(field - mirrored) * 0.5, (field + mirrored) * 0.5]
}

/// The field `E + IB` that a moving observer measures: `L̃ F L`.
pub fn seen_by(observer: Versor<Sta>, field: Field) -> Field {
    in_space(observer.inverse().apply(field.into()))
}
// ANCHOR_END: field

// ANCHOR: calm
/// The observer for whom `E` and `B` are parallel, or one of them is zero.
///
/// `None` for a wave of light, and for no field at all.
pub fn calm_observer(field: Field) -> Option<Versor<Sta>> {
    let (density, flow) = energy(field);
    let speed = flow.length() / density;
    // The energy flows with this speed. The observer has half of its rapidity.
    let direction = flow.normalized().unwrap_or_default();
    // For light it is 1, up to rounding.
    (speed < 1.0 - 1e-12).then(|| Versor::boost(direction * (speed.atanh() / 2.0)))
}
// ANCHOR_END: calm

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approx::Approx;
    use crate::assert_close;
    use crate::fields::join;
    use crate::random::Random;
    use std::array;

    #[test]
    fn the_square_of_an_event_is_its_interval() {
        let mut random = Random::new(801);
        for _ in 0..20 {
            let (t, x) = (random.between(-2.0, 2.0), random.vector3());
            assert_eq!(time_and_place(event(t, x)), (t, x));
            let square = event(t, x) * event(t, x);
            assert_close!(square, Spacetime::from(t * t - x.dot(x)));
        }
    }

    #[test]
    fn separations_have_three_kinds() {
        let step = |t, x| Separation::of(event(t, Vector3::E2 * x));
        assert_eq!(step(5.0, 3.0), Separation::Time(4.0));
        assert_eq!(step(-3.0, 5.0), Separation::Space(4.0));
        assert_eq!(step(0.1 + 0.2, 0.3), Separation::Light);
    }

    #[test]
    fn a_detour_takes_less_time() {
        let (start, end) = (
            event(0.0, Vector3::default()),
            event(10.0, Vector3::default()),
        );
        let mut random = Random::new(803);
        for _ in 0..50 {
            let corner = event(5.0, random.vector3() * 0.1);
            let time = clock_time(&[start, corner, end]).unwrap();
            assert!(time < 10.0);
        }
        assert_eq!(clock_time(&[start, event(1.0, Vector3::E1), end]), None);
    }

    #[test]
    fn an_observer_sees_time_and_place() {
        let u = velocity(Vector3::E1 * 0.6).unwrap();
        assert_close!((u * u).scalar(), 1.0);
        assert_eq!(velocity(Vector3::E1), None);
        // The observer's own place is always zero, and the own clock shows the time.
        let (time, place) = observe(u * 7.0, u);
        assert_close!(time, 7.0);
        assert_close!(place, Spacetime::zero());
        let (time, place) = observe(event(2.0, Vector3::E3), Spacetime::basis(0));
        assert_eq!(time, 2.0);
        assert_eq!(in_space(place), Vector3::E3.into());
    }

    #[test]
    fn a_boost_changes_the_velocity() {
        let mut random = Random::new(901);
        let direction = random.vector3().normalized().unwrap();
        let boost = Versor::boost(direction * 0.7);
        let expected = velocity(direction * 0.7_f64.tanh()).unwrap();
        assert_close!(boost.velocity(), expected);
        assert_close!(rapidity(boost.velocity()), direction * 0.7);
        assert_close!(rapidity(Spacetime::basis(0)), Vector3::default());
        // Rapidities in the same direction add up.
        let twice = Versor::boost(direction * 0.4) * Versor::boost(direction * 0.3);
        assert_close!(twice, boost);
    }

    #[test]
    fn every_rotor_is_a_turn_and_a_boost() {
        let mut random = Random::new(903);
        for _ in 0..20 {
            let along = random.vector3() * 0.1;
            let turn = Rotor3::exp(random.vector3().plane() * 0.2);
            let rotor = Versor::boost(along) * turn.into();
            let (rapidity, rest) = rotor.boost_and_turn().unwrap();
            assert_close!(rapidity, along);
            assert_close!(rest.log(), turn.log());
        }
        let [g0, g1] =
            [0, 1].map(|k| Versor::<Sta>::mirror(Spacetime::basis(k)).unwrap());
        assert_eq!((g0 * g1).boost_and_turn(), None);
    }

    #[test]
    fn perpendicular_boosts_leave_a_turn() {
        let (a, b) = (0.8, 1.1);
        let rotor = Versor::boost(Vector3::E2 * b) * Versor::boost(Vector3::E1 * a);
        let (_, turn) = rotor.boost_and_turn().unwrap();
        let half = (a / 2.0).tanh() * (b / 2.0).tanh();
        assert_close!(turn.log().area(), 2.0 * half.atan());
    }

    #[test]
    fn the_mass_is_the_length_of_the_momentum() {
        let mut random = Random::new(1001);
        let p = momentum(3.0, random.vector3());
        assert_close!(mass(p).unwrap(), 3.0);
        assert_eq!(mass(event(5.0, Vector3::E2 * 5.0)), Some(0.0));
        assert_eq!(mass(event(1.0, Vector3::E2 * 5.0)), None);
        // The masses of two particles that fly apart do not add up to the mass of both.
        let pair = momentum(1.0, Vector3::E1) + momentum(1.0, -Vector3::E1);
        assert_close!(mass(pair).unwrap(), 8.0_f64.sqrt());
    }

    #[test]
    fn a_constant_engine_gives_a_hyperbola() {
        let start = Traveler {
            place: event(0.0, Vector3::E1),
            frame: Versor::identity(),
        };
        let end = (0..2000).fold(start, |ship, _| ship.accelerate(0.001, Vector3::E1));
        assert_close!(rapidity(end.frame.velocity()), Vector3::E1 * 2.0);
        let expected = event(2.0_f64.sinh(), Vector3::E1 * 2.0_f64.cosh());
        assert!(end.place.deviation(&expected) < 1e-6);
    }

    #[test]
    fn the_field_splits_for_every_observer() {
        let mut random = Random::new(1101);
        for _ in 0..20 {
            let [e, b] = [random.vector3(), random.vector3()];
            let field = join(e, b);
            let observer = Versor::boost(random.vector3() * 0.1);
            let u = observer.velocity();
            let [electric, magnetic] = field_parts(field.into(), u);
            assert_close!(electric + magnetic, field.into());
            // The parts are the vector and the area of the observer's own space.
            let [own_e, own_b] = split(seen_by(observer, field));
            assert_close!(electric, observer.apply(in_spacetime(own_e)));
            assert_close!(
                magnetic,
                observer.apply(join(Vector3::default(), own_b).into())
            );
        }
    }

    #[test]
    fn a_moving_observer_mixes_the_fields() {
        let mut random = Random::new(1103);
        let [e, b, n] = [0; 3].map(|_| random.vector3());
        let n = n.normalized().unwrap();
        let (v, factor) = (0.6, 1.25);
        let field = seen_by(Versor::boost(n * f64::atanh(v)), join(e, b));
        let [own_e, own_b] = split(field);
        let along = |x: Vector3| n * x.dot(n);
        let across = |x: Vector3| x - along(x);
        let velocity = n * v;
        assert_close!(own_e, along(e) + across(e + velocity.cross(b)) * factor);
        assert_close!(own_b, along(b) + across(b - velocity.cross(e)) * factor);
    }

    #[test]
    fn the_calm_observer_sees_parallel_fields() {
        let mut random = Random::new(1105);
        for _ in 0..20 {
            let field = join(random.vector3(), random.vector3());
            let observer = calm_observer(field).unwrap();
            let [e, b] = split(seen_by(observer, field));
            assert_close!(e.cross(b), Vector3::default());
        }
        assert_eq!(calm_observer(join(Vector3::E1, Vector3::E2)), None);
        assert_eq!(calm_observer(Field::zero()), None);
        for _ in 0..100 {
            let (e, k) = (random.vector3(), random.vector3());
            let across = e.cross(k);
            let b = across * (e.length() / across.length());
            assert_eq!(calm_observer(join(e, b)), None);
        }
    }

    #[test]
    fn space_is_a_part_of_spacetime() {
        let mut random = Random::new(805);
        for _ in 0..20 {
            let [a, b]: [Multivector<G3>; 2] = array::from_fn(|_| {
                blades::<G3>()
                    .into_iter()
                    .map(|blade| (blade, random.between(-1.0, 1.0)))
                    .collect()
            });
            let [x, y] = [a, b].map(Spacetime::from);
            assert_eq!(x, x.even());
            assert_close!(x * y, Spacetime::from(a * b));
            assert_close!(in_space(x), a);
        }
        let volume = Multivector::<G3>::unit_volume();
        assert_eq!(Spacetime::from(volume), Spacetime::unit_volume());
    }
}
