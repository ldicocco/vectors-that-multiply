// harness: run
//! Two coils and a uniform magnetic field: how far apart should they be?
//!
//! Run with: `cargo run --example ch04_coil`

use bladeworks::fields::{Source, ring, split, static_field};
use bladeworks::space::Vector3;
use std::f64::consts::PI;

// ANCHOR: coils
/// Two rings with the radius 1 and the current 1, at a distance along `e3`.
fn coils(distance: f64) -> Vec<Source> {
    let axes = [Vector3::E1, Vector3::E2];
    [-0.5, 0.5]
        .into_iter()
        .flat_map(|side| ring(1.0, Vector3::E3 * (side * distance), axes, 360))
        .collect()
}

/// The size of the magnetic field at a point.
fn strength(coils: &[Source], at: Vector3) -> f64 {
    let [_, b] = split(static_field(coils, at));
    b.length()
}
// ANCHOR_END: coils

// ANCHOR: bend
/// How the field bends at the center: the second difference along the axis.
fn bend(distance: f64) -> f64 {
    let coils = coils(distance);
    let along = |z| strength(&coils, Vector3::E3 * z);
    along(0.01) - 2.0 * along(0.0) + along(-0.01)
}

/// The distance for which the field does not bend, by halving an interval.
fn best_distance() -> f64 {
    let (mut near, mut far) = (0.5, 1.5);
    for _ in 0..30 {
        let middle = (near + far) / 2.0;
        // Coils that are too close have a hill at the center, others a valley.
        if bend(middle) < 0.0 {
            near = middle;
        } else {
            far = middle;
        }
    }
    near
}
// ANCHOR_END: bend

fn main() {
    // ANCHOR: table
    let places = [
        ("0.25 up", Vector3::E3 * 0.25),
        ("0.25 aside", Vector3::E1 * 0.25),
        ("0.5 up", Vector3::E3 * 0.5),
    ];
    println!("deviation from the field at the center, in percent");
    println!("distance   0.25 up   0.25 aside    0.5 up");
    for distance in [0.6, 0.8, 1.0, 1.2, 1.4] {
        let coils = coils(distance);
        let center = strength(&coils, Vector3::default());
        let [a, b, c] =
            places.map(|(_, at)| 100.0 * (strength(&coils, at) / center - 1.0));
        println!("{distance:8.1}   {a:7.2}   {b:10.2}   {c:7.2}");
    }
    println!("no bend at the distance {:.3}", best_distance());
    // ANCHOR_END: table

    // ANCHOR: real
    // A pair of coils in a physics lab: 130 turns, a radius of 15 cm, 1 ampere.
    let (turns, radius, current) = (130.0, 0.15, 1.0);
    let magnetic_constant = 4e-7 * PI;
    let center = strength(&coils(1.0), Vector3::default());
    let tesla = magnetic_constant * turns * current / radius * center;
    println!("\nin the lab: {:.3} mT", tesla * 1000.0);
    // ANCHOR_END: real
}
