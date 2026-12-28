//! Planes, lines, points and motors of space as types of their own (Volume 4, Chapter
//! 2).
//!
//! The same objects as in [`pga3`](crate::pga3), without the coefficients that are
//! always zero:
//!
//! ```
//! use bladeworks::rigid::{Join, Meet, Motor, Plane, Point};
//! use bladeworks::space::Vector3;
//!
//! let floor = Plane::new(Vector3::E3, 0.0);
//! let plumb_line = Point::new(1.0, 2.0, 5.0).join(Point::new(1.0, 2.0, 4.0));
//! let foot = floor.meet(plumb_line);
//! assert_eq!(foot.position(), Some(Vector3::new(1.0, 2.0, 0.0)));
//!
//! let shift = Motor::translation(Vector3::E1);
//! assert_eq!(shift.apply(foot).position(), Some(Vector3::new(2.0, 2.0, 0.0)));
//! ```

use std::error::Error;
use std::fmt;
use std::ops::Mul;

use crate::algebra::{G3, Pga3};
use crate::approx::{Approx, largest};
use crate::multivector::Multivector;
use crate::pga3::embed;
use crate::plane::linear_space;
use crate::space::{Bivector3, Even3, Rotor3, Vector3};
use crate::subspace::volume_blade;
use crate::versor::Versor;

// ANCHOR: types
/// A plane, all points `x` with `normal · x + offset = 0`: the vector `n + d e0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plane {
    /// The vector `n`, perpendicular to the plane.
    pub normal: Vector3,
    /// The coefficient `d` of `e0`.
    pub offset: f64,
}

/// A line, or a sum of lines: the bivector `I₃ d + e0 ∧ m`, with `I₃ = e123`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Line {
    /// The vector `d` along the line.
    pub direction: Vector3,
    /// The vector `m`. For a line through the point `p` it is `p × d`.
    pub moment: Vector3,
}

/// A point, or a direction if the weight is zero:
/// `w e123 + x e032 + y e013 + z e021`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// The coefficient `w` of `e123`.
    pub weight: f64,
    /// The other three coefficients: the coordinates, times the weight.
    pub vector: Vector3,
}
// ANCHOR_END: types

linear_space!(Plane { normal, offset });
linear_space!(Line { direction, moment });
linear_space!(Point { weight, vector });

impl Plane {
    /// The plane `normal · x + offset = 0`.
    pub const fn new(normal: Vector3, offset: f64) -> Self {
        Self { normal, offset }
    }

    /// The plane through a point, perpendicular to a vector.
    pub fn through(point: Vector3, normal: Vector3) -> Self {
        Self::new(normal, -normal.dot(point))
    }

    /// The same plane with a normal vector of length 1. `None` for the plane at
    /// infinity.
    pub fn normalized(self) -> Option<Self> {
        let length = self.normal.length();
        (length > 0.0).then(|| self / length)
    }

    /// The number `π ∨ P`: for a plane of size 1 and a point of weight 1, the distance
    /// of the point, positive on the side to which the normal points.
    pub fn height(self, point: Point) -> f64 {
        self.normal.dot(point.vector) + self.offset * point.weight
    }
}

impl Line {
    /// The line through a point in a direction. The size is the length of `direction`.
    pub fn through(point: Vector3, direction: Vector3) -> Self {
        Self {
            direction,
            moment: point.cross(direction),
        }
    }

    // ANCHOR: line
    /// The number `L₁ ∨ L₂`: for unit lines, their distance times the sine of the
    /// angle.
    ///
    /// It is zero if the lines meet or are parallel.
    pub fn vee(self, rhs: Self) -> f64 {
        self.direction.dot(rhs.moment) + self.moment.dot(rhs.direction)
    }

    /// The slide per radian. It is zero for a line, and `None` for a line at infinity.
    pub fn pitch(self) -> Option<f64> {
        let square = self.direction.length_squared();
        (square > 0.0).then(|| self.direction.dot(self.moment) / square)
    }
    // ANCHOR_END: line

    /// The point of the line that is nearest to the origin, or `None` at infinity.
    pub fn foot(self) -> Option<Vector3> {
        let square = self.direction.length_squared();
        (square > 0.0).then(|| self.direction.cross(self.moment) / square)
    }

    /// The same line with size 1, or `None` for a line at infinity.
    pub fn normalized(self) -> Option<Self> {
        let length = self.direction.length();
        (length > 0.0).then(|| self / length)
    }

    /// The commutator product `½ (A B - B A)`.
    pub fn commutator(self, rhs: Self) -> Self {
        Self {
            direction: -self.direction.cross(rhs.direction),
            moment: -self.direction.cross(rhs.moment)
                - self.moment.cross(rhs.direction),
        }
    }
}

impl Point {
    /// The point with these coordinates.
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self {
            weight: 1.0,
            vector: Vector3::new(x, y, z),
        }
    }

    /// The point at infinity in a direction.
    pub const fn direction(vector: Vector3) -> Self {
        Self {
            weight: 0.0,
            vector,
        }
    }

    /// The coordinates, or `None` if the point is infinitely far away.
    pub fn position(self) -> Option<Vector3> {
        (self.weight != 0.0).then(|| self.vector / self.weight)
    }
}

impl From<Vector3> for Point {
    fn from(vector: Vector3) -> Self {
        Self {
            weight: 1.0,
            vector,
        }
    }
}

// ANCHOR: meet_join
/// The outer product, where it means "what these two have in common".
pub trait Meet<Rhs> {
    /// A plane and a plane give a line; a plane and a line give a point.
    type Output;

    /// The intersection `A ∧ B`.
    fn meet(self, rhs: Rhs) -> Self::Output;
}

/// The product `∨`, where it means "what contains these two".
pub trait Join<Rhs> {
    /// A point and a point give a line; a line and a point give a plane.
    type Output;

    /// The connection `A ∨ B`.
    fn join(self, rhs: Rhs) -> Self::Output;
}

impl Meet<Plane> for Plane {
    type Output = Line;

    fn meet(self, rhs: Plane) -> Line {
        Line {
            direction: self.normal.cross(rhs.normal),
            moment: rhs.normal * self.offset - self.normal * rhs.offset,
        }
    }
}

impl Meet<Line> for Plane {
    type Output = Point;

    fn meet(self, rhs: Line) -> Point {
        Point {
            weight: self.normal.dot(rhs.direction),
            vector: self.normal.cross(rhs.moment) - rhs.direction * self.offset,
        }
    }
}

impl Join<Point> for Point {
    type Output = Line;

    fn join(self, rhs: Point) -> Line {
        Line {
            direction: rhs.vector * self.weight - self.vector * rhs.weight,
            moment: self.vector.cross(rhs.vector),
        }
    }
}

impl Join<Point> for Line {
    type Output = Plane;

    fn join(self, rhs: Point) -> Plane {
        Plane {
            normal: self.moment * rhs.weight + self.direction.cross(rhs.vector),
            offset: -self.moment.dot(rhs.vector),
        }
    }
}
// ANCHOR_END: meet_join

// ANCHOR: motor
/// A rigid motion: the even element `q + p I` with `I = e0123`.
///
/// The fields are private: every constructor makes sure that `M M̃ = 1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motor {
    /// The part `q` without `e0`, a rotor of space.
    turn: Even3,
    /// The part `p`, in the coefficients of `I`.
    shift: Even3,
}

/// Composition: `(second * first)` moves by `first`, then by `second`.
///
/// `I` commutes with even elements and squares to zero, so three products remain of
/// four.
impl Mul for Motor {
    type Output = Self;

    fn mul(self, first: Self) -> Self {
        Self {
            turn: self.turn * first.turn,
            shift: self.turn * first.shift + self.shift * first.turn,
        }
    }
}
// ANCHOR_END: motor

// ANCHOR: constructors
impl Motor {
    /// The motion that does nothing.
    pub const IDENTITY: Self = Self {
        turn: Even3::ONE,
        shift: Even3 {
            scalar: 0.0,
            bivector: Bivector3::new(0.0, 0.0, 0.0),
        },
    };

    /// The translation `1 - ½ e0 t`.
    pub fn translation(by: Vector3) -> Self {
        Self {
            shift: Even3::from(by.plane() * 0.5),
            ..Self::IDENTITY
        }
    }

    /// The rotation by an angle around a line, or `None` if the line is at infinity.
    pub fn rotation(axis: Line, angle: f64) -> Option<Self> {
        Some(Self::exp(axis.normalized()? * angle))
    }

    /// The motion that turns with `rotor` about the origin, then shifts by `by`.
    pub fn from_parts(rotor: Rotor3, by: Vector3) -> Self {
        Self::translation(by) * Self::from(rotor)
    }

    /// The motion that undoes this one.
    pub fn inverse(self) -> Self {
        Self {
            turn: self.turn.reverse(),
            shift: self.shift.reverse(),
        }
    }

    /// The rotation part, as a rotor about the origin.
    pub fn rotor(self) -> Rotor3 {
        // The length is 1 already; the constructor repairs the last digit.
        Rotor3::normalize(self.turn).unwrap_or(Rotor3::IDENTITY)
    }

    /// The place to which the origin moves.
    pub fn origin(self) -> Vector3 {
        // M = (1 + ½ I₃t I) q, so p = ½ I₃t q.
        (self.shift * self.turn.reverse()).bivector.dual() * 2.0
    }

    /// The motor nearest to this one that is a motion, against accumulated rounding
    /// errors.
    pub fn renormalized(self) -> Self {
        let square = self.turn.length_squared();
        // The coefficient of `I` in M M̃.
        let mixed = 2.0
            * (self.turn.scalar * self.shift.scalar
                + self.turn.bivector.inner(self.shift.bivector));
        let scale = 1.0 / square.sqrt();
        Self {
            turn: self.turn * scale,
            shift: (self.shift - self.turn * (mixed / (2.0 * square))) * scale,
        }
    }

    /// How far `M M̃` is from 1, as the larger of its two errors.
    pub fn defect(self) -> f64 {
        let product =
            self.turn * self.shift.reverse() + self.shift * self.turn.reverse();
        let square = self.turn.length_squared();
        (square - 1.0).abs().max(product.scalar.abs())
    }
}
// ANCHOR_END: constructors

/// A rotation about the origin.
impl From<Rotor3> for Motor {
    fn from(rotor: Rotor3) -> Self {
        Self {
            turn: rotor.into(),
            ..Self::IDENTITY
        }
    }
}

// ANCHOR: movable
/// Everything that a rigid motion can move.
pub trait Movable {
    /// The image `M X M̃`.
    fn moved_by(self, motor: Motor) -> Self;
}

impl Motor {
    /// The image of a plane, a line, a point or another motor.
    pub fn apply<X: Movable>(self, element: X) -> X {
        element.moved_by(self)
    }
}

impl Movable for Point {
    fn moved_by(self, motor: Motor) -> Self {
        Self {
            weight: self.weight,
            vector: motor.rotate(self.vector) + motor.origin() * self.weight,
        }
    }
}

impl Movable for Line {
    fn moved_by(self, motor: Motor) -> Self {
        let direction = motor.rotate(self.direction);
        Self {
            direction,
            moment: motor.rotate(self.moment) + motor.origin().cross(direction),
        }
    }
}

impl Movable for Plane {
    fn moved_by(self, motor: Motor) -> Self {
        let normal = motor.rotate(self.normal);
        Self {
            normal,
            offset: self.offset - normal.dot(motor.origin()),
        }
    }
}

/// The same motion, described by somebody who has been moved along.
impl Movable for Motor {
    fn moved_by(self, motor: Motor) -> Self {
        motor * self * motor.inverse()
    }
}
// ANCHOR_END: movable

impl Motor {
    /// The rotation of a vector, without the shift.
    pub fn rotate(self, vector: Vector3) -> Vector3 {
        (self.turn * vector * self.turn.reverse()).vector
    }

    /// The image of a position, for the common case of a point with weight 1.
    pub fn place(self, position: Vector3) -> Vector3 {
        self.rotate(position) + self.origin()
    }
}

// ANCHOR: exp
impl Motor {
    /// The motion `e^(-Θ/2)`: for a unit line `L`, the exponent `(θ - s I) L` turns by
    /// the angle `θ` and slides by `s`.
    pub fn exp(screw: Line) -> Self {
        let (a, b) = (screw.direction, screw.moment);
        let angle = a.length();
        let Factors { cos, sine, rest } = Factors::of(angle);
        let slide = a.dot(b);
        Self {
            turn: Even3 {
                scalar: cos,
                bivector: (a * -sine).plane(),
            },
            shift: Even3 {
                scalar: 0.5 * slide * sine,
                bivector: (b * sine + a * (rest * slide)).plane(),
            },
        }
    }

    /// The screw `Θ` with `M = e^(-Θ/2)` and an angle between 0 and π.
    pub fn log(self) -> Line {
        // M and -M are the same motion: take the one with the shorter way.
        let sign = if self.turn.scalar < 0.0 { -1.0 } else { 1.0 };
        let (turn, shift) = (self.turn * sign, self.shift * sign);
        let angle = 2.0 * turn.bivector.area().atan2(turn.scalar);
        let Factors { sine, rest, .. } = Factors::of(angle);
        let direction = turn.bivector.dual() / -sine;
        let slide = 2.0 * shift.scalar / sine;
        Line {
            direction,
            moment: (shift.bivector.dual() - direction * (rest * slide)) / sine,
        }
    }

    /// The motion a fraction `t` of the way from `self` to `target`, along a screw.
    pub fn interpolate(self, target: Self, t: f64) -> Self {
        Self::exp((target * self.inverse()).log() * t) * self
    }
}

// ANCHOR: blend
impl Motor {
    /// A mean of several motions, with weights that add up to 1: their sum, scaled back
    /// to a motion.
    ///
    /// `None` if nothing is left of the sum. Good for motions that are close together.
    pub fn blend(motions: impl IntoIterator<Item = (f64, Self)>) -> Option<Self> {
        let mut motions = motions.into_iter();
        let (weight, first) = motions.next()?;
        let start = (first.turn * weight, first.shift * weight);
        let (turn, shift) = motions.fold(start, |(turn, shift), (weight, motion)| {
            // M and -M are the same motion. Take the one on the same side as the first.
            let (a, b) = (first.turn, motion.turn);
            let is_opposite = a.scalar * b.scalar + a.bivector.inner(b.bivector) < 0.0;
            let weight = if is_opposite { -weight } else { weight };
            (turn + motion.turn * weight, shift + motion.shift * weight)
        });
        let sum = Self { turn, shift };
        (turn.length_squared() > 1e-12).then(|| sum.renormalized())
    }
}
// ANCHOR_END: blend

/// The three functions of an angle `θ` in the exponential of a screw.
struct Factors {
    /// `cos(θ/2)`.
    cos: f64,
    /// `sin(θ/2) / θ`.
    sine: f64,
    /// `(½ cos(θ/2) - sin(θ/2) / θ) / θ²`.
    rest: f64,
}

impl Factors {
    fn of(angle: f64) -> Self {
        let (sin, cos) = (angle / 2.0).sin_cos();
        if angle < 1e-4 {
            // The first terms of the power series. The next ones are below 10⁻⁹ of
            // them.
            return Self {
                cos,
                sine: 0.5 - angle * angle / 48.0,
                rest: -1.0 / 24.0,
            };
        }
        let sine = sin / angle;
        Self {
            cos,
            sine,
            rest: (0.5 * cos - sine) / (angle * angle),
        }
    }
}
// ANCHOR_END: exp

// ANCHOR: engine
impl From<Plane> for Multivector<Pga3> {
    fn from(Plane { normal, offset }: Plane) -> Self {
        Self::plane(normal.x, normal.y, normal.z, offset)
    }
}

impl From<Line> for Multivector<Pga3> {
    fn from(Line { direction, moment }: Line) -> Self {
        let moment = embed(Multivector::from(moment));
        embed(Multivector::from(direction.plane())) + Self::basis(0) * moment
    }
}

impl From<Point> for Multivector<Pga3> {
    fn from(Point { weight, vector }: Point) -> Self {
        Self::point([0.0; 3]) * weight + Self::direction(vector)
    }
}

impl From<Motor> for Versor<Pga3> {
    fn from(Motor { turn, shift }: Motor) -> Self {
        let [turn, shift] =
            [turn, shift].map(|part| embed(Multivector::<G3>::from(part)));
        Self::from_checked(turn + shift * Multivector::unit_volume())
    }
}
// ANCHOR_END: engine

/// The error for a versor that contains a mirror, and so is not a motor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContainsMirror;

impl fmt::Display for ContainsMirror {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a versor with an odd number of mirrors is not a motor")
    }
}

impl Error for ContainsMirror {}

impl TryFrom<Versor<Pga3>> for Motor {
    type Error = ContainsMirror;

    fn try_from(versor: Versor<Pga3>) -> Result<Self, ContainsMirror> {
        if versor.is_odd() {
            return Err(ContainsMirror);
        }
        let element = Multivector::from(versor);
        // Read off the coefficients of `1`, `e23`, `e31`, `e12` in both parts.
        let part = |element: Multivector<Pga3>| {
            let bit = |bits| element[crate::Blade::from_bits(bits)];
            Even3 {
                scalar: bit(0),
                bivector: Bivector3::new(bit(0b1100), -bit(0b1010), bit(0b0110)),
            }
        };
        let volume = volume_blade::<Pga3>();
        // The coefficients of `I b` are those of `b`, moved to the complement.
        let shift = |bits: u32, sign: f64| {
            let blade = volume.symmetric_difference(crate::Blade::from_bits(bits));
            sign * element[blade]
        };
        Ok(Self {
            turn: part(element),
            shift: Even3 {
                scalar: shift(0, 1.0),
                bivector: Bivector3::new(
                    shift(0b1100, -1.0),
                    shift(0b1010, -1.0),
                    shift(0b0110, -1.0),
                ),
            },
        })
    }
}

impl fmt::Display for Plane {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Multivector::from(*self).fmt(f)
    }
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Multivector::from(*self).fmt(f)
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Multivector::from(*self).fmt(f)
    }
}

impl fmt::Display for Motor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Versor::from(*self).fmt(f)
    }
}

/// Compares the motions: `M` and `-M` count as equal.
impl Approx for Motor {
    fn deviation(&self, other: &Self) -> f64 {
        let distance = |sign: f64| {
            largest([
                self.turn.deviation(&(other.turn * sign)),
                self.shift.deviation(&(other.shift * sign)),
            ])
        };
        distance(1.0).min(distance(-1.0))
    }
}

impl Motor {
    /// The motion as three rows of a matrix: the turned basis vectors and the new
    /// origin.
    pub fn to_matrix(self) -> [[f64; 4]; 3] {
        let [a, b, c] = [Vector3::E1, Vector3::E2, Vector3::E3].map(|e| self.rotate(e));
        let t = self.origin();
        [
            [a.x, b.x, c.x, t.x],
            [a.y, b.y, c.y, t.y],
            [a.z, b.z, c.z, t.z],
        ]
    }

    /// The eight coefficients of `1, e23, e31, e12` and of `I` times these.
    pub fn coefficients(self) -> [f64; 8] {
        let part = |even: Even3| {
            let Bivector3 { yz, zx, xy } = even.bivector;
            [even.scalar, yz, zx, xy]
        };
        let ([a, b, c, d], [e, f, g, h]) = (part(self.turn), part(self.shift));
        [a, b, c, d, e, f, g, h]
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::{FRAC_PI_2, PI, TAU};

    use super::*;
    use crate::assert_close;
    use crate::random::Random;

    type M = Multivector<Pga3>;

    fn plane(random: &mut Random) -> Plane {
        Plane::new(random.vector3(), random.between(-5.0, 5.0))
    }

    fn line(random: &mut Random) -> Line {
        Line::through(random.vector3(), random.vector3())
    }

    fn point(random: &mut Random) -> Point {
        Point {
            weight: random.between(0.5, 2.0),
            vector: random.vector3(),
        }
    }

    fn motor(random: &mut Random) -> Motor {
        let rotor = Rotor3::exp(random.vector3().plane() * 0.3);
        Motor::from_parts(rotor, random.vector3())
    }

    // ANCHOR: against_engine
    #[test]
    fn meet_and_join_agree_with_the_engine() {
        let mut random = Random::new(42);
        for _ in 0..200 {
            let (a, b) = (plane(&mut random), plane(&mut random));
            let (p, q) = (point(&mut random), point(&mut random));
            let (l, k) = (line(&mut random), line(&mut random));
            assert_close!(M::from(a.meet(b)), M::from(a).wedge(b.into()));
            assert_close!(M::from(a.meet(l)), M::from(a).wedge(l.into()));
            assert_close!(M::from(p.join(q)), M::from(p).vee(q.into()));
            assert_close!(M::from(l.join(p)), M::from(l).vee(p.into()));
            assert_close!(l.vee(k), M::from(l).vee(k.into()).scalar());
            assert_close!(a.height(p), M::from(a).vee(p.into()).scalar());
            let commutator = M::from(l).bracket(k.into()) * 0.5;
            assert_close!(M::from(l.commutator(k)), commutator);
        }
    }

    #[test]
    fn motions_agree_with_the_engine() {
        let mut random = Random::new(43);
        for _ in 0..200 {
            let (m, n) = (motor(&mut random), motor(&mut random));
            let versor = Versor::from(m);
            assert_close!(Versor::from(m * n), versor * Versor::from(n));
            let (a, l, p) = (plane(&mut random), line(&mut random), point(&mut random));
            assert_close!(M::from(m.apply(a)), versor.apply(a.into()));
            assert_close!(M::from(m.apply(l)), versor.apply(l.into()));
            assert_close!(M::from(m.apply(p)), versor.apply(p.into()));
            assert_close!(m.apply(n), m * n * m.inverse());
        }
    }
    // ANCHOR_END: against_engine

    #[test]
    fn exponential_and_logarithm_agree_with_the_engine() {
        let mut random = Random::new(44);
        for size in [1.0, 0.1, 1e-3, 1e-5, 1e-9, 0.0] {
            for _ in 0..50 {
                let screw = Line {
                    direction: random.vector3() * (0.17 * size),
                    moment: random.vector3(),
                };
                let motor = Motor::exp(screw);
                assert_close!(Versor::from(motor), Versor::exp(screw.into()));
                assert_close!(motor.log(), screw);
                assert!(motor.defect() < 1e-14);
            }
        }
    }

    #[test]
    fn the_logarithm_takes_the_short_way() {
        let axis = Line::through(Vector3::new(1.0, 2.0, 0.0), Vector3::E3);
        let turn = Motor::rotation(axis, 1.5 * PI).expect("not at infinity");
        assert_close!(turn.log(), axis * -FRAC_PI_2);
        let full = Motor::rotation(axis, TAU).expect("not at infinity");
        assert_close!(full, Motor::IDENTITY);
        assert_close!(full.log(), Line::default());
        assert!(Motor::rotation(Line::default(), 1.0).is_none());
    }

    #[test]
    fn versors_come_back() {
        let mut random = Random::new(45);
        let m = motor(&mut random);
        assert_close!(Motor::try_from(Versor::from(m)).expect("even"), m);
        let mirror = Versor::mirror(M::plane(1.0, 0.0, 0.0, 2.0)).expect("a plane");
        assert_eq!(Motor::try_from(mirror), Err(ContainsMirror));
        for (row, expected) in m.to_matrix().iter().zip(Versor::from(m).to_matrix()) {
            for (x, y) in row.iter().zip(expected) {
                assert_close!(*x, y);
            }
        }
    }

    #[test]
    fn a_disturbed_motor_can_be_repaired() {
        let mut random = Random::new(46);
        let mut m = motor(&mut random);
        m.turn = m.turn * 1.01;
        m.shift += Even3::from(random.vector3().plane() * 0.01);
        assert!(m.defect() > 1e-3);
        assert!(m.renormalized().defect() < 1e-14);
        let element = Multivector::from(Versor::from(m));
        let expected = Versor::normalize(element).expect("not zero");
        assert_close!(Versor::from(m.renormalized()), expected);
    }

    #[test]
    fn lines_know_their_feet_and_pitch() {
        let line = Line::through(Vector3::new(1.0, 2.0, 7.0), Vector3::E3 * 2.0);
        assert_eq!(line.foot(), Some(Vector3::new(1.0, 2.0, 0.0)));
        assert_eq!(line.pitch(), Some(0.0));
        let slide = Line {
            direction: Vector3::default(),
            moment: Vector3::E3 * 0.25,
        };
        assert_eq!((line / 2.0 + slide).pitch(), Some(0.25));
        assert_eq!(slide.pitch(), None);
    }

    #[test]
    fn a_plane_contains_the_point_it_goes_through() {
        let plane = Plane::through(Vector3::new(0.0, 0.0, 2.0), Vector3::E3 * 3.0);
        assert_close!(plane.height(Vector3::new(4.0, 5.0, 2.0).into()), 0.0);
        let plane = plane.normalized().expect("a finite plane");
        assert_close!(plane.height(Vector3::new(0.0, 0.0, 5.0).into()), 3.0);
    }
}
