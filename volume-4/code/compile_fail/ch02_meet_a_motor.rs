// harness: compile-fail E0277
use bladeworks::rigid::{Meet, Motor, Plane};
use bladeworks::space::Vector3;

// ANCHOR: meet
pub fn confused(motor: Motor) {
    let wall = Plane::through(Vector3::E1 * 20.0, Vector3::E1);
    let mark = wall.meet(motor);
}
// ANCHOR_END: meet
