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
