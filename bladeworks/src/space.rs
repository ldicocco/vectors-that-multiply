//! The geometric algebra of space, written by hand (Volume 1, Chapters 7–9).

use std::fmt;
use std::ops::Mul;

use crate::approx::Approx;
use crate::display::write_terms;
use crate::plane::linear_space;

// ANCHOR: types
/// A vector of space, `x e1 + y e2 + z e3`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector3 {
    /// The component along `e1`.
    pub x: f64,
    /// The component along `e2`.
    pub y: f64,
    /// The component along `e3`.
    pub z: f64,
}

/// An oriented area in space, `yz e23 + zx e31 + xy e12`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bivector3 {
    /// The area seen in the plane of `e2` and `e3`.
    pub yz: f64,
    /// The area seen in the plane of `e3` and `e1`.
    pub zx: f64,
    /// The area seen in the plane of `e1` and `e2`.
    pub xy: f64,
}

/// An oriented volume, `xyz e123`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trivector3 {
    /// The signed volume: positive for a right-handed box.
    pub xyz: f64,
}
// ANCHOR_END: types

// ANCHOR: linear
linear_space!(Vector3 { x, y, z });
linear_space!(Bivector3 { yz, zx, xy });
linear_space!(Trivector3 { xyz });
// ANCHOR_END: linear

impl Vector3 {
    /// The first basis vector.
    pub const E1: Self = Self::new(1.0, 0.0, 0.0);
    /// The second basis vector.
    pub const E2: Self = Self::new(0.0, 1.0, 0.0);
    /// The third basis vector.
    pub const E3: Self = Self::new(0.0, 0.0, 1.0);

    /// The vector `x e1 + y e2 + z e3`.
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// The dot product.
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    /// The square of the length.
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }

    /// The length.
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    /// The vector of length 1 in the same direction, or `None` for the zero vector.
    pub fn normalized(self) -> Option<Self> {
        let length = self.length();
        (length > 0.0).then(|| self / length)
    }

    /// The vector `a⁻¹ = a / a²`, or `None` for the zero vector.
    pub fn inverse(self) -> Option<Self> {
        let square = self.length_squared();
        (square > 0.0).then(|| self / square)
    }
}

impl From<[f64; 3]> for Vector3 {
    fn from([x, y, z]: [f64; 3]) -> Self {
        Self::new(x, y, z)
    }
}

impl From<Vector3> for [f64; 3] {
    fn from(vector: Vector3) -> Self {
        [vector.x, vector.y, vector.z]
    }
}

// ANCHOR: wedge
impl Vector3 {
    /// The outer product: the oriented area of the parallelogram on `self` and `rhs`.
    pub fn wedge(self, rhs: Self) -> Bivector3 {
        Bivector3 {
            yz: self.y * rhs.z - self.z * rhs.y,
            zx: self.z * rhs.x - self.x * rhs.z,
            xy: self.x * rhs.y - self.y * rhs.x,
        }
    }
}

impl Bivector3 {
    /// The outer product with a third vector: the volume swept by the area.
    pub fn wedge(self, rhs: Vector3) -> Trivector3 {
        Trivector3 {
            xyz: self.yz * rhs.x + self.zx * rhs.y + self.xy * rhs.z,
        }
    }
}
// ANCHOR_END: wedge

// ANCHOR: dual
impl Bivector3 {
    /// The vector perpendicular to the plane, `-I B`: `e23 → e1`, and so on.
    ///
    /// The dual of `a ∧ b` is the cross product `a × b`.
    pub fn dual(self) -> Vector3 {
        Vector3::new(self.yz, self.zx, self.xy)
    }
}

impl Vector3 {
    /// The plane perpendicular to the vector, `I v`: `e1 → e23`, and so on.
    pub fn plane(self) -> Bivector3 {
        Bivector3 {
            yz: self.x,
            zx: self.y,
            xy: self.z,
        }
    }

    /// The cross product, for comparison with vector algebra.
    pub fn cross(self, rhs: Self) -> Self {
        self.wedge(rhs).dual()
    }
}
// ANCHOR_END: dual

impl Bivector3 {
    /// The unit area `e23`.
    pub const E23: Self = Self::new(1.0, 0.0, 0.0);
    /// The unit area `e31`.
    pub const E31: Self = Self::new(0.0, 1.0, 0.0);
    /// The unit area `e12`.
    pub const E12: Self = Self::new(0.0, 0.0, 1.0);

    /// The bivector `yz e23 + zx e31 + xy e12`.
    pub const fn new(yz: f64, zx: f64, xy: f64) -> Self {
        Self { yz, zx, xy }
    }

    /// The square of the area, `-B²`.
    pub fn area_squared(self) -> f64 {
        self.inner(self)
    }

    /// The area.
    pub fn area(self) -> f64 {
        self.area_squared().sqrt()
    }

    /// The bivector of area 1 in the same plane, or `None` for zero.
    pub fn normalized(self) -> Option<Self> {
        let area = self.area();
        (area > 0.0).then(|| self / area)
    }

    // ANCHOR: bivector_pair
    /// How much two planes agree: `-⟨A B⟩`, the dot product of the components.
    pub fn inner(self, rhs: Self) -> f64 {
        self.dual().dot(rhs.dual())
    }

    /// The commutator product `½ (A B - B A)`, a bivector again.
    pub fn commutator(self, rhs: Self) -> Self {
        (self * rhs).bivector
    }
    // ANCHOR_END: bivector_pair
}

impl Trivector3 {
    /// The unit volume `I = e123`.
    pub const I: Self = Self { xyz: 1.0 };
}

// ANCHOR: parity
/// A number plus an area: products of an even number of vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Even3 {
    /// The number (grade 0).
    pub scalar: f64,
    /// The oriented area (grade 2).
    pub bivector: Bivector3,
}

/// A vector plus a volume: products of an odd number of vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Odd3 {
    /// The vector (grade 1).
    pub vector: Vector3,
    /// The oriented volume (grade 3).
    pub trivector: Trivector3,
}

linear_space!(Even3 { scalar, bivector });
linear_space!(Odd3 { vector, trivector });
// ANCHOR_END: parity

impl From<f64> for Even3 {
    fn from(scalar: f64) -> Self {
        Self {
            scalar,
            ..Self::default()
        }
    }
}

impl From<Bivector3> for Even3 {
    fn from(bivector: Bivector3) -> Self {
        Self {
            scalar: 0.0,
            bivector,
        }
    }
}

impl From<Vector3> for Odd3 {
    fn from(vector: Vector3) -> Self {
        Self {
            vector,
            ..Self::default()
        }
    }
}

impl From<Trivector3> for Odd3 {
    fn from(trivector: Trivector3) -> Self {
        Self {
            trivector,
            ..Self::default()
        }
    }
}

// ANCHOR: products
/// The geometric product of two vectors: `a b = a · b + a ∧ b`.
impl Mul for Vector3 {
    type Output = Even3;

    fn mul(self, rhs: Self) -> Even3 {
        Even3 {
            scalar: self.dot(rhs),
            bivector: self.wedge(rhs),
        }
    }
}

/// `(s + I b)(t + I c) = s t - b · c + I (s c + t b - b × c)`.
impl Mul for Even3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let (s, b) = (self.scalar, self.bivector.dual());
        let (t, c) = (rhs.scalar, rhs.bivector.dual());
        Self {
            scalar: s * t - b.dot(c),
            bivector: (s * c + t * b - b.cross(c)).plane(),
        }
    }
}

/// `(s + I b)(v + w I) = s v + v × b - w b + I (s w + b · v)`.
impl Mul<Odd3> for Even3 {
    type Output = Odd3;

    fn mul(self, rhs: Odd3) -> Odd3 {
        let (s, b) = (self.scalar, self.bivector.dual());
        let (v, w) = (rhs.vector, rhs.trivector.xyz);
        Odd3 {
            vector: s * v + v.cross(b) - w * b,
            trivector: Trivector3 {
                xyz: s * w + b.dot(v),
            },
        }
    }
}

/// `(v + w I)(s + I b) = s v + b × v - w b + I (s w + b · v)`.
impl Mul<Even3> for Odd3 {
    type Output = Odd3;

    fn mul(self, rhs: Even3) -> Odd3 {
        let (v, w) = (self.vector, self.trivector.xyz);
        let (s, b) = (rhs.scalar, rhs.bivector.dual());
        Odd3 {
            vector: s * v + b.cross(v) - w * b,
            trivector: Trivector3 {
                xyz: s * w + b.dot(v),
            },
        }
    }
}
// ANCHOR_END: products

// ANCHOR: mixed_products
/// Products of a vector and a bivector, through the two types above.
impl Mul<Bivector3> for Vector3 {
    type Output = Odd3;

    fn mul(self, rhs: Bivector3) -> Odd3 {
        Odd3::from(self) * Even3::from(rhs)
    }
}

impl Mul<Vector3> for Bivector3 {
    type Output = Odd3;

    fn mul(self, rhs: Vector3) -> Odd3 {
        Even3::from(self) * Odd3::from(rhs)
    }
}
// ANCHOR_END: mixed_products

impl Mul for Bivector3 {
    type Output = Even3;

    fn mul(self, rhs: Self) -> Even3 {
        Even3::from(self) * Even3::from(rhs)
    }
}

impl Mul<Vector3> for Even3 {
    type Output = Odd3;

    fn mul(self, rhs: Vector3) -> Odd3 {
        self * Odd3::from(rhs)
    }
}

impl Mul<Even3> for Vector3 {
    type Output = Odd3;

    fn mul(self, rhs: Even3) -> Odd3 {
        Odd3::from(self) * rhs
    }
}

impl Mul<Vector3> for Odd3 {
    type Output = Even3;

    fn mul(self, rhs: Vector3) -> Even3 {
        self * Odd3::from(rhs)
    }
}

impl Mul<Bivector3> for Even3 {
    type Output = Even3;

    fn mul(self, rhs: Bivector3) -> Even3 {
        self * Even3::from(rhs)
    }
}

// ANCHOR: split
impl Vector3 {
    /// The contraction `a ⌋ B`: the vector in the plane of `B` perpendicular to `a`.
    pub fn contract(self, plane: Bivector3) -> Self {
        (self * plane).vector
    }

    /// The part of the vector inside a plane: `(a ⌋ B) B⁻¹`.
    pub fn along(self, plane: Bivector3) -> Option<Self> {
        let inverse = plane.inverse()?;
        Some((self.contract(plane) * inverse).vector)
    }

    /// The part of the vector perpendicular to a plane: `(a ∧ B) B⁻¹`.
    pub fn across(self, plane: Bivector3) -> Option<Self> {
        Some(self - self.along(plane)?)
    }
}

impl Bivector3 {
    /// The bivector `B⁻¹ = B / B²`, or `None` for zero. `B²` is negative.
    pub fn inverse(self) -> Option<Self> {
        let square = self.area_squared();
        (square > 0.0).then(|| -self / square)
    }
}
// ANCHOR_END: split

impl Even3 {
    /// The number one.
    pub const ONE: Self = Self {
        scalar: 1.0,
        bivector: Bivector3::new(0.0, 0.0, 0.0),
    };

    /// The element with every product written backward: `s - B`.
    pub fn reverse(self) -> Self {
        Self {
            scalar: self.scalar,
            bivector: -self.bivector,
        }
    }

    /// The square of the length, `A Ã`.
    pub fn length_squared(self) -> f64 {
        self.scalar * self.scalar + self.bivector.area_squared()
    }
}

// ANCHOR: reflect
impl Vector3 {
    /// The mirror image in the plane perpendicular to `normal`: `-n a n⁻¹`.
    pub fn reflect(self, normal: Self) -> Option<Self> {
        Some(-(normal * self * normal.inverse()?).vector)
    }
}

impl Bivector3 {
    /// The mirror image in the plane perpendicular to `normal`: `n B n⁻¹`.
    pub fn reflect(self, normal: Vector3) -> Option<Self> {
        Some((normal * self * normal.inverse()?).bivector)
    }
}
// ANCHOR_END: reflect

/// `(u + t I)(v + w I) = u · v - t w + I (u × v + w u + t v)`.
impl Mul for Odd3 {
    type Output = Even3;

    fn mul(self, rhs: Self) -> Even3 {
        let (u, t) = (self.vector, self.trivector.xyz);
        let (v, w) = (rhs.vector, rhs.trivector.xyz);
        Even3 {
            scalar: u.dot(v) - t * w,
            bivector: (u.cross(v) + w * u + t * v).plane(),
        }
    }
}

// ANCHOR: rotor
/// A rotation of space, stored as `cos(θ/2) - sin(θ/2) B` with a unit bivector `B`.
///
/// The field is private: every constructor makes sure that the length is 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotor3(Even3);

impl Rotor3 {
    /// The rotation that does nothing.
    pub const IDENTITY: Self = Self(Even3::ONE);

    /// The rotation by `angle` in a plane, in the direction the plane turns.
    ///
    /// Only the direction of `plane` matters; `None` if it is zero.
    pub fn new(plane: Bivector3, angle: f64) -> Option<Self> {
        Some(Self::exp(plane.normalized()? * angle))
    }

    /// The rotation `e^(-Θ/2)` with plane and angle given by one bivector `Θ`.
    pub fn exp(turn: Bivector3) -> Self {
        let angle = turn.area();
        let half = angle / 2.0;
        // sin(θ/2)/θ tends to 1/2 for small angles.
        let factor = if angle > 1e-8 {
            half.sin() / angle
        } else {
            0.5
        };
        Self(Even3 {
            scalar: half.cos(),
            bivector: turn * -factor,
        })
    }

    /// The rotated vector `R v R̃`.
    pub fn rotate(self, vector: Vector3) -> Vector3 {
        (self.0 * vector * self.0.reverse()).vector
    }

    /// The rotated plane `R B R̃`.
    pub fn rotate_plane(self, plane: Bivector3) -> Bivector3 {
        (self.0 * plane * self.0.reverse()).bivector
    }

    /// The opposite rotation.
    pub fn inverse(self) -> Self {
        Self(self.0.reverse())
    }
}

/// Composition: `(second * first)` rotates by `first`, then by `second`.
impl Mul for Rotor3 {
    type Output = Self;

    fn mul(self, first: Self) -> Self {
        Self(self.0 * first.0)
    }
}
// ANCHOR_END: rotor

// ANCHOR: between
impl Rotor3 {
    /// The shortest rotation that turns the direction of `from` into that of `to`.
    ///
    /// `None` if a vector is zero, or if they are opposite: then every plane through
    /// them gives a different shortest rotation. If they are nearly opposite, the plane
    /// is uncertain: an angle `δ` from the half turn, by about `1e-16 / δ`.
    pub fn between(from: Vector3, to: Vector3) -> Option<Self> {
        let (a, b) = (from.normalized()?, to.normalized()?);
        Self::normalize(Even3::ONE + b * a)
    }

    /// Scales an even element to length 1, to repair accumulated rounding errors.
    pub fn normalize(element: Even3) -> Option<Self> {
        let length = element.length_squared().sqrt();
        (length > 1e-12).then(|| Self(element / length))
    }
}
// ANCHOR_END: between

// ANCHOR: log
impl Rotor3 {
    /// The bivector `Θ` with `R = e^(-Θ/2)`, with an angle between 0 and π.
    pub fn log(self) -> Bivector3 {
        // R and -R are the same rotation: take the one with the shorter way.
        let Even3 { scalar, bivector } =
            if self.0.scalar < 0.0 { -self.0 } else { self.0 };
        let sine = bivector.area();
        let factor = if sine > 1e-8 {
            2.0 * sine.atan2(scalar) / sine
        } else {
            2.0
        };
        bivector * -factor
    }

    /// The rotation a fraction `t` of the way from `self` to `target`.
    pub fn interpolate(self, target: Self, t: f64) -> Self {
        let step = (target * self.inverse()).log();
        Self::exp(step * t) * self
    }
}
// ANCHOR_END: log

impl From<Rotor3> for Even3 {
    fn from(rotor: Rotor3) -> Self {
        rotor.0
    }
}

// ANCHOR: matrix
impl Rotor3 {
    /// The rotation matrix, as rows: its columns are the rotated basis vectors.
    pub fn to_matrix(self) -> [[f64; 3]; 3] {
        let [a, b, c] = [Vector3::E1, Vector3::E2, Vector3::E3].map(|e| self.rotate(e));
        [[a.x, b.x, c.x], [a.y, b.y, c.y], [a.z, b.z, c.z]]
    }

    /// The quaternion `[w, x, y, z]` of the same rotation.
    pub fn to_quaternion(self) -> [f64; 4] {
        let Even3 { scalar, bivector } = self.0;
        [scalar, -bivector.yz, -bivector.zx, -bivector.xy]
    }

    /// The rotation given by a quaternion `[w, x, y, z]`, or `None` if it is zero.
    pub fn from_quaternion([w, x, y, z]: [f64; 4]) -> Option<Self> {
        Self::normalize(Even3 {
            scalar: w,
            bivector: Bivector3::new(-x, -y, -z),
        })
    }
}
// ANCHOR_END: matrix

impl fmt::Display for Vector3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_terms(f, [(self.x, "e1"), (self.y, "e2"), (self.z, "e3")])
    }
}

impl fmt::Display for Bivector3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_terms(f, [(self.yz, "e23"), (self.zx, "e31"), (self.xy, "e12")])
    }
}

impl fmt::Display for Trivector3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_terms(f, [(self.xyz, "e123")])
    }
}

impl fmt::Display for Even3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Bivector3 { yz, zx, xy } = self.bivector;
        write_terms(
            f,
            [(self.scalar, ""), (yz, "e23"), (zx, "e31"), (xy, "e12")],
        )
    }
}

impl fmt::Display for Odd3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Vector3 { x, y, z } = self.vector;
        let xyz = self.trivector.xyz;
        write_terms(f, [(x, "e1"), (y, "e2"), (z, "e3"), (xyz, "e123")])
    }
}

impl fmt::Display for Rotor3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Approx for Rotor3 {
    fn deviation(&self, other: &Self) -> f64 {
        self.0.deviation(&other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::random::Random;
    use std::f64::consts::{FRAC_PI_2, PI};

    #[test]
    fn products_are_associative() {
        let mut random = Random::new(11);
        for _ in 0..1000 {
            let [a, b, c, d] = std::array::from_fn(|_| random.vector3() / 10.0);
            assert_close!((a * b) * c, a * (b * c));
            assert_close!((a * b) * (c * d), ((a * b) * c) * d);
            assert_close!((a * b * c) * (d * a), ((a * (b * c)) * d) * a);
        }
    }

    #[test]
    fn the_wedge_of_three_vectors_is_the_volume() {
        let mut random = Random::new(12);
        for _ in 0..100 {
            let (a, b, c) = (random.vector3(), random.vector3(), random.vector3());
            assert_close!(a.wedge(b).wedge(c).xyz, a.cross(b).dot(c));
            assert_close!(a.contract(b.wedge(c)), a.dot(b) * c - a.dot(c) * b);
        }
    }

    #[test]
    fn a_vector_splits_along_and_across_a_plane() {
        let mut random = Random::new(13);
        for _ in 0..100 {
            let (v, plane) = (random.vector3(), random.vector3().plane());
            let along = v.along(plane).expect("not zero");
            let across = v.across(plane).expect("not zero");
            assert_close!(along.dot(plane.dual()), 0.0);
            assert_close!(across.contract(plane), Vector3::default());
        }
    }

    #[test]
    fn rotors_rotate_in_their_plane() {
        let quarter = Rotor3::new(Bivector3::E12, FRAC_PI_2).expect("not zero");
        assert_close!(quarter.rotate(Vector3::E1), Vector3::E2);
        assert_close!(quarter.rotate(Vector3::E3), Vector3::E3);
        assert_close!(quarter.rotate_plane(Bivector3::E23), Bivector3::E31);
    }

    #[test]
    fn exp_and_log_are_inverse() {
        let mut random = Random::new(14);
        for _ in 0..1000 {
            let turn = random.vector3().plane() / 10.0;
            assert_close!(Rotor3::exp(turn).log(), turn);
        }
        assert_close!(
            Rotor3::exp(Bivector3::E12 * 1e-10).log(),
            Bivector3::E12 * 1e-10
        );
    }

    #[test]
    fn between_turns_one_direction_into_the_other() {
        let mut random = Random::new(15);
        for _ in 0..1000 {
            let (a, b) = (random.vector3(), random.vector3());
            let rotor = Rotor3::between(a, b).expect("not opposite");
            assert_close!(rotor.rotate(a).normalized(), b.normalized());
        }
        assert_eq!(Rotor3::between(Vector3::E1, -Vector3::E1), None);
    }

    #[test]
    fn interpolation_moves_at_constant_speed() {
        let start = Rotor3::new(Bivector3::E12, 0.3).expect("not zero");
        let end = Rotor3::new(Bivector3::E23, 2.0).expect("not zero");
        assert_close!(start.interpolate(end, 0.0), start);
        let angle = |a: Rotor3, b: Rotor3| (b * a.inverse()).log().area();
        let half = start.interpolate(end, 0.5);
        assert_close!(angle(start, half), angle(half, end));
        assert!(angle(start, end) < PI);
    }

    #[test]
    fn quaternions_and_matrices_describe_the_same_rotation() {
        let mut random = Random::new(16);
        for _ in 0..100 {
            let rotor = Rotor3::exp(random.vector3().plane() / 10.0);
            let v = random.vector3();
            let [r1, r2, r3] = rotor.to_matrix().map(|[x, y, z]| Vector3::new(x, y, z));
            assert_close!(
                rotor.rotate(v),
                Vector3::new(r1.dot(v), r2.dot(v), r3.dot(v))
            );
            assert_close!(Rotor3::from_quaternion(rotor.to_quaternion()), Some(rotor));
        }
    }

    #[test]
    fn mirrors_flip_cross_products_but_not_planes() {
        let (a, b, n) = (Vector3::E1, Vector3::E2, Vector3::E1);
        let (ra, rb) = (a.reflect(n).unwrap(), b.reflect(n).unwrap());
        assert_close!(ra.wedge(rb), a.wedge(b).reflect(n).unwrap());
        assert_close!(ra.cross(rb), -a.cross(b).reflect(n).unwrap());
    }

    #[test]
    fn tiny_turns_keep_their_digits() {
        let turn = Bivector3::E12 * 1e-9;
        let found = Rotor3::exp(turn).log();
        assert!((found - turn).area() < 1e-9 * turn.area());
        assert_close!(Rotor3::exp(turn).rotate(Vector3::E1).y * 1e9, 1.0);
        // More than half a turn is less than half a turn the other way.
        let long = Rotor3::exp(Bivector3::E12 * 4.0).log();
        assert_close!(long, Bivector3::E12 * (4.0 - 2.0 * PI));
    }
}
