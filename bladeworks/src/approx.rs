//! Comparing results that carry rounding errors (Volume 1, Chapter 2).

// ANCHOR: approx
/// Values that can be compared up to rounding errors.
pub trait Approx {
    /// The largest difference between corresponding components.
    fn deviation(&self, other: &Self) -> f64;

    /// Do the two values agree up to an absolute error of `1e-9`?
    fn is_close(&self, other: &Self) -> bool {
        self.deviation(other) <= 1e-9
    }
}

impl Approx for f64 {
    fn deviation(&self, other: &Self) -> f64 {
        (self - other).abs()
    }
}
// ANCHOR_END: approx

/// The largest of several deviations.
///
/// `f64::max` ignores `NaN`. Here it must win, or a wrong result would count as close.
pub(crate) fn largest(deviations: impl IntoIterator<Item = f64>) -> f64 {
    deviations.into_iter().fold(
        0.0,
        |max: f64, x| {
            if max.is_nan() || x <= max { max } else { x }
        },
    )
}

impl<T: Approx> Approx for Option<T> {
    fn deviation(&self, other: &Self) -> f64 {
        match (self, other) {
            (Some(a), Some(b)) => a.deviation(b),
            (None, None) => 0.0,
            _ => f64::INFINITY,
        }
    }
}

// ANCHOR: assert_close
/// Panics unless the two values are [close](Approx::is_close).
#[macro_export]
macro_rules! assert_close {
    ($left:expr, $right:expr $(,)?) => {{
        let (left, right) = (&$left, &$right);
        assert!(
            $crate::Approx::is_close(left, right),
            "values are not close:\n  left: {left:?}\n right: {right:?}"
        );
    }};
}
// ANCHOR_END: assert_close

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plane::{Even2, Vector2};
    use crate::rigid::Motor;
    use crate::space::{Rotor3, Vector3};
    use crate::{Multivector, algebra::G3};

    #[test]
    fn nothing_is_close_to_what_is_not_a_number() {
        assert_eq!(largest([1.0, 3.0, 2.0]), 3.0);
        assert!(largest([1.0, f64::NAN, 2.0]).is_nan());
        assert!(!f64::NAN.is_close(&f64::NAN));
        for broken in [Vector2::new(f64::NAN, 1.0), Vector2::new(1.0, f64::NAN)] {
            assert!(!broken.is_close(&broken));
        }
        let broken = Even2::new(1.0, f64::NAN);
        assert!(!broken.is_close(&broken));
        let broken = Multivector::<G3>::basis(1) * f64::NAN;
        assert!(!broken.is_close(&broken));
        let broken = Motor::from_parts(Rotor3::IDENTITY, Vector3::E1 * f64::NAN);
        assert!(!broken.is_close(&broken));
    }
}
