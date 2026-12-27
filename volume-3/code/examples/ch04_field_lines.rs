// harness: run
//! Do magnetic field lines close?
//!
//! Run with: `cargo run --example ch04_field_lines`

use bladeworks::fields::{field_line, ring, split, static_field};
use bladeworks::space::Vector3;
use std::f64::consts::TAU;

// ANCHOR: field
/// The magnetic field of a ring with the current 1, and of a wire along its axis.
fn magnetic(wire: f64) -> impl Fn(Vector3) -> Vector3 {
    let ring = ring(1.0, Vector3::default(), [Vector3::E1, Vector3::E2], 90);
    move |at| {
        let [_, b] = split(static_field(&ring, at));
        // A long straight wire has a formula: i / 2πr, around the wire.
        let from_wire = Vector3::new(at.x, at.y, 0.0);
        let around = Vector3::E3.cross(from_wire);
        b + around * (wire / (TAU * from_wire.length_squared()))
    }
}
// ANCHOR_END: field

// ANCHOR: returns
/// Where a line comes back up through the plane of the ring, the first `count` times.
fn returns(wire: f64, count: usize) -> Vec<Vector3> {
    let line = field_line(magnetic(wire), Vector3::E1 * 0.6, 0.02);
    let steps = line.scan(Vector3::E1 * 0.6, |before, x| {
        Some((std::mem::replace(before, x), x))
    });
    steps
        .filter(|(a, b)| a.z < 0.0 && b.z >= 0.0)
        .map(|(a, b)| a + (b - a) * (a.z / (a.z - b.z)))
        .take(count)
        .collect()
}
// ANCHOR_END: returns

fn main() {
    // ANCHOR: main
    println!("current in the wire   returns to: distance, angle around the axis");
    for wire in [0.0, 0.1, 0.3] {
        let places = returns(wire, 4).into_iter().map(|x| {
            let angle = x.y.atan2(x.x).to_degrees().round();
            let angle = (angle + 0.0).rem_euclid(360.0);
            format!("{:.3}, {:3.0}°", x.length(), angle)
        });
        let places: Vec<String> = places.collect();
        println!("{wire:19.1}   {}", places.join("   "));
    }
    // ANCHOR_END: main
}
