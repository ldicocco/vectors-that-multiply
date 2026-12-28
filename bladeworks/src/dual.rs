//! Dual numbers: exact derivatives by algebra (Volume 1, Chapter 20).

use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

use crate::display::write_terms;
use crate::plane::Vector2;
use crate::scalar::{Real, Scalar};

// ANCHOR: dual
/// A number `value + slope ε` with `ε² = 0`.
///
/// A function computed with dual numbers carries its derivative along:
///
/// ```
/// use bladeworks::Dual;
///
/// let x = Dual::variable(3.0);
/// let y = x * x;
/// assert_eq!((y.value, y.slope), (9.0, 6.0));
/// ```
///
/// Dual numbers are ordered by value first. If the values are equal, the slopes decide,
/// as if `ε` were a positive number smaller than all others.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Dual<T = f64> {
    /// The value of the function.
    pub value: T,
    /// The value of its derivative.
    pub slope: T,
}

impl<T: Real> Dual<T> {
    /// The variable itself: its derivative is 1.
    pub const fn variable(value: T) -> Self {
        Self {
            value,
            slope: T::ONE,
        }
    }

    /// A constant: its derivative is 0.
    pub const fn constant(value: T) -> Self {
        Self {
            value,
            slope: T::ZERO,
        }
    }
}
// ANCHOR_END: dual

// ANCHOR: product
impl<T: Real> Mul for Dual<T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            value: self.value * rhs.value,
            slope: self.slope * rhs.value + self.value * rhs.slope,
        }
    }
}
// ANCHOR_END: product

impl<T: Real> From<f64> for Dual<T> {
    fn from(value: f64) -> Self {
        Self::constant(T::from(value))
    }
}

impl<T: Real> Add for Dual<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            value: self.value + rhs.value,
            slope: self.slope + rhs.slope,
        }
    }
}

impl<T: Real> AddAssign for Dual<T> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<T: Real> Neg for Dual<T> {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            value: -self.value,
            slope: -self.slope,
        }
    }
}

impl<T: Real> Sub for Dual<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

// ANCHOR: chain
impl<T: Real> Dual<T> {
    /// The chain rule: the outer function's value here, and its derivative here.
    fn chain(self, value: T, derivative: T) -> Self {
        Self {
            value,
            slope: derivative * self.slope,
        }
    }
}

impl<T: Real> Div for Dual<T> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        let inverse = T::ONE / rhs.value;
        self * rhs.chain(inverse, -inverse * inverse)
    }
}

impl<T: Real> Real for Dual<T> {
    fn sqrt(self) -> Self {
        let root = self.value.sqrt();
        self.chain(root, T::from(0.5) / root)
    }

    fn exp(self) -> Self {
        let power = self.value.exp();
        self.chain(power, power)
    }

    fn ln(self) -> Self {
        self.chain(self.value.ln(), T::ONE / self.value)
    }

    fn sin(self) -> Self {
        self.chain(self.value.sin(), self.value.cos())
    }

    fn cos(self) -> Self {
        self.chain(self.value.cos(), -self.value.sin())
    }
}
// ANCHOR_END: chain

impl<T: Real> Scalar for Dual<T> {
    const ZERO: Self = Self::constant(T::ZERO);
    const ONE: Self = Self::constant(T::ONE);
}

/// `(3 + 2 ε)`, or only `3` if the slope is zero.
impl<T: Real> fmt::Display for Dual<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.slope == T::ZERO {
            return fmt::Display::fmt(&self.value, f);
        }
        f.write_str("(")?;
        write_terms(f, [(self.value, ""), (self.slope, "ε")])?;
        f.write_str(")")
    }
}

// ANCHOR: derivative
/// The derivative of a function at `x`.
///
/// The number type of `x` is free, so the derivative of a derivative works as well:
///
/// ```
/// use bladeworks::dual::derivative;
///
/// // The second derivative of x³ is 6x.
/// assert_eq!(derivative(|x| derivative(|y| y * y * y, x), 2.0), 12.0);
/// ```
pub fn derivative<T: Real>(f: impl Fn(Dual<T>) -> Dual<T>, x: T) -> T {
    f(Dual::variable(x)).slope
}
// ANCHOR_END: derivative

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

// ANCHOR: partials
/// The slopes of a function of several variables, one after the other.
pub fn partials<const N: usize>(
    f: impl Fn([Dual; N]) -> Dual,
    at: [f64; N],
) -> [f64; N] {
    std::array::from_fn(|i| {
        let mut point = at.map(Dual::constant);
        point[i].slope = 1.0;
        f(point).slope
    })
}
// ANCHOR_END: partials

// ANCHOR: second
/// All second derivatives of a function of several variables.
pub fn second_partials<const N: usize>(
    f: impl Fn([Dual<Dual>; N]) -> Dual<Dual>,
    at: [f64; N],
) -> [[f64; N]; N] {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            // The outer slope belongs to the variable i, the inner one to j.
            let mut point = at.map(Dual::from);
            point[i].slope = Dual::ONE;
            point[j].value.slope = 1.0;
            f(point).slope.slope
        })
    })
}
// ANCHOR_END: second

// ANCHOR: newton
/// A root of `f` near `start`, by Newton's method.
///
/// `None` if the steps do not settle within 50 rounds, or if a tangent is level and
/// never comes down to zero.
pub fn find_root(f: impl Fn(Dual) -> Dual, start: f64) -> Option<f64> {
    let mut x = start;
    for _ in 0..50 {
        let y = f(Dual::variable(x));
        if y.value == 0.0 {
            return Some(x);
        }
        // Follow the tangent down to zero.
        let step = y.value / y.slope;
        x -= step;
        if !x.is_finite() {
            return None;
        }
        // Each step squares the error, so after a tiny one there is nothing left to do.
        if step.abs() <= 1e-9 * x.abs().max(1.0) {
            return Some(x);
        }
    }
    None
}
// ANCHOR_END: newton

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra;
    use crate::blade::Blade;
    use crate::multivector::Multivector;
    use crate::random::Random;
    use crate::{Approx, assert_close};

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

    // ANCHOR: same_algebra
    algebra! {
        /// One basis vector, with the square 0.
        Tiny: [eps = 0]
    }

    #[test]
    fn dual_numbers_are_a_geometric_algebra() {
        let pair = |x: Dual| {
            let terms = [(Blade::SCALAR, x.value), (Blade::vector(0), x.slope)];
            terms.into_iter().collect::<Multivector<Tiny>>()
        };
        let mut random = Random::new(61);
        for _ in 0..100 {
            let [a, b] = std::array::from_fn(|_| Dual {
                value: random.between(-1.0, 1.0),
                slope: random.between(-1.0, 1.0),
            });
            assert_eq!(pair(a + b), pair(a) + pair(b));
            assert_close!(pair(a * b), pair(a) * pair(b));
        }
    }
    // ANCHOR_END: same_algebra

    #[test]
    fn nested_dual_numbers_give_second_derivatives() {
        let second = |x| derivative(|x| derivative(|x| x.sin() / x, x), x);
        for x in [0.4_f64, 1.0, 2.5] {
            // (sin x / x)'' = -sin x / x - 2 cos x / x² + 2 sin x / x³
            let expected =
                -x.sin() / x - 2.0 * x.cos() / (x * x) + 2.0 * x.sin() / (x * x * x);
            assert_close!(second(x), expected);
        }
        let root = derivative(|x| derivative(|x| (x * x).sqrt().exp().ln(), x), 3.0);
        assert!(root.is_close(&0.0));
    }

    #[test]
    fn second_partials_form_a_symmetric_table() {
        let f = |[x, y]: [Dual<Dual>; 2]| x * x * y + y.sin();
        let [x, y] = [0.7_f64, -1.2];
        assert_eq!(
            partials(|[x, y]| x * x * y + y.sin(), [x, y])[0],
            2.0 * x * y
        );
        let expected = [[2.0 * y, 2.0 * x], [2.0 * x, -y.sin()]];
        assert_eq!(second_partials(f, [x, y]), expected);
    }

    #[test]
    fn the_order_treats_epsilon_as_a_tiny_positive_number() {
        let [zero, tiny, one] = [
            Dual::ZERO,
            Dual {
                value: 0.0,
                slope: 1.0,
            },
            Dual::ONE,
        ];
        assert!(zero < tiny && tiny < one && -tiny < zero);
        assert!(tiny < Dual::from(1e-300));
    }

    #[test]
    fn newton_finds_roots() {
        let root = find_root(|x| x * x - Dual::from(2.0), 1.0);
        assert_close!(root, Some(2.0_f64.sqrt()));
        assert_close!(find_root(Dual::sin, 3.0), Some(std::f64::consts::PI));
        // x² + 1 has no root, and the steps never settle.
        assert_eq!(find_root(|x| x * x + Dual::ONE, 0.5), None);
    }

    #[test]
    fn text_shows_a_slope_only_if_there_is_one() {
        assert_eq!(Dual::constant(3.0).to_string(), "3");
        assert_eq!(format!("{:.2}", Dual::variable(-0.5)), "(-0.50 + 1.00 ε)");
        let e12 = Multivector::<algebra::G2, Dual>::basis(0)
            * Multivector::basis(1)
            * Dual::variable(2.0);
        assert_eq!(e12.to_string(), "(2 + ε) e12");
    }

    #[test]
    fn the_gradient_of_the_squared_length_is_twice_the_vector() {
        let at = Vector2::new(1.5, -2.0);
        assert_close!(gradient(|x, y| x * x + y * y, at), 2.0 * at);
    }

    #[test]
    fn a_level_tangent_leads_nowhere() {
        // It would meet zero at infinity.
        assert_eq!(find_root(|x| x * x + Dual::ONE, 0.0), None);
        assert_eq!(find_root(|x| x * x * x, 0.0), Some(0.0));
    }
}
