// harness: compile-fail E0599
//! Projective space has a basis vector with the square 0, and so no dual.

use bladeworks::Multivector;
use bladeworks::algebra::Pga3;

pub fn perpendicular(plane: Multivector<Pga3>) -> Multivector<Pga3> {
    plane.dual()
}
