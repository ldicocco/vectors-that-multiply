// harness: compile-fail E0423
//! A rotor cannot be put together from any four numbers.

use bladeworks::space::{Even3, Rotor3, Vector3};

fn main() {
    // ANCHOR: private
    // Four numbers, but not a rotation: this one would also stretch.
    let stretched = Rotor3(Even3::from(2.0));
    println!("{}", stretched.rotate(Vector3::E1));
    // ANCHOR_END: private
}
