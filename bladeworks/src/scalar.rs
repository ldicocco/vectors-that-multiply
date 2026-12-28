//! The numbers a multivector can be made of (Volume 1, Chapter 12).

use std::fmt::{Debug, Display};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

// ANCHOR: scalar
/// Numbers that can be added, subtracted and multiplied.
///
/// That is all the products of the algebra need, so whole numbers qualify: tests use
/// them to check algebraic laws exactly.
pub trait Scalar:
    Copy
    + PartialEq
    + Debug
    + Display
    + Add<Output = Self>
    + AddAssign
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Neg<Output = Self>
{
    /// The number zero.
    const ZERO: Self;
    /// The number one.
    const ONE: Self;
}

impl Scalar for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
}

impl Scalar for i64 {
    const ZERO: Self = 0;
    const ONE: Self = 1;
}
// ANCHOR_END: scalar

// ANCHOR: single
/// Single precision, for graphics cards and large point clouds (Volume 4, Chapter 4).
impl Scalar for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
}
// ANCHOR_END: single

// ANCHOR: real
/// Scalars with division and the functions of a pocket calculator.
///
/// A formula written for any `Real` works for `f64`, and for the dual numbers that
/// compute its derivative.
pub trait Real: Scalar + PartialOrd + Div<Output = Self> + From<f64> {
    /// The square root.
    fn sqrt(self) -> Self;
    /// The exponential function.
    fn exp(self) -> Self;
    /// The natural logarithm.
    fn ln(self) -> Self;
    /// The sine.
    fn sin(self) -> Self;
    /// The cosine.
    fn cos(self) -> Self;
}

impl Real for f64 {
    fn sqrt(self) -> Self {
        f64::sqrt(self)
    }

    fn exp(self) -> Self {
        f64::exp(self)
    }

    fn ln(self) -> Self {
        f64::ln(self)
    }

    fn sin(self) -> Self {
        f64::sin(self)
    }

    fn cos(self) -> Self {
        f64::cos(self)
    }
}
// ANCHOR_END: real
