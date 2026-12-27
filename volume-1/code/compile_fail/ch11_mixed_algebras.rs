// harness: compile-fail E0308
//! A multivector of spacetime is not a multivector of space.

use bladeworks::Multivector;
use bladeworks::algebra::{G3, Sta};

fn length_squared(vector: Multivector<G3>) -> f64 {
    (vector * vector).scalar()
}

pub fn nonsense(event: Multivector<Sta>) -> f64 {
    length_squared(event)
}
