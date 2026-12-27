// harness: run
//! The string of a pendulum is slowly pulled in: the area in the phase plane stays.
//!
//! Run with: `cargo run --example ch19_slow_change`

use bladeworks::mechanics::Motion;
use bladeworks::plane::{Vector2, polygon_area};

// ANCHOR: pull
/// The square of the frequency grows evenly from 1 to 4 during `duration`.
fn square(time: f64, duration: f64) -> f64 {
    1.0 + 3.0 * (time / duration).clamp(0.0, 1.0)
}

/// The states of 200 oscillators that start on a circle, after the change.
fn after(duration: f64) -> Vec<Vector2> {
    let dt = 0.01;
    let steps = (duration / dt).round() as u32;
    let circle = (0..200).map(|i| {
        let (sin, cos) = (std::f64::consts::TAU * f64::from(i) / 200.0).sin_cos();
        Motion {
            position: cos,
            velocity: sin,
        }
    });
    circle
        .map(|start| {
            let end = (0..steps).fold(start, |state, step| {
                let time = (f64::from(step) + 0.5) * dt;
                state.leapfrog(dt, |x| -square(time, duration) * x)
            });
            Vector2::new(end.position, end.velocity)
        })
        .collect()
}
// ANCHOR_END: pull

fn main() {
    // ANCHOR: report
    println!("duration   area / 2π   energy, least and largest   energy / frequency");
    for duration in [0.1, 1.0, 10.0, 100.0] {
        let states = after(duration);
        let energies = states.iter().map(|s| (s.y * s.y + 4.0 * s.x * s.x) / 2.0);
        let least = energies.clone().fold(f64::INFINITY, f64::min);
        let largest = energies.fold(0.0, f64::max);
        println!(
            "{duration:8}   {:9.4}   {least:11.3} {largest:11.3}      {:6.3} {:6.3}",
            polygon_area(&states).xy / std::f64::consts::TAU,
            least / 2.0,
            largest / 2.0,
        );
    }
    // ANCHOR_END: report
}
