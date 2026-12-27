// harness: run
//! Two proofs that the Earth turns: a pendulum and a falling ball.
//!
//! Run with: `cargo run --example ch02_foucault`

use bladeworks::mechanics::{Motion, rk4_step};
use bladeworks::space::{Bivector3, Vector3};

const GRAVITY: f64 = 9.81;
/// One turn against the stars in 23 hours, 56 minutes and 4 seconds.
const EARTH_RATE: f64 = std::f64::consts::TAU / 86_164.0;

// ANCHOR: earth
/// The turning of the Earth, in the directions east, north and up of a place.
fn earth(latitude: f64) -> Bivector3 {
    let (sin, cos) = latitude.to_radians().sin_cos();
    let axis = Vector3::E2 * cos + Vector3::E3 * sin;
    axis.plane() * EARTH_RATE
}
// ANCHOR_END: earth

// ANCHOR: pendulum
/// The last time the bob is farthest to the east, and the direction there, in degrees.
fn foucault(latitude: f64, length: f64, minutes: u32) -> (f64, f64) {
    let rate = earth(latitude);
    let swing = |bob: Motion<Vector3>| {
        let pull = bob.position * (-GRAVITY / length);
        let sideways = bob.velocity.contract(rate) * -2.0;
        let sum = pull + sideways;
        Motion {
            position: bob.velocity,
            // The rope holds the bob: only the horizontal part counts.
            velocity: Vector3 { z: 0.0, ..sum },
        }
    };
    let mut bob = Motion {
        position: Vector3::E1 * 3.0,
        velocity: Vector3::default(),
    };
    let dt = 0.02;
    let steps = minutes * 60 * 50;
    // Look for the farthest point of the last swing.
    let period = std::f64::consts::TAU * (length / GRAVITY).sqrt();
    let mut farthest = (0.0, Vector3::default());
    for step in 1..=steps {
        bob = rk4_step(bob, dt, swing);
        let is_last = f64::from(steps - step) * dt < period;
        let is_farther = bob.position.length() > farthest.1.length();
        if is_last && bob.position.x > 0.0 && is_farther {
            farthest = (f64::from(step) * dt, bob.position);
        }
    }
    let (time, Vector3 { x, y, .. }) = farthest;
    (time, y.atan2(x).to_degrees())
}
// ANCHOR_END: pendulum

// ANCHOR: tower
/// Where a ball lands that falls from a height, in millimeters east and north.
fn drop(latitude: f64, height: f64) -> [f64; 2] {
    let rate = earth(latitude);
    let fall = |ball: Motion<Vector3>| Motion {
        position: ball.velocity,
        velocity: Vector3::E3 * -GRAVITY + ball.velocity.contract(rate) * -2.0,
    };
    let start = Motion {
        position: Vector3::E3 * height,
        velocity: Vector3::default(),
    };
    let time = (2.0 * height / GRAVITY).sqrt();
    let end = (0..1000).fold(start, |ball, _| rk4_step(ball, time / 1000.0, fall));
    [end.position.x, end.position.y].map(|x| x * 1000.0)
}
// ANCHOR_END: tower

fn main() {
    // ANCHOR: report
    println!("a pendulum of 67 m, after one hour");
    println!("latitude   computed   formula");
    for latitude in [90.0, 48.85, 0.0, -33.9_f64] {
        let (time, turned) = foucault(latitude, 67.0, 60);
        let formula = -EARTH_RATE * time * latitude.to_radians().sin();
        // Adding 0.0 removes the sign of a zero.
        let formula = formula.to_degrees() + 0.0;
        println!("{latitude:7.2}°   {turned:7.2}°   {formula:7.2}°");
    }

    let [east, north] = drop(53.1, 110.0);
    let time = (2.0 * 110.0 / GRAVITY).sqrt();
    let formula =
        EARTH_RATE * GRAVITY * time.powi(3) * 53.1_f64.to_radians().cos() / 3.0;
    println!("\na ball that falls 110 m, at 53.1° north");
    println!("east  {east:.2} mm, formula {:.2} mm", formula * 1000.0);
    println!("north {north:.3} mm");
    // ANCHOR_END: report
}
