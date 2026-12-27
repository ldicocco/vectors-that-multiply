// harness: compile-fail E0308
//! A vector and a number cannot be added.

use bladeworks::plane::Vector2;

pub fn shifted(position: Vector2) -> Vector2 {
    position + 1.0
}
