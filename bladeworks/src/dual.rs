//! Dual numbers: exact derivatives by algebra (Volume 1, Chapter 20).

use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

use crate::plane::Vector2;
use crate::scalar::{Real, Scalar};

// ANCHOR: dual
/// A number `value + slope ε` with `ε² = 0`.
///
/// A function computed with dual numbers carries its derivative along.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dual {
    /// The value of the function.
    pub value: f64,
    /// The value of its derivative.
    pub slope: f64,
}

impl Dual {
    /// The variable itself: its derivative is 1.
    pub const fn variable(value: f64) -> Self {
        Self { value, slope: 1.0 }
    }

    /// A constant: its derivative is 0.
    pub const fn constant(value: f64) -> Self {
        Self { value, slope: 0.0 }
    }

    /// The chain rule: a function's value here, and its derivative here.
    fn chain(self, value: f64, derivative: f64) -> Self {
        Self {
            value,
            slope: derivative * self.slope,
        }
    }
}

impl Mul for Dual {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            value: self.value * rhs.value,
            slope: self.slope * rhs.value + self.value * rhs.slope,
        }
    }
}
// ANCHOR_END: dual

impl From<f64> for Dual {
    fn from(value: f64) -> Self {
        Self::constant(value)
    }
}

/// Dual numbers compare by value.
impl PartialOrd for Dual {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

impl Add for Dual {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            value: self.value + rhs.value,
            slope: self.slope + rhs.slope,
        }
    }
}

impl AddAssign for Dual {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Neg for Dual {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            value: -self.value,
            slope: -self.slope,
        }
    }
}

impl Sub for Dual {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl Div for Dual {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        self * rhs.chain(1.0 / rhs.value, -1.0 / (rhs.value * rhs.value))
    }
}

impl fmt::Display for Dual {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({} + {} ε)", self.value, self.slope)
    }
}

impl Scalar for Dual {
    const ZERO: Self = Self::constant(0.0);
    const ONE: Self = Self::constant(1.0);
}

// ANCHOR: real
impl Real for Dual {
    fn sqrt(self) -> Self {
        let root = self.value.sqrt();
        self.chain(root, 0.5 / root)
    }

    fn exp(self) -> Self {
        let power = self.value.exp();
        self.chain(power, power)
    }

    fn ln(self) -> Self {
        self.chain(self.value.ln(), 1.0 / self.value)
    }

    fn sin(self) -> Self {
        self.chain(self.value.sin(), self.value.cos())
    }

    fn cos(self) -> Self {
        self.chain(self.value.cos(), -self.value.sin())
    }
}
// ANCHOR_END: real

// ANCHOR: gradient
/// The gradient of a function of the plane: the vector of its slopes along `e1`, `e2`.
pub fn gradient(f: impl Fn(Dual, Dual) -> Dual, at: Vector2) -> Vector2 {
    let (x, y) = (Dual::constant(at.x), Dual::constant(at.y));
    Vector2::new(
        f(Dual::variable(at.x), y).slope,
        f(x, Dual::variable(at.y)).slope,
    )
}
// ANCHOR_END: gradient

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;

    /// Compares the slope with a central difference.
    fn check(f: impl Fn(Dual) -> Dual, x: f64) {
        let h = 1e-5;
        let value = |x| f(Dual::constant(x)).value;
        let difference = (value(x + h) - value(x - h)) / (2.0 * h);
        assert!((f(Dual::variable(x)).slope - difference).abs() < 1e-7);
    }

    #[test]
    fn slopes_agree_with_differences() {
        for x in [0.3, 1.0, 2.5] {
            check(|x| x * x * x - x, x);
            check(|x| Dual::ONE / (x + Dual::ONE), x);
            check(|x| x.sin() * x.exp(), x);
            check(|x| (x * x + Dual::ONE).sqrt().ln(), x);
            check(|x| x.cos() / x, x);
        }
    }

    #[test]
    fn the_gradient_of_the_squared_length_is_twice_the_vector() {
        let at = Vector2::new(1.5, -2.0);
        assert_close!(gradient(|x, y| x * x + y * y, at), 2.0 * at);
    }
}
