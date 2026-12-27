#![doc = include_str!("../README.md")]

pub mod algebra;
pub mod approx;
pub mod blade;
mod display;
pub mod dual;
pub mod mechanics;
pub mod multivector;
pub mod plane;
pub mod random;
pub mod scalar;
pub mod space;

pub use algebra::Algebra;
pub use approx::Approx;
pub use blade::Blade;
pub use dual::Dual;
pub use multivector::Multivector;
pub use scalar::{Real, Scalar};
