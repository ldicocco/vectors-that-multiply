// harness: run
//! Kepler's second law: a planet sweeps equal areas in equal times.
//!
//! Run with: `cargo run --example ch03_equal_areas`

use std::f64::consts::PI;

use bladeworks::plane::{Bivector2, Vector2};

/// The Sun's pull, in astronomical units and years: `G M = 4 π²`.
fn acceleration(position: Vector2) -> Vector2 {
    let distance = position.length();
    -4.0 * PI * PI * position / distance.powi(3)
}

fn main() {
    // ANCHOR: orbit
    // A comet-like orbit: closest to the Sun at 0.5 AU, and fast there.
    let mut position = Vector2::new(0.5, 0.0);
    let mut velocity = Vector2::new(0.0, 10.5);
    let steps_per_row = 1000;
    let dt = 0.1 / f64::from(steps_per_row);

    println!("time   distance   speed   area swept");
    for row in 1..=8 {
        let mut swept = Bivector2::default();
        for _ in 0..steps_per_row {
            // Kick: the velocity changes toward the Sun.
            velocity += acceleration(position) * dt;
            // Drift: the planet moves on a straight line.
            let next = position + velocity * dt;
            swept += position.wedge(next) / 2.0;
            position = next;
        }
        let time = f64::from(row) * 0.1;
        println!(
            "{time:.1} y   {:.3} AU   {:5.2}   {:.6} AU²",
            position.length(),
            velocity.length(),
            swept.xy
        );
    }
    // ANCHOR_END: orbit
}
