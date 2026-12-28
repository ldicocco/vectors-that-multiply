//! The geometric algebra of the plane, written by hand (Volume 1, Chapters 2–6).

use std::f64::consts::PI;
use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

use crate::approx::{Approx, largest};
use crate::display::write_terms;

// ANCHOR: vector
/// A vector in the plane, `x e1 + y e2`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector2 {
    /// The component along `e1`.
    pub x: f64,
    /// The component along `e2`.
    pub y: f64,
}

impl Vector2 {
    /// The first basis vector.
    pub const E1: Self = Self::new(1.0, 0.0);
    /// The second basis vector.
    pub const E2: Self = Self::new(0.0, 1.0);

    /// The vector `x e1 + y e2`.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}
// ANCHOR_END: vector

// ANCHOR: linear
impl Add for Vector2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Neg for Vector2 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl Sub for Vector2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl Mul<f64> for Vector2 {
    type Output = Self;

    fn mul(self, scale: f64) -> Self {
        Self::new(self.x * scale, self.y * scale)
    }
}

impl Mul<Vector2> for f64 {
    type Output = Vector2;

    fn mul(self, vector: Vector2) -> Vector2 {
        vector * self
    }
}
// ANCHOR_END: linear

impl Div<f64> for Vector2 {
    type Output = Self;

    fn div(self, divisor: f64) -> Self {
        Self::new(self.x / divisor, self.y / divisor)
    }
}

impl AddAssign for Vector2 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

// ANCHOR: display
impl fmt::Display for Vector2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_terms(f, [(self.x, "e1"), (self.y, "e2")])
    }
}
// ANCHOR_END: display

impl From<[f64; 2]> for Vector2 {
    fn from([x, y]: [f64; 2]) -> Self {
        Self::new(x, y)
    }
}

impl From<Vector2> for [f64; 2] {
    fn from(vector: Vector2) -> Self {
        [vector.x, vector.y]
    }
}

impl Approx for Vector2 {
    fn deviation(&self, other: &Self) -> f64 {
        largest([self.x.deviation(&other.x), self.y.deviation(&other.y)])
    }
}

// ANCHOR: dot
impl Vector2 {
    /// The dot product: how much the two vectors point the same way.
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y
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
}
// ANCHOR_END: dot

// ANCHOR: bivector
/// An oriented area in the plane, `xy e12`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bivector2 {
    /// The signed area: positive when it turns from `e1` toward `e2`.
    pub xy: f64,
}

impl Bivector2 {
    /// The unit area `e12 = e1 ∧ e2`.
    pub const I: Self = Self { xy: 1.0 };
}

impl Vector2 {
    /// The outer product: the oriented area of the parallelogram on `self` and `rhs`.
    pub fn wedge(self, rhs: Self) -> Bivector2 {
        Bivector2 {
            xy: self.x * rhs.y - self.y * rhs.x,
        }
    }
}
// ANCHOR_END: bivector

// ANCHOR: even
/// A number plus an area, `scalar + xy e12`: what two vectors multiply to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Even2 {
    /// The number (grade 0).
    pub scalar: f64,
    /// The oriented area (grade 2).
    pub bivector: Bivector2,
}

impl Even2 {
    /// The number one.
    pub const ONE: Self = Self::new(1.0, 0.0);

    /// The element `scalar + xy e12`.
    pub const fn new(scalar: f64, xy: f64) -> Self {
        Self {
            scalar,
            bivector: Bivector2 { xy },
        }
    }
}

impl From<f64> for Even2 {
    fn from(scalar: f64) -> Self {
        Self::new(scalar, 0.0)
    }
}

impl From<Bivector2> for Even2 {
    fn from(bivector: Bivector2) -> Self {
        Self::new(0.0, bivector.xy)
    }
}
// ANCHOR_END: even

// ANCHOR: linear_macro
/// Implements the operations of a linear space, component by component.
///
/// `Vector2` has them written out; every later type uses this macro.
macro_rules! linear_space {
    ($type:ident { $($field:ident),+ }) => {
        impl std::ops::Add for $type {
            type Output = Self;

            fn add(self, rhs: Self) -> Self {
                Self { $($field: self.$field + rhs.$field),+ }
            }
        }

        impl std::ops::AddAssign for $type {
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        impl std::iter::Sum for $type {
            fn sum<I: Iterator<Item = Self>>(items: I) -> Self {
                items.fold(Self::default(), |sum, item| sum + item)
            }
        }

        impl std::ops::Sub for $type {
            type Output = Self;

            fn sub(self, rhs: Self) -> Self {
                Self { $($field: self.$field - rhs.$field),+ }
            }
        }

        impl std::ops::Neg for $type {
            type Output = Self;

            fn neg(self) -> Self {
                Self { $($field: -self.$field),+ }
            }
        }

        impl std::ops::Mul<f64> for $type {
            type Output = Self;

            fn mul(self, scale: f64) -> Self {
                Self { $($field: self.$field * scale),+ }
            }
        }

        impl std::ops::Mul<$type> for f64 {
            type Output = $type;

            fn mul(self, value: $type) -> $type {
                value * self
            }
        }

        impl std::ops::Div<f64> for $type {
            type Output = Self;

            fn div(self, divisor: f64) -> Self {
                Self { $($field: self.$field / divisor),+ }
            }
        }

        impl $crate::Approx for $type {
            fn deviation(&self, other: &Self) -> f64 {
                $crate::approx::largest([$(self.$field.deviation(&other.$field)),+])
            }
        }
    };
}
pub(crate) use linear_space;

linear_space!(Bivector2 { xy });
linear_space!(Even2 { scalar, bivector });
// ANCHOR_END: linear_macro

impl fmt::Display for Bivector2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_terms(f, [(self.xy, "e12")])
    }
}

impl fmt::Display for Even2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_terms(f, [(self.scalar, ""), (self.bivector.xy, "e12")])
    }
}

// ANCHOR: geometric
/// The geometric product of two vectors: `a b = a · b + a ∧ b`.
impl Mul for Vector2 {
    type Output = Even2;

    fn mul(self, rhs: Self) -> Even2 {
        Even2 {
            scalar: self.dot(rhs),
            bivector: self.wedge(rhs),
        }
    }
}
// ANCHOR_END: geometric

// ANCHOR: mixed
/// `(x e1 + y e2)(s + b e12)`, multiplied out with `e1 e12 = e2` and `e2 e12 = -e1`.
impl Mul<Even2> for Vector2 {
    type Output = Vector2;

    fn mul(self, rhs: Even2) -> Vector2 {
        let (s, b) = (rhs.scalar, rhs.bivector.xy);
        Vector2::new(self.x * s - self.y * b, self.y * s + self.x * b)
    }
}

/// `(s + b e12)(x e1 + y e2)`: the area anticommutes with vectors.
impl Mul<Vector2> for Even2 {
    type Output = Vector2;

    fn mul(self, rhs: Vector2) -> Vector2 {
        rhs * self.reverse()
    }
}

/// `(s + b e12)(t + c e12)`, multiplied out with `e12 e12 = -1`.
impl Mul for Even2 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let (s, b) = (self.scalar, self.bivector.xy);
        let (t, c) = (rhs.scalar, rhs.bivector.xy);
        Self::new(s * t - b * c, s * c + b * t)
    }
}
// ANCHOR_END: mixed

// ANCHOR: bivector_products
impl Mul<Vector2> for Bivector2 {
    type Output = Vector2;

    fn mul(self, rhs: Vector2) -> Vector2 {
        Even2::from(self) * rhs
    }
}

impl Mul<Bivector2> for Vector2 {
    type Output = Vector2;

    fn mul(self, rhs: Bivector2) -> Vector2 {
        self * Even2::from(rhs)
    }
}
// ANCHOR_END: bivector_products

// ANCHOR: inverse
impl Vector2 {
    /// The vector `a⁻¹ = a / a²`, with `a a⁻¹ = 1`, or `None` for the zero vector.
    pub fn inverse(self) -> Option<Self> {
        let square = self.length_squared();
        (square > 0.0).then(|| self / square)
    }

    /// The part of `self` along `direction`: `(a · b) b⁻¹`.
    pub fn along(self, direction: Self) -> Option<Self> {
        Some(self.dot(direction) * direction.inverse()?)
    }

    /// The part of `self` perpendicular to `direction`: `(a ∧ b) b⁻¹`.
    pub fn across(self, direction: Self) -> Option<Self> {
        Some(self.wedge(direction) * direction.inverse()?)
    }
}
// ANCHOR_END: inverse

// ANCHOR: complex
impl Even2 {
    /// The element of length `length` that turns by `angle`: `length · e^(angle e12)`.
    pub fn from_polar(length: f64, angle: f64) -> Self {
        Self::new(length * angle.cos(), length * angle.sin())
    }

    /// The exponential of `s + b e12`.
    pub fn exp(self) -> Self {
        Self::from_polar(self.scalar.exp(), self.bivector.xy)
    }

    /// The element with every product written backward: `s - b e12`.
    pub fn reverse(self) -> Self {
        Self::new(self.scalar, -self.bivector.xy)
    }

    /// The square of the length, `z z̃`.
    pub fn length_squared(self) -> f64 {
        (self * self.reverse()).scalar
    }

    /// The length.
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    /// The angle, between -π and π.
    pub fn angle(self) -> f64 {
        self.bivector.xy.atan2(self.scalar)
    }

    /// The element `z⁻¹` with `z z⁻¹ = 1`, or `None` for zero.
    pub fn inverse(self) -> Option<Self> {
        let square = self.length_squared();
        (square > 0.0).then(|| self.reverse() / square)
    }
}
// ANCHOR_END: complex

// ANCHOR: reflect
impl Vector2 {
    /// The mirror image in the line perpendicular to `normal`: `-n a n⁻¹`.
    pub fn reflect(self, normal: Self) -> Option<Self> {
        Some(-(normal * self * normal.inverse()?))
    }
}
// ANCHOR_END: reflect

// ANCHOR: rotor
/// A rotation of the plane, stored as `cos(θ/2) - sin(θ/2) e12`.
///
/// The field is private: every constructor makes sure that the length is 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotor2(Even2);

impl Rotor2 {
    /// The rotation that does nothing.
    pub const IDENTITY: Self = Self(Even2::ONE);

    /// The rotation by `angle`, from `e1` toward `e2` when it is positive.
    pub fn new(angle: f64) -> Self {
        Self(Even2::from_polar(1.0, -angle / 2.0))
    }

    /// Two reflections in a row, first with normal `first`, then with `second`.
    ///
    /// Returns `None` if one of the normals is zero.
    pub fn from_mirrors(first: Vector2, second: Vector2) -> Option<Self> {
        Some(Self(second.normalized()? * first.normalized()?))
    }

    /// The rotated vector `R v R̃`.
    pub fn rotate(self, vector: Vector2) -> Vector2 {
        self.0 * vector * self.0.reverse()
    }

    /// The opposite rotation.
    pub fn inverse(self) -> Self {
        Self(self.0.reverse())
    }

    /// The angle, between -π and π.
    pub fn angle(self) -> f64 {
        let angle = -2.0 * self.0.angle();
        // R and -R are the same rotation: bring the angle into range.
        if angle > PI {
            angle - 2.0 * PI
        } else if angle <= -PI {
            angle + 2.0 * PI
        } else {
            angle
        }
    }
}

/// Composition: `(second * first)` rotates by `first`, then by `second`.
impl Mul for Rotor2 {
    type Output = Self;

    fn mul(self, first: Self) -> Self {
        Self(self.0 * first.0)
    }
}

impl From<Rotor2> for Even2 {
    fn from(rotor: Rotor2) -> Self {
        rotor.0
    }
}
// ANCHOR_END: rotor

// ANCHOR: polygon
/// The signed area of a polygon, given by its corners in order.
///
/// Positive when the corners go around counterclockwise.
pub fn polygon_area(corners: &[Vector2]) -> Bivector2 {
    let sides = corners.iter().zip(corners.iter().cycle().skip(1));
    sides.map(|(&a, &b)| a.wedge(b)).sum::<Bivector2>() / 2.0
}
// ANCHOR_END: polygon

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::random::Random;

    // ANCHOR: property_tests
    #[test]
    fn the_product_of_three_vectors_is_associative() {
        let mut random = Random::new(1);
        for _ in 0..1000 {
            let (a, b, c) = (random.vector2(), random.vector2(), random.vector2());
            assert_close!((a * b) * c, a * (b * c));
        }
    }

    #[test]
    fn a_vector_squares_to_its_length_squared() {
        let mut random = Random::new(2);
        for _ in 0..1000 {
            let a = random.vector2();
            assert_eq!(a * a, Even2::from(a.length_squared()));
        }
    }
    // ANCHOR_END: property_tests

    #[test]
    fn a_vector_is_the_sum_of_its_parts() {
        let mut random = Random::new(3);
        for _ in 0..1000 {
            let (a, b) = (random.vector2(), random.vector2());
            let along = a.along(b).expect("b is not zero");
            let across = a.across(b).expect("b is not zero");
            assert_close!(along + across, a);
            assert_close!(across.dot(b), 0.0);
        }
        assert_eq!(Vector2::E1.along(Vector2::default()), None);
    }

    #[test]
    fn two_mirrors_turn_by_twice_their_angle() {
        for step in 0..12 {
            let angle = f64::from(step) * PI / 12.0;
            let (m, n) = (Vector2::E1, Vector2::new(angle.cos(), angle.sin()));
            let rotor = Rotor2::from_mirrors(m, n).expect("unit normals");
            let v = Vector2::new(2.0, 1.0);
            let image = v
                .reflect(m)
                .and_then(|v| v.reflect(n))
                .expect("unit normals");
            assert_close!(rotor.rotate(v), image);
            assert_close!(rotor.rotate(v), Rotor2::new(2.0 * angle).rotate(v));
        }
    }

    #[test]
    fn rotors_compose_and_invert() {
        let (a, b) = (Rotor2::new(0.4), Rotor2::new(1.1));
        let v = Vector2::new(1.0, -2.0);
        assert_close!((b * a).rotate(v), b.rotate(a.rotate(v)));
        assert_close!(a.inverse().rotate(a.rotate(v)), v);
        assert_close!((b * a).angle(), 1.5);
        assert_close!(
            (Rotor2::new(3.0) * Rotor2::new(3.0)).angle(),
            6.0 - 2.0 * PI
        );
    }

    #[test]
    fn polygon_areas_have_a_sign() {
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]
            .map(|(x, y)| Vector2::new(x, y));
        assert_eq!(polygon_area(&square).xy, 4.0);
        let clockwise: Vec<_> = square.into_iter().rev().collect();
        assert_eq!(polygon_area(&clockwise).xy, -4.0);
        assert_eq!(polygon_area(&[]).xy, 0.0);
    }

    #[test]
    fn text_skips_zeros_and_ones() {
        assert_eq!(Vector2::new(1.0, -2.5).to_string(), "e1 - 2.5 e2");
        assert_eq!(Vector2::default().to_string(), "0");
        assert_eq!(format!("{:.2}", Even2::new(-1e-9, 1.0)), "1.00 e12");
    }

    #[test]
    fn the_small_functions_do_what_they_say() {
        let mut a = Vector2::new(1.0, 2.0);
        a += Vector2::new(0.5, -1.0);
        assert_close!(a, Vector2::new(1.5, 1.0));
        let z = Even2::new(0.3, 0.7);
        assert_close!(z.inverse().map(|w| z * w), Some(Even2::ONE));
        let mirrored = Vector2::new(1.0, 2.0).reflect(Vector2::E1);
        assert_close!(mirrored, Some(Vector2::new(-1.0, 2.0)));
        // Angles stay between half a turn to the right and to the left.
        let twice = Rotor2::new(-3.0) * Rotor2::new(-3.0);
        assert_close!(twice.angle(), 2.0 * PI - 6.0);
    }
}
