#![doc = include_str!("../README.md")]

pub mod adjust;
pub mod algebra;
pub mod approx;
pub mod batch;
pub mod blade;
pub mod calculus;
pub mod camera;
pub mod cga3;
mod display;
pub mod dual;
pub mod exact;
pub mod fields;
pub mod fit;
// Its lines are laid out by the generator.
#[rustfmt::skip]
pub mod generated;
pub mod grid;
pub mod lagrange;
pub mod least_squares;
pub mod linear;
pub mod linkage;
pub mod mechanics;
pub mod mesh;
pub mod modes;
pub mod multivector;
pub mod orbit;
pub mod path;
pub mod pga2;
pub mod pga3;
pub mod phase;
pub mod plane;
pub mod qubit;
pub mod random;
pub mod rigid;
pub mod round;
pub mod satellite;
pub mod scalar;
pub mod screws;
pub mod space;
pub mod spacetime;
pub mod sparse;
pub mod spinor;
pub mod strings;
pub mod subspace;
pub mod symbolic;
pub mod table;
pub mod tape;
pub mod versor;

pub use algebra::Algebra;
pub use approx::Approx;
pub use blade::Blade;
pub use dual::Dual;
pub use linear::LinearMap;
pub use multivector::Multivector;
pub use scalar::{Real, Scalar};
pub use versor::Versor;
