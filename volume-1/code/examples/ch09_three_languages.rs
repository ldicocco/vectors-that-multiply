// harness: run
//! One rotation in three languages: rotor, quaternion and matrix.
//!
//! Run with: `cargo run --example ch09_three_languages`

use bladeworks::assert_close;
use bladeworks::space::{Rotor3, Vector3};

// ANCHOR: quaternion
/// Hamilton's product, as it stands in the textbooks.
fn hamilton([a, b, c, d]: [f64; 4], [w, x, y, z]: [f64; 4]) -> [f64; 4] {
    [
        a * w - b * x - c * y - d * z,
        a * x + b * w + c * z - d * y,
        a * y - b * z + c * w + d * x,
        a * z + b * y - c * x + d * w,
    ]
}
// ANCHOR_END: quaternion

fn main() {
    // ANCHOR: compare
    let axis = Vector3::new(1.0, 1.0, 1.0);
    let rotor = Rotor3::new(axis.plane(), 120.0_f64.to_radians()).expect("not zero");

    println!("rotor:      {rotor:.3}");
    println!("quaternion: {:.3?}", rotor.to_quaternion());
    println!("matrix:");
    for row in rotor.to_matrix() {
        // Adding 0.0 turns a rounded -0 into 0.
        let cells = row.map(|cell| format!("{:.0}", cell.round() + 0.0));
        println!("  {}", cells.join(" "));
    }
    println!("e1 goes to {:.3}", rotor.rotate(Vector3::E1));
    // ANCHOR_END: compare

    // ANCHOR: compose
    let other = Rotor3::new(Vector3::E2.plane(), 0.7).expect("not zero");
    let by_rotors = (other * rotor).to_quaternion();
    let by_quaternions = hamilton(other.to_quaternion(), rotor.to_quaternion());
    for (r, q) in by_rotors.into_iter().zip(by_quaternions) {
        assert_close!(r, q);
    }
    println!("composition agrees: {by_quaternions:.3?}");
    // ANCHOR_END: compose
}
