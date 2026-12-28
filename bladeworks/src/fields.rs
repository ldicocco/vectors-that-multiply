//! Electric and magnetic fields (Volume 3, Chapters 4 to 6).

use std::f64::consts::{PI, TAU};
use std::iter::successors;

use crate::algebra::G3;
use crate::blade::Blade;
use crate::mechanics::rk4_step;
use crate::multivector::Multivector;
use crate::space::{Trivector3, Vector3};

/// An electric or magnetic field, or a sum of both: a vector `E` plus an area `IB`.
pub type Field = Multivector<G3>;

// ANCHOR: split
/// The field `E + IB` of an electric vector and a magnetic vector.
pub fn join(electric: Vector3, magnetic: Vector3) -> Field {
    Field::from(electric) + magnetic.plane().into()
}

/// The two vectors of a field `E + IB`.
pub fn split(field: Field) -> [Vector3; 2] {
    let vector = |x: Field| [0, 1, 2].map(|i| x[Blade::vector(i)]).into();
    let volume = Field::from(Trivector3 { xyz: 1.0 });
    [vector(field), vector(field * -volume)]
}
// ANCHOR_END: split

// ANCHOR: source
/// A small piece of a source of the field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    /// Where it is.
    pub place: Vector3,
    /// The number `q` for a charge, the vector `-i dl` for a piece of a wire.
    pub strength: Field,
}

impl Source {
    /// A charge at rest.
    pub fn charge(q: f64, place: Vector3) -> Self {
        let strength = q.into();
        Self { place, strength }
    }

    /// A short, straight piece of a wire with the current `i`.
    pub fn wire(i: f64, from: Vector3, to: Vector3) -> Self {
        Self {
            place: (from + to) / 2.0,
            strength: ((from - to) * i).into(),
        }
    }
}
// ANCHOR_END: source

// ANCHOR: static_field
/// The field of sources that do not change: the solution of `∇F = S`.
///
/// Around a source `S` it is `r S / 4π|r|³`, for charges and for currents.
pub fn static_field(sources: &[Source], at: Vector3) -> Field {
    sources
        .iter()
        .map(|source| {
            let r = at - source.place;
            Field::from(r / (4.0 * PI * r.length().powi(3))) * source.strength
        })
        .sum()
}
// ANCHOR_END: static_field

// ANCHOR: ring
/// A round wire with the current `i`, cut into `pieces`.
///
/// The current turns from the direction `a` toward `b`. Both are as long as the radius
/// and perpendicular to each other.
pub fn ring(i: f64, center: Vector3, [a, b]: [Vector3; 2], pieces: u32) -> Vec<Source> {
    let corner = |k: u32| {
        let angle = TAU * f64::from(k % pieces) / f64::from(pieces);
        center + a * angle.cos() + b * angle.sin()
    };
    (0..pieces)
        .map(|k| Source::wire(i, corner(k), corner(k + 1)))
        .collect()
}
// ANCHOR_END: ring

// ANCHOR: line
/// The points of a field line, from `start` on, at equal distances.
///
/// The iterator never ends. Where the field is zero, it repeats the point.
pub fn field_line(
    field: impl Fn(Vector3) -> Vector3,
    start: Vector3,
    step: f64,
) -> impl Iterator<Item = Vector3> {
    // Where the field is zero, it has no direction, and the line goes nowhere.
    let direction = move |x| field(x).normalized().unwrap_or_default();
    successors(Some(start), move |&x| Some(rk4_step(x, step, &direction)))
}
// ANCHOR_END: line

// ANCHOR: energy
/// The energy of a field per volume, and the vector of its flow: `½ F F̃`.
pub fn energy(field: Field) -> (f64, Vector3) {
    let product = field * field.reverse() * 0.5;
    let [flow, _] = split(product);
    (product.scalar(), flow)
}
// ANCHOR_END: energy

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::random::Random;
    use crate::space::Bivector3;

    #[test]
    fn a_field_can_be_taken_apart() {
        let mut random = Random::new(309);
        let (e, b) = (random.vector3(), random.vector3());
        let [electric, magnetic] = split(join(e, b));
        assert_close!(electric, e);
        assert_close!(magnetic, b);
        let up = join(Vector3::E1, Vector3::E3);
        assert_eq!(up.to_string(), "e1 + e12");
    }

    #[test]
    fn the_product_contains_energy_and_flow() {
        let mut random = Random::new(311);
        let (e, b) = (random.vector3(), random.vector3());
        let (density, flow) = energy(join(e, b));
        assert_close!(density, (e.dot(e) + b.dot(b)) / 2.0);
        assert_close!(flow, e.cross(b));
    }

    #[test]
    fn a_charge_has_the_field_of_coulomb() {
        let place = Vector3::new(1.0, 2.0, 3.0);
        let charge = [Source::charge(4.0 * PI, place)];
        let field = static_field(&charge, place + Vector3::E2 * 2.0);
        assert_close!(field, Field::from(Vector3::E2 / 4.0));
    }

    #[test]
    fn a_long_wire_has_an_area_that_contains_the_wire() {
        // A current along e3, seen from e1: the field points along e2 (right hand).
        let step = 0.02;
        let wire: Vec<Source> = (-20_000..20_000)
            .map(|k| Vector3::E3 * (f64::from(k) * step))
            .map(|from| Source::wire(3.0, from, from + Vector3::E3 * step))
            .collect();
        let field = static_field(&wire, Vector3::E1 * 0.5);
        let expected = Bivector3::E31 * (3.0 / (TAU * 0.5));
        assert!((field - expected.into()).norm_squared() < 1e-6, "{field}");
    }

    #[test]
    fn on_the_axis_of_a_ring_there_is_a_formula() {
        let axes = [Vector3::E1 * 2.0, Vector3::E2 * 2.0];
        let ring = ring(1.5, Vector3::default(), axes, 400);
        for z in [0.0_f64, 1.0, 3.0] {
            let field = static_field(&ring, Vector3::E3 * z);
            let size = 1.5 * 4.0 / (2.0 * (4.0 + z * z).powf(1.5));
            let expected = Field::from(Bivector3::E12 * size);
            assert!((field - expected).norm_squared() < 1e-8, "{field}");
        }
    }

    #[test]
    fn a_line_of_a_turning_field_is_a_circle() {
        let turning = |x: Vector3| x.contract(Bivector3::E12);
        let mut line = field_line(turning, Vector3::E1 * 2.0, TAU / 200.0);
        let end = line.nth(400).unwrap_or_default();
        assert!((end - Vector3::E1 * 2.0).length() < 1e-7, "{end}");
    }

    #[test]
    fn a_closed_wire_has_no_number_in_its_field() {
        let mut random = Random::new(310);
        let axes = [Vector3::E1, Vector3::E2 * 2.0];
        let ring = ring(1.0, Vector3::E3, axes, 2000);
        for _ in 0..10 {
            let at = random.vector3() + Vector3::E1 * 20.0;
            let field = static_field(&ring, at);
            assert!(field.scalar().abs() < 1e-9);
            assert_close!(field.grade(0) + field.grade(2), field);
        }
    }
}
