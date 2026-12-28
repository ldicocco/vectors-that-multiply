//! Many slopes from one evaluation: automatic differentiation backward (Volume 4,
//! Chapter 13).

use std::cell::RefCell;
use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};
use std::ptr;

use crate::scalar::{Real, Scalar};

// ANCHOR: tape
/// A record of all calculations with some numbers, in their order.
///
/// ```
/// use bladeworks::tape::Tape;
///
/// let tape = Tape::default();
/// let (x, y) = (tape.variable(3.0), tape.variable(4.0));
/// let z = x * y + x;
/// assert_eq!(z.value, 15.0);
/// // The slopes for all variables at once.
/// let slopes = z.slopes();
/// assert_eq!((slopes.of(x), slopes.of(y)), (5.0, 3.0));
/// ```
#[derive(Debug, Default)]
pub struct Tape {
    steps: RefCell<Vec<Step>>,
}

/// From which earlier results a number was calculated, and how fast it changes with
/// them.
type Step = [Option<(usize, f64)>; 2];

/// A number that knows its place on a tape. Constants have none.
#[derive(Clone, Copy, Debug)]
pub struct Tracked<'t> {
    /// The number itself.
    pub value: f64,
    place: Option<(&'t Tape, usize)>,
}

impl Tape {
    /// A number whose slope will be asked for.
    pub fn variable(&self, value: f64) -> Tracked<'_> {
        self.record(value, [None, None])
    }

    /// How many results have been recorded.
    pub fn len(&self) -> usize {
        self.steps.borrow().len()
    }

    /// Has nothing been recorded?
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn record(&self, value: f64, step: Step) -> Tracked<'_> {
        let mut steps = self.steps.borrow_mut();
        steps.push(step);
        Tracked {
            value,
            place: Some((self, steps.len() - 1)),
        }
    }
}

impl<'t> Tracked<'t> {
    /// A number that never changes.
    pub const fn constant(value: f64) -> Self {
        Self { value, place: None }
    }

    /// The place on the tape, without the tape.
    fn index(self) -> Option<usize> {
        self.place.map(|(_, index)| index)
    }

    /// The result of a calculation with `self` and `other`, and its slopes for both.
    ///
    /// # Panics
    ///
    /// If the two belong to different tapes.
    fn with(self, other: Self, value: f64, [a, b]: [f64; 2]) -> Self {
        let Some((tape, _)) = self.place.or(other.place) else {
            return Self::constant(value);
        };
        let is_shared = other.place.is_none_or(|(second, _)| ptr::eq(tape, second));
        assert!(is_shared, "both numbers need the same tape");
        let parent = |x: Self, slope| x.index().map(|place| (place, slope));
        tape.record(value, [parent(self, a), parent(other, b)])
    }

    /// The result of a function of `self`, and its derivative.
    fn chain(self, value: f64, derivative: f64) -> Self {
        self.with(Self::constant(0.0), value, [derivative, 0.0])
    }
}
// ANCHOR_END: tape

// ANCHOR: product
impl Mul for Tracked<'_> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        // Zeros are frequent in multivectors, and they have nothing to tell.
        if [self, rhs].contains(&Self::ZERO) {
            return Self::ZERO;
        }
        self.with(rhs, self.value * rhs.value, [rhs.value, self.value])
    }
}
// ANCHOR_END: product

// ANCHOR: slopes
/// The slopes of one result for all numbers on the tape.
#[derive(Clone, Debug)]
pub struct Slopes(Vec<f64>);

impl Tracked<'_> {
    /// Walks back over the tape, and hands the slope of every result on to those from
    /// which it was calculated.
    pub fn slopes(self) -> Slopes {
        let Some((tape, end)) = self.place else {
            return Slopes(Vec::new());
        };
        let steps = tape.steps.borrow();
        let mut slopes = vec![0.0; end + 1];
        slopes[end] = 1.0;
        for (i, step) in steps[..=end].iter().enumerate().rev() {
            for &(parent, factor) in step.iter().flatten() {
                slopes[parent] += factor * slopes[i];
            }
        }
        Slopes(slopes)
    }
}

impl Slopes {
    /// The slope for one of the variables.
    pub fn of(&self, variable: Tracked) -> f64 {
        let slope = variable.index().and_then(|i| self.0.get(i));
        slope.copied().unwrap_or(0.0)
    }
}
// ANCHOR_END: slopes

impl From<f64> for Tracked<'_> {
    fn from(value: f64) -> Self {
        Self::constant(value)
    }
}

/// Equal numbers have the same value *and* the same place on the tape.
///
/// A variable that happens to be 0 is not the constant 0. Products of multivectors
/// leave out everything that is equal to zero, and its slope would be lost.
impl PartialEq for Tracked<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.index() == other.index()
    }
}

/// Compares the values. If they agree but the places do not, there is no order.
impl PartialOrd for Tracked<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let order = self.value.partial_cmp(&other.value)?;
        (order.is_ne() || self == other).then_some(order)
    }
}

impl fmt::Display for Tracked<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(f)
    }
}

impl Add for Tracked<'_> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        // Adding the constant zero changes nothing.
        if self == Self::ZERO {
            rhs
        } else if rhs == Self::ZERO {
            self
        } else {
            self.with(rhs, self.value + rhs.value, [1.0, 1.0])
        }
    }
}

impl AddAssign for Tracked<'_> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Neg for Tracked<'_> {
    type Output = Self;

    fn neg(self) -> Self {
        self.chain(-self.value, -1.0)
    }
}

impl Sub for Tracked<'_> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self.with(rhs, self.value - rhs.value, [1.0, -1.0])
    }
}

impl Div for Tracked<'_> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        let value = self.value / rhs.value;
        self.with(rhs, value, [1.0 / rhs.value, -value / rhs.value])
    }
}

impl Scalar for Tracked<'_> {
    const ZERO: Self = Self::constant(0.0);
    const ONE: Self = Self::constant(1.0);
}

impl Real for Tracked<'_> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Multivector;
    use crate::algebra::G3;
    use crate::dual::partials;
    use crate::random::Random;

    // ANCHOR: test
    /// Something with all operations, for any type of numbers.
    fn formula<T: Real>([a, b, c, d]: [T; 4]) -> T {
        let x = Multivector::<G3, T>::basis(0) * a + Multivector::basis(1) * b;
        let y = Multivector::<G3, T>::basis(2) * c + Multivector::from(d);
        let product = (x * y * x).scalar_product(y + x);
        let mut sum = (a * a + T::ONE).sqrt() - (b / (c * c + T::ONE)).sin();
        sum += product * (-d).exp() + (d * d + T::ONE).ln().cos();
        sum
    }

    #[test]
    fn backward_and_forward_give_the_same_slopes() {
        let mut random = Random::new(130);
        for _ in 0..100 {
            let at: [f64; 4] = std::array::from_fn(|_| random.between(-2.0, 2.0));
            let tape = Tape::default();
            let variables = at.map(|x| tape.variable(x));
            let slopes = formula(variables).slopes();
            let backward = variables.map(|x| slopes.of(x));
            let forward = partials(formula, at);
            for (b, f) in backward.iter().zip(forward) {
                assert!((b - f).abs() < 1e-9 * (1.0 + f.abs()), "{b} and {f}");
            }
        }
    }
    // ANCHOR_END: test

    #[test]
    fn constants_leave_no_trace() {
        let tape = Tape::default();
        let x = tape.variable(2.0);
        let y = Tracked::from(3.0) * Tracked::from(4.0) + Tracked::ZERO;
        assert_eq!((y.value, y.slopes().of(x)), (12.0, 0.0));
        assert_eq!((x * Tracked::ZERO).slopes().of(x), 0.0);
        assert_eq!(tape.len(), 1);
        // The same variable twice.
        assert_eq!((x * x).slopes().of(x), 4.0);
        assert_eq!((x - Tracked::from(3.0)).value, -1.0);
    }

    #[test]
    fn a_variable_that_is_zero_keeps_its_slope() {
        let tape = Tape::default();
        let [x, y] = [0.0, 3.0].map(|value| tape.variable(value));
        let [a, b] = [x, y].map(|z| Multivector::<G3, _>::basis(0) * z);
        let product = (a * b).scalar();
        assert_eq!((product.value, product.slopes().of(x)), (0.0, 3.0));
        // Without any size there is still no inverse.
        assert!(a.inverse().is_none());
    }

    #[test]
    #[should_panic(expected = "the same tape")]
    fn two_tapes_do_not_mix() {
        let tapes = [Tape::default(), Tape::default()];
        let [x, y] = [&tapes[0], &tapes[1]].map(|tape| tape.variable(1.0));
        let _ = x + y;
    }
}
