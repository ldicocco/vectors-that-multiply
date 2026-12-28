//! Signs that are always right (Volume 4, Chapter 5).
//!
//! Whether a path turns left or right, or whether a point lies inside a circle, is the
//! sign of an outer product. The types here compute the same formula with an error
//! bound, or without any error.
//!
//! The arithmetic is exact as long as no intermediate result overflows or underflows:
//! coordinates should be zero, or between about 1e-48 and 1e50 in size.

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

use crate::algebra::{Algebra, G3};
use crate::blade::Blade;
use crate::plane::Vector2;
use crate::scalar::Scalar;
use crate::space::Vector3;
use crate::sparse::{Coefficient, Sparse};

// ANCHOR: two
/// The rounded sum, and what was lost: `a + b = sum + error`, exactly.
pub fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let sum = a + b;
    // The part of `b` that arrived in the sum, and the part of `a`.
    let from_b = sum - a;
    let from_a = sum - from_b;
    (sum, (a - from_a) + (b - from_b))
}

/// The rounded product, and what was lost: `a * b = product + error`, exactly.
pub fn two_product(a: f64, b: f64) -> (f64, f64) {
    let product = a * b;
    // `mul_add` rounds only once, at the end.
    (product, a.mul_add(b, -product))
}
// ANCHOR_END: two

// ANCHOR: expansion
/// A number as an exact sum of floats that do not overlap, with the smallest first.
#[derive(Clone, Debug, Default)]
pub struct Expansion {
    parts: Vec<f64>,
}

impl From<f64> for Expansion {
    fn from(number: f64) -> Self {
        Self::default().plus(number)
    }
}

impl Expansion {
    /// Adds one float. What each sum loses becomes a part of its own.
    fn plus(self, number: f64) -> Self {
        let mut carry = number;
        let mut parts = Vec::with_capacity(self.parts.len() + 1);
        for part in self.parts {
            let (sum, error) = two_sum(carry, part);
            parts.push(error);
            carry = sum;
        }
        parts.push(carry);
        parts.retain(|&part| part != 0.0);
        Self { parts }
    }

    /// Is the number positive, negative or zero? The largest part decides.
    pub fn sign(&self) -> Ordering {
        match self.parts.last() {
            Some(&largest) if largest > 0.0 => Ordering::Greater,
            Some(_) => Ordering::Less,
            None => Ordering::Equal,
        }
    }

    /// The parts, with the smallest first.
    pub fn parts(&self) -> &[f64] {
        &self.parts
    }
}

impl Add for Expansion {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        rhs.parts.into_iter().fold(self, Self::plus)
    }
}

impl Neg for Expansion {
    type Output = Self;

    fn neg(self) -> Self {
        let parts = self.parts.into_iter().map(|part| -part).collect();
        Self { parts }
    }
}

impl Mul for Expansion {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let pairs = self
            .parts
            .iter()
            .flat_map(|&a| rhs.parts.iter().map(move |&b| two_product(a, b)));
        pairs.fold(Self::default(), |sum, (product, error)| {
            sum.plus(error).plus(product)
        })
    }
}

impl Coefficient for Expansion {
    fn is_zero(&self) -> bool {
        self.parts.is_empty()
    }
}
// ANCHOR_END: expansion

/// Compares the numbers. The same number can be a sum of different parts.
impl PartialEq for Expansion {
    fn eq(&self, other: &Self) -> bool {
        (self.clone() + -other.clone()).is_zero()
    }
}

// ANCHOR: bounded
/// A float that knows how wrong it can be: the true value differs by at most `error`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounded {
    /// The rounded value.
    pub value: f64,
    /// A bound for the distance to the true value.
    pub error: f64,
}

impl Bounded {
    /// A result that has just been rounded, with the errors it has inherited.
    fn rounded(value: f64, inherited: f64) -> Self {
        // Rounding changes a number by at most a part 2⁻⁵³, half of `EPSILON`. The last
        // factor makes up for the rounding of the bound itself.
        let error = inherited + value.abs() * (f64::EPSILON / 2.0);
        Self {
            value,
            error: error * (1.0 + 4.0 * f64::EPSILON),
        }
    }

    /// The sign of the true value, or `None` if the error could have changed it.
    pub fn sign(self) -> Option<Ordering> {
        let certain = self.value.abs() > self.error || self.error == 0.0;
        // Not `total_cmp`, for which -0.0 is smaller than 0.0.
        self.value.partial_cmp(&0.0).filter(|_| certain)
    }
}

impl Add for Bounded {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::rounded(self.value + rhs.value, self.error + rhs.error)
    }
}

impl Mul for Bounded {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let (a, b) = (self.value.abs(), rhs.value.abs());
        let inherited = a * rhs.error + b * self.error + self.error * rhs.error;
        Self::rounded(self.value * rhs.value, inherited)
    }
}
// ANCHOR_END: bounded

impl From<f64> for Bounded {
    fn from(value: f64) -> Self {
        Self { value, error: 0.0 }
    }
}

impl Neg for Bounded {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            value: -self.value,
            ..self
        }
    }
}

impl Sub for Bounded {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl AddAssign for Bounded {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl fmt::Display for Bounded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ± {:.1e}", self.value, self.error)
    }
}

impl Scalar for Bounded {
    const ZERO: Self = Self {
        value: 0.0,
        error: 0.0,
    };
    const ONE: Self = Self {
        value: 1.0,
        error: 0.0,
    };
}

// ANCHOR: question
/// A formula whose sign answers a question, for any type of numbers.
pub trait Question {
    /// The value of the formula.
    fn value<T: Coefficient + From<f64>>(&self) -> T;

    /// The sign of the exact value.
    fn sign(&self) -> Ordering {
        // Nearly always, the first attempt is enough.
        self.value::<Bounded>()
            .sign()
            .unwrap_or_else(|| self.value::<Expansion>().sign())
    }
}

/// The difference of two floats, without rounding if `T` allows it.
fn difference<T: Coefficient + From<f64>>(a: f64, b: f64) -> T {
    T::from(a) + -T::from(b)
}
// ANCHOR_END: question

// ANCHOR: area
/// Does the path through three points turn left? The area `(b - a) ∧ (c - a)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn(pub [Vector2; 3]);

impl Question for Turn {
    fn value<T: Coefficient + From<f64>>(&self) -> T {
        let [a, b, c] = self.0;
        let left = difference::<T>(b.x, a.x) * difference(c.y, a.y);
        let right = difference::<T>(b.y, a.y) * difference(c.x, a.x);
        left + -right
    }
}
// ANCHOR_END: area

// ANCHOR: lifted
crate::algebra! {
    /// Four independent directions. The squares do not matter for outer products.
    pub G4: [e1 = 1, e2 = 1, e3 = 1, e4 = 1]
}

/// The outer product of as many vectors as the algebra has directions.
fn outer<A: Algebra, T: Coefficient + From<f64>, const N: usize>(
    vectors: [[T; N]; N],
) -> T {
    let volume = Blade::from_bits((1 << N) - 1);
    let vectors = vectors.map(|vector| -> Sparse<A, T> {
        (0..).map(Blade::vector).zip(vector).collect()
    });
    let product = vectors.into_iter().reduce(|a, b| a.wedge(&b));
    let coefficient = product.and_then(|p| p.get(volume).cloned());
    coefficient.unwrap_or_else(|| T::from(0.0))
}

/// On which side of the plane through `a`, `b` and `c` does `d` lie? Positive if `d`
/// sees them in counterclockwise order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side(pub [Vector3; 4]);

impl Question for Side {
    fn value<T: Coefficient + From<f64>>(&self) -> T {
        let [a, b, c, d] = self.0;
        let from_a = |p: Vector3| {
            [
                difference(p.x, a.x),
                difference(p.y, a.y),
                difference(p.z, a.z),
            ]
        };
        outer::<G3, T, 3>([b, c, d].map(from_a))
    }
}

/// Is `d` inside the circle through `a`, `b` and `c`? Positive if it is, for three
/// points in counterclockwise order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InCircle(pub [Vector2; 4]);

impl Question for InCircle {
    fn value<T: Coefficient + From<f64>>(&self) -> T {
        let [a, b, c, d] = self.0;
        // Lift the points to a paraboloid that touches the plane in `d`.
        let lift = |p: Vector2| {
            let (x, y) = (difference::<T>(p.x, d.x), difference::<T>(p.y, d.y));
            let square = x.clone() * x.clone() + y.clone() * y.clone();
            [x, y, square]
        };
        outer::<G3, T, 3>([a, b, c].map(lift))
    }
}

/// Is `e` inside the sphere through the other points? Positive if it is, for four
/// points for which [`Side`] is positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InSphere(pub [Vector3; 5]);

impl Question for InSphere {
    fn value<T: Coefficient + From<f64>>(&self) -> T {
        let [a, b, c, d, e] = self.0;
        let lift = |p: Vector3| {
            let [x, y, z]: [T; 3] = [
                difference(p.x, e.x),
                difference(p.y, e.y),
                difference(p.z, e.z),
            ];
            let squares = [&x, &y, &z].map(|x| x.clone() * x.clone());
            let [xx, yy, zz] = squares;
            [x, y, z, xx + yy + zz]
        };
        // Four lifted points span the opposite orientation of the three in the plane.
        -outer::<G4, T, 4>([a, b, c, d].map(lift))
    }
}
// ANCHOR_END: lifted

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;

    // ANCHOR: test
    /// The determinant in whole numbers with 128 bits, as an independent judge.
    fn determinant<const N: usize>(rows: [[i128; N]; N]) -> i128 {
        fn expand(rows: &[Vec<i128>]) -> i128 {
            let Some((first, rest)) = rows.split_first() else {
                return 1;
            };
            let without = |column: usize| -> Vec<Vec<i128>> {
                let drop = |row: &Vec<i128>| {
                    let mut row = row.clone();
                    row.remove(column);
                    row
                };
                rest.iter().map(drop).collect()
            };
            let terms = first.iter().enumerate().map(|(i, x)| {
                let sign = if i % 2 == 0 { 1 } else { -1 };
                sign * x * expand(&without(i))
            });
            terms.sum()
        }
        expand(&rows.map(|row| row.to_vec()))
    }

    /// A whole number of at most `bits` bits, or one that is close to `near`.
    fn whole(random: &mut Random, bits: i32, near: Option<f64>) -> f64 {
        let size = 2.0_f64.powi(bits);
        match near {
            Some(x) => x + random.between(-2.0, 3.0).floor(),
            None => random.between(-size, size).floor(),
        }
    }

    #[test]
    fn signs_agree_with_whole_numbers() {
        let mut random = Random::new(51);
        let int = |x: f64| x as i128;
        let mut zeros = 0;
        for round in 0..2000 {
            // Three points of the plane that are nearly in line.
            let [ax, ay, dx, dy] = [(); 4].map(|()| whole(&mut random, 40, None));
            let (a, b) = (Vector2::new(ax, ay), Vector2::new(ax + dx, ay + dy));
            let c = Vector2::new(
                whole(&mut random, 0, Some(ax + 2.0 * dx)),
                whole(&mut random, 0, Some(ay + 2.0 * dy)),
            );
            let exact = determinant([
                [int(b.x) - int(a.x), int(b.y) - int(a.y)],
                [int(c.x) - int(a.x), int(c.y) - int(a.y)],
            ]);
            assert_eq!(Turn([a, b, c]).sign(), exact.cmp(&0), "round {round}");
            zeros += u32::from(exact == 0);

            // Five points of space on a small grid, where coincidences are common.
            let bits = if round % 2 == 0 { 1 } else { 20 };
            let points = [(); 5].map(|()| {
                Vector3::from([(); 3].map(|()| whole(&mut random, bits, None)))
            });
            let row = |p: Vector3, q: Vector3| {
                [
                    int(p.x) - int(q.x),
                    int(p.y) - int(q.y),
                    int(p.z) - int(q.z),
                ]
            };
            let [a, b, c, d, e] = points;
            let exact = determinant([b, c, d].map(|p| row(p, a)));
            assert_eq!(Side([a, b, c, d]).sign(), exact.cmp(&0));
            let lift = |p| {
                let [x, y, z] = row(p, e);
                [x, y, z, x * x + y * y + z * z]
            };
            let exact = -determinant([a, b, c, d].map(lift));
            assert_eq!(InSphere(points).sign(), exact.cmp(&0));

            let flat = points.map(|p| Vector2::new(p.x, p.y));
            let [a, b, c, d, _] = flat;
            let lift = |p: Vector2| {
                let (x, y) = (int(p.x) - int(d.x), int(p.y) - int(d.y));
                [x, y, x * x + y * y]
            };
            let exact = determinant([a, b, c].map(lift));
            assert_eq!(InCircle([a, b, c, d]).sign(), exact.cmp(&0));
        }
        assert!(zeros > 10, "the difficult cases must occur: {zeros}");
    }
    // ANCHOR_END: test

    #[test]
    fn nothing_is_lost() {
        let (sum, error) = two_sum(1.0, 1e-30);
        assert_eq!((sum, error), (1.0, 1e-30));
        let (product, error) = two_product(1.0 + f64::EPSILON, 1.0 + f64::EPSILON);
        assert_eq!(product, 1.0 + 2.0 * f64::EPSILON);
        assert_eq!(error, f64::EPSILON * f64::EPSILON);
        // (1 + ε)(1 - ε) - 1 = -ε², where plain floats give 0.
        let tiny = Expansion::from(1e-30);
        let one = Expansion::from(1.0);
        let product = (one.clone() + tiny.clone()) * (one.clone() + -tiny);
        let rest = product + -one;
        assert_eq!(rest.sign(), Ordering::Less);
        assert_eq!(rest.parts().last(), Some(&-(1e-30 * 1e-30)));
    }

    #[test]
    fn the_inside_is_positive() {
        let corners = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
        let [a, b, c] = corners.map(|(x, y)| Vector2::new(x, y));
        assert_eq!(Turn([a, b, c]).sign(), Ordering::Greater);
        let center = Vector2::new(0.5, 0.5);
        assert_eq!(InCircle([a, b, c, center]).sign(), Ordering::Greater);
        let corner = Vector2::new(1.0, 1.0);
        assert_eq!(InCircle([a, b, c, corner]).sign(), Ordering::Equal);

        let zero = Vector3::default();
        let simplex = [zero, Vector3::E1, Vector3::E2, Vector3::E3];
        assert_eq!(Side(simplex).sign(), Ordering::Greater);
        let [a, b, c, d] = simplex;
        let center = Vector3::new(0.5, 0.5, 0.5);
        assert_eq!(InSphere([a, b, c, d, center]).sign(), Ordering::Greater);
        let outside = center * 3.0;
        assert_eq!(InSphere([a, b, c, d, outside]).sign(), Ordering::Less);
    }

    #[test]
    fn bounds_contain_the_truth() {
        let mut random = Random::new(52);
        for _ in 0..1000 {
            let points = [(); 4].map(|()| random.vector3());
            let bounded: Bounded = Side(points).value();
            let exact: Expansion = Side(points).value();
            let distance = exact + -Expansion::from(bounded.value);
            let bound = Expansion::from(bounded.error);
            assert_ne!((bound.clone() + -distance.clone()).sign(), Ordering::Less);
            assert_ne!((bound + distance).sign(), Ordering::Less);
        }
        assert_eq!(Bounded::from(2.0).to_string(), "2 ± 0.0e0");
    }

    #[test]
    fn equal_numbers_can_have_different_parts() {
        let one = |parts: &[f64]| {
            let numbers = parts.iter().map(|&part| Expansion::from(part));
            numbers.fold(Expansion::default(), Expansion::add)
        };
        assert_eq!(one(&[1.0, 1e-20, -1e-20]), Expansion::from(1.0));
        assert_ne!(one(&[1.0, 1e-20]), Expansion::from(1.0));
        let split = Expansion {
            parts: vec![1.0, 2.0],
        };
        assert_eq!(split, Expansion::from(3.0));
    }
}
