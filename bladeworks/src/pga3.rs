//! Planes, lines, points and rigid motions of space (Volume 1, Chapter 18).
//!
//! A motion is an even [`Versor<Pga3>`](Versor), called a *motor*:
//!
//! ```
//! use bladeworks::algebra::Pga3;
//! use bladeworks::{Multivector, Versor};
//!
//! let lift = Versor::<Pga3>::translation([0.0, 0.0, 2.0]);
//! let point = Multivector::<Pga3>::point([1.0, 0.0, 0.0]);
//! assert_eq!(lift.apply(point).position(), Some([1.0, 0.0, 2.0]));
//! ```

use crate::algebra::{G3, Pga3};
use crate::blade::Blade;
use crate::linear::LinearMap;
use crate::multivector::Multivector;
use crate::scalar::{Real, Scalar};
use crate::space::Rotor3;
use crate::versor::Versor;

// ANCHOR: elements
/// Planes and points of projective space.
impl<T: Scalar> Multivector<Pga3, T> {
    /// The plane `a x + b y + c z + d = 0`, as the vector `a e1 + b e2 + c e3 + d e0`.
    pub fn plane(a: T, b: T, c: T, d: T) -> Self {
        let [e0, e1, e2, e3] = [0, 1, 2, 3].map(Self::basis);
        e1 * a + e2 * b + e3 * c + e0 * d
    }

    /// The point with these coordinates, `e123 + x e032 + y e013 + z e021`.
    pub fn point(position: impl Into<[T; 3]>) -> Self {
        let [_, e1, e2, e3] = [0, 1, 2, 3].map(Self::basis);
        e1 * e2 * e3 + Self::direction(position)
    }

    /// The point at infinity in a direction, `x e032 + y e013 + z e021`.
    pub fn direction(direction: impl Into<[T; 3]>) -> Self {
        let [e0, e1, e2, e3] = [0, 1, 2, 3].map(Self::basis);
        let [x, y, z] = direction.into();
        e0 * (e3 * e2 * x + e1 * e3 * y + e2 * e1 * z)
    }
}

impl<T: Real> Multivector<Pga3, T> {
    /// The coordinates of a point, or `None` if it is infinitely far away.
    pub fn position(self) -> Option<[T; 3]> {
        // The complement of a point is `-(w e0 + x e1 + y e2 + z e3)`.
        let vector = self.complement();
        let [w, x, y, z] = [0, 1, 2, 3].map(|i| vector[Blade::vector(i)]);
        (w != T::ZERO).then(|| [x / w, y / w, z / w])
    }
}
// ANCHOR_END: elements

// ANCHOR: motors
impl Versor<Pga3> {
    /// The rotation by an angle around a line, or `None` if the line is at infinity.
    ///
    /// Seen from the end of the line, a positive angle turns counterclockwise.
    pub fn rotation(axis: Multivector<Pga3>, angle: f64) -> Option<Self> {
        Some(Self::exp(axis.normalized()? * angle))
    }

    /// The translation by a vector.
    pub fn translation(by: impl Into<[f64; 3]>) -> Self {
        let [e0, e1, e2, e3] = [0, 1, 2, 3].map(Multivector::basis);
        let [x, y, z] = by.into();
        Self::exp(e0 * (e1 * x + e2 * y + e3 * z))
    }
}

/// A rotation around the origin.
impl From<Rotor3> for Versor<Pga3> {
    fn from(rotor: Rotor3) -> Self {
        let rotor = Multivector::<G3>::from(Versor::<G3>::from(rotor));
        Self::from_checked(embed(rotor))
    }
}

/// The same element in the larger algebra, whose first basis vector is new.
pub(crate) fn embed(element: Multivector<G3>) -> Multivector<Pga3> {
    let terms = element.terms();
    terms
        .map(|(b, x)| (Blade::from_bits(b.bits() << 1), x))
        .collect()
}
// ANCHOR_END: motors

/// The blade `e0123`.
const VOLUME: Blade = Blade::from_bits(0b1111);

// ANCHOR: log
impl Versor<Pga3> {
    /// The bivector `Θ` with `M = e^(-Θ/2)`, or `None` for an odd number of mirrors.
    ///
    /// Of the two motors `M` and `-M`, the one with the smaller angle is taken.
    pub fn log(self) -> Option<Multivector<Pga3>> {
        if self.is_odd() {
            return None;
        }
        let motor = Multivector::from(self);
        let motor = if motor.scalar() < 0.0 { -motor } else { motor };
        let bivector = motor.grade(2);
        let (cos, sin) = (motor.scalar(), bivector.norm());
        // For small angles the factor tends to 2, and the rest vanishes.
        if sin < 1e-8 {
            return Some(bivector * -2.0);
        }
        let angle = 2.0 * sin.atan2(cos);
        let along = motor[VOLUME] * (angle * cos / sin - 2.0) / (sin * sin);
        let factor = Multivector::from(angle / sin) + Multivector::term(VOLUME, along);
        Some(-(factor * bivector))
    }

    /// The motion a fraction `t` of the way from `self` to `target`, along a screw.
    ///
    /// `None` if one of the two contains a mirror and the other does not.
    pub fn interpolate(self, target: Self, t: f64) -> Option<Self> {
        let step = (target * self.inverse()).log()?;
        Some(Self::exp(step * t) * self)
    }
}
// ANCHOR_END: log

// ANCHOR: screw
/// A turn around a line, combined with a slide along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screw {
    /// The axis, a line of size 1.
    pub axis: Multivector<Pga3>,
    /// The angle of the turn, in radians.
    pub angle: f64,
    /// The distance of the slide, positive in the direction of the axis.
    pub slide: f64,
}

/// The motion `e^(-Θ/2)` with `Θ = (angle - slide I) axis`.
impl From<Screw> for Versor<Pga3> {
    fn from(Screw { axis, angle, slide }: Screw) -> Self {
        let amount = Multivector::from(angle) + Multivector::term(VOLUME, -slide);
        Self::exp(amount * axis)
    }
}

impl Screw {
    /// The theorem of Chasles: the screw that does the same as a motion.
    ///
    /// `None` if the motion does not turn, because then it has no particular axis, or
    /// if it contains a mirror.
    pub fn of(motion: Versor<Pga3>) -> Option<Self> {
        let turn = motion.log()?;
        let angle = turn.norm();
        if angle < 1e-8 {
            return None;
        }
        // Θ² = -(angle - slide I)² = -angle² + 2 angle slide I.
        let slide = (turn * turn)[VOLUME] / (2.0 * angle);
        // Divide Θ by `angle - slide I`.
        let inverse = Multivector::from(1.0) + Multivector::term(VOLUME, slide / angle);
        Some(Self {
            axis: inverse * turn * (1.0 / angle),
            angle,
            slide,
        })
    }
}
// ANCHOR_END: screw

// ANCHOR: matrix
impl Versor<Pga3> {
    /// The motion as three rows of a matrix: the turned basis vectors and the new
    /// origin.
    pub fn to_matrix(self) -> [[f64; 4]; 3] {
        type M = Multivector<Pga3>;
        let columns = [
            M::direction([1.0, 0.0, 0.0]),
            M::direction([0.0, 1.0, 0.0]),
            M::direction([0.0, 0.0, 1.0]),
            M::point([0.0, 0.0, 0.0]),
        ]
        .map(|element| self.apply(element).complement());
        // The weight of the moved origin, which is negative for a mirror.
        let weight = columns[3][Blade::vector(0)];
        [1, 2, 3].map(|row| columns.map(|c| c[Blade::vector(row)] / weight))
    }

    /// The versor that does the same as a matrix, or `None` if it is not a rigid
    /// motion.
    ///
    /// A matrix that contains a mirror gives an odd versor.
    pub fn from_matrix(rows: [[f64; 4]; 3]) -> Option<Self> {
        let [e1, e2, e3] = [0, 1, 2].map(Multivector::<G3>::basis);
        let map = LinearMap::from_fn(|v: Multivector<G3>| {
            let [x, y, z] = [e1, e2, e3].map(|e| v.scalar_product(e));
            let [a, b, c] = rows.map(|r| r[0] * x + r[1] * y + r[2] * z);
            e1 * a + e2 * b + e3 * c
        });
        let turn = Multivector::from(Versor::<G3>::from_map(&map)?);
        let shift = Self::translation(rows.map(|row| row[3]));
        Some(shift * Self::from_checked(embed(turn)))
    }
}
// ANCHOR_END: matrix

// ANCHOR: normalize
impl Versor<Pga3> {
    /// The motor nearest to an even element, to repair accumulated rounding errors.
    ///
    /// `None` if there is nothing to repair, because the element has the size zero.
    pub fn normalize(element: Multivector<Pga3>) -> Option<Self> {
        let element = element.even();
        // M M̃ = a + b I should be 1. Divide by its square root.
        let square = element * element.reverse();
        let (a, b) = (square.scalar(), square[VOLUME]);
        (a > 1e-24).then(|| {
            let correction =
                Multivector::from(1.0) + Multivector::term(VOLUME, -b / (2.0 * a));
            Self::from_checked(correction * element * (1.0 / a.sqrt()))
        })
    }
}
// ANCHOR_END: normalize

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;
    use crate::space::Vector3;
    use crate::{Approx, assert_close};
    use std::f64::consts::PI;

    type M = Multivector<Pga3>;
    type Whole = Multivector<Pga3, i64>;

    fn axis(random: &mut Random) -> M {
        let line = M::point(random.vector3() / 5.0).vee(M::direction(random.vector3()));
        line.normalized().expect("a line")
    }

    fn motor(random: &mut Random) -> Versor<Pga3> {
        Versor::from(Screw {
            axis: axis(random),
            angle: random.between(-3.0, 3.0),
            slide: random.between(-3.0, 3.0),
        })
    }

    #[test]
    fn a_plane_and_a_point_multiply_to_the_equation_of_the_plane() {
        let mut random = Random::new(81);
        for _ in 0..100 {
            let [a, b, c, d, x, y] = std::array::from_fn(|_| random.digit());
            let z = random.digit();
            let (plane, point) = (Whole::plane(a, b, c, d), Whole::point([x, y, z]));
            let value = a * x + b * y + c * z + d;
            assert_eq!(plane.wedge(point), Whole::unit_volume() * value);
            assert_eq!(plane.vee(point), Whole::from(value));
            assert_eq!(point * point, Whole::from(-1));
        }
    }

    #[test]
    fn joins_have_the_expected_directions() {
        let mut random = Random::new(82);
        let i = M::basis(1) * M::basis(2) * M::basis(3);
        for _ in 0..100 {
            let [p, q, r, x] = std::array::from_fn(|_| random.vector3());
            let vector = |v: Vector3| embed(v.into());
            // From p to q: the plane across the line, and its moment.
            let line = M::point(p).vee(M::point(q));
            let expected = i * vector(q - p) + M::basis(0) * vector(p.cross(q));
            assert_close!(line, expected);
            // Counterclockwise corners: the normal points to the viewer.
            let plane = line.vee(M::point(r));
            let normal = (q - p).cross(r - p);
            assert_close!(plane, vector(normal) - M::basis(0) * normal.dot(p));
            assert!((plane.vee(M::point(x)).scalar() - normal.dot(x - p)).abs() < 1e-8);
        }
    }

    #[test]
    fn three_planes_meet_in_a_point_and_projections_are_perpendicular() {
        let mut random = Random::new(83);
        for _ in 0..100 {
            let [p, q, r, x] = std::array::from_fn(|_| random.vector3());
            let [p, q, r, x] = [p, q, r, x].map(M::point);
            let origin = M::point([0.0; 3]);
            let planes = [p.vee(q).vee(origin), q.vee(r).vee(origin), r.vee(p).vee(x)];
            let meet = planes[0].wedge(planes[1]).wedge(planes[2]);
            for plane in planes {
                let miss = plane.vee(meet).scalar() / (plane.norm() * meet.norm());
                assert_close!(miss, 0.0);
            }
            let line = p.vee(q);
            let foot = x.onto(line).expect("a line");
            let step = Vector3::from(foot.position().expect("finite"))
                - Vector3::from(x.position().expect("finite"));
            let along = Vector3::from(q.position().expect("finite"))
                - Vector3::from(p.position().expect("finite"));
            assert_close!(step.dot(along), 0.0);
            assert_close!(foot.vee(line).norm() / line.norm(), 0.0);
        }
    }

    #[test]
    fn motors_agree_with_rotors_and_vectors() {
        let mut random = Random::new(84);
        for _ in 0..100 {
            let [by, x, p] = std::array::from_fn(|_| random.vector3());
            let turn = random.vector3().plane() / 8.0;
            let rotor = Rotor3::exp(turn);
            let motor = Versor::<Pga3>::translation(by) * Versor::from(rotor);
            let moved = |m: Versor<Pga3>, x: Vector3| {
                m.apply(M::point(x)).position().map(Vector3::from)
            };
            assert_close!(moved(motor, x), Some(rotor.rotate(x) + by));
            // Around a line through p with the normal of the plane as its direction.
            let axis = M::point(p).vee(M::direction(turn.dual()));
            let around = Versor::<Pga3>::rotation(axis, turn.area()).expect("a line");
            assert_close!(moved(around, x), Some(rotor.rotate(x - p) + p));
        }
        let at_infinity = M::basis(0) * M::basis(1);
        assert_eq!(Versor::<Pga3>::rotation(at_infinity, 1.0), None);
    }

    #[test]
    fn exp_and_log_are_inverse() {
        let mut random = Random::new(85);
        let sizes = [1.0, 1e-3, 1e-7, 1e-8, 1e-9, 1e-12];
        for size in sizes.into_iter().cycle().take(600) {
            let axis = axis(&mut random);
            let angle = random.between(0.0, 3.1) * size;
            let slide = random.between(-3.0, 3.0);
            let screw = Screw { axis, angle, slide };
            let amount = Multivector::from(angle) + Multivector::term(VOLUME, -slide);
            let turn = amount * axis;
            assert_close!(Versor::from(screw).log(), Some(turn));
        }
        let shift = M::basis(0) * (M::basis(1) * 3.0 - M::basis(3));
        assert_close!(Versor::exp(shift).log(), Some(shift));
        let mirror = Versor::mirror(M::basis(1)).expect("not null");
        assert_eq!(mirror.log(), None);
    }

    #[test]
    fn every_motor_is_a_screw() {
        let mut random = Random::new(86);
        for _ in 0..200 {
            let motor = motor(&mut random) * motor(&mut random);
            let screw = Screw::of(motor).expect("it turns");
            assert!((0.0..=PI).contains(&screw.angle));
            // The axis is a line, not a sum of lines, and the motion keeps it.
            assert_close!(screw.axis * screw.axis, M::from(-1.0));
            assert_close!(motor.apply(screw.axis), screw.axis);
            let again = Multivector::from(Versor::from(screw));
            let motor = Multivector::from(motor);
            assert!(again.is_close(&motor) || again.is_close(&-motor));
        }
        assert_eq!(
            Screw::of(Versor::<Pga3>::translation([1.0, 2.0, 3.0])),
            None
        );
    }

    #[test]
    fn matrices_and_motors_describe_the_same_motion() {
        let mut random = Random::new(87);
        for odd in [false, true].into_iter().cycle().take(100) {
            let mut motion = motor(&mut random);
            if odd {
                let plane = M::plane(1.0, random.between(-1.0, 1.0), 0.5, 3.0);
                motion = motion * Versor::mirror(plane).expect("not null");
            }
            let x = random.vector3();
            let rows = motion.to_matrix();
            let by_matrix = rows.map(|[a, b, c, d]| a * x.x + b * x.y + c * x.z + d);
            let moved = motion.apply(M::point(x)).position().map(Vector3::from);
            assert_close!(moved, Some(Vector3::from(by_matrix)));
            let back = Versor::from_matrix(rows).expect("a rigid motion");
            assert_eq!(back.is_odd(), odd);
            let again = back.apply(M::point(x)).position().map(Vector3::from);
            assert_close!(again, moved);
        }
        let mut rows = Versor::<Pga3>::identity().to_matrix();
        rows[0][0] = 1.01;
        assert_eq!(Versor::from_matrix(rows), None);
    }

    #[test]
    fn normalizing_repairs_a_motor() {
        let mut random = Random::new(88);
        for _ in 0..100 {
            let exact = Multivector::from(motor(&mut random));
            let noisy = exact.map(|b, x| {
                let even = b.grade() % 2 == 0;
                if even { x + random_noise(b, x) } else { x }
            });
            let repaired =
                Multivector::from(Versor::normalize(noisy).expect("not zero"));
            assert_close!(repaired * repaired.reverse(), M::from(1.0));
            assert!(repaired.deviation(&exact) < 1e-3);
            assert_close!(Versor::normalize(exact * 3.0).map(M::from), Some(exact));
        }
        assert_eq!(Versor::normalize(M::basis(1)), None);
    }

    /// A small error that depends on its arguments only.
    fn random_noise(blade: Blade, x: f64) -> f64 {
        1e-5 * (x * 1e3 + f64::from(blade.bits())).sin()
    }

    #[test]
    fn interpolation_follows_the_screw() {
        let mut random = Random::new(89);
        let (start, end) = (motor(&mut random), motor(&mut random));
        assert_close!(start.interpolate(end, 0.0), Some(start));
        let half = start.interpolate(end, 0.5).expect("both are motors");
        // Two halves make the whole, up to the sign of the motor.
        let step = half * start.inverse();
        let x = random.vector3();
        let there =
            |m: Versor<Pga3>| m.apply(M::point(x)).position().map(Vector3::from);
        assert_close!(there(step * half), there(end));
    }
}
