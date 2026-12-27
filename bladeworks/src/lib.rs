#![doc = include_str!("../README.md")]

pub mod algebra;
pub mod approx;
pub mod blade;
pub mod calculus;
pub mod cga3;
mod display;
pub mod dual;
pub mod linear;
pub mod mechanics;
pub mod multivector;
pub mod orbit;
pub mod pga2;
pub mod pga3;
pub mod plane;
pub mod random;
pub mod scalar;
pub mod space;
pub mod subspace;
pub mod table;
pub mod versor;

pub use algebra::Algebra;
pub use approx::Approx;
pub use blade::Blade;
pub use dual::Dual;
pub use linear::LinearMap;
pub use multivector::Multivector;
pub use scalar::{Real, Scalar};
pub use versor::Versor;
