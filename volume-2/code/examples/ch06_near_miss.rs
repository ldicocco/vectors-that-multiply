// harness: run
//! A comet that almost hits the center, in ordinary variables and as an oscillator.
//!
//! Run with: `cargo run --example ch06_near_miss`

use bladeworks::mechanics::{Motion, rk4_step};
use bladeworks::orbit::{Root, State};
use bladeworks::space::Vector3;
use std::f64::consts::{FRAC_PI_2, SQRT_2, TAU};

// ANCHOR: direct
/// The comet after a time, by equal steps in ordinary variables.
fn direct(start: State, time: f64, steps: u32, extra: Vector3) -> Vector3 {
    let start = Motion {
        position: start.position,
        velocity: start.velocity,
    };
    let dt = time / f64::from(steps);
    let change = |Motion { position, velocity }: Motion<Vector3>| Motion {
        position: velocity,
        velocity: extra - position * position.length().powi(-3),
    };
    (0..steps)
        .fold(start, |state, _| rk4_step(state, dt, change))
        .position
}
// ANCHOR_END: direct

fn main() -> Result<(), &'static str> {
    // ANCHOR: comet
    // Farthest from the center: distance 2, closest distance 0.001, k = 1.
    let (closest, farthest): (f64, f64) = (0.001, 1.999);
    let start = State {
        position: Vector3::E1 * -farthest,
        velocity: Vector3::E2 * -(closest / farthest).sqrt(),
    };
    println!("one revolution in ordinary variables");
    for steps in [1_000, 10_000, 100_000, 1_000_000] {
        let end = direct(start, TAU, steps, Vector3::default());
        let error = (end - start.position).length();
        println!("{steps:9} steps: error {error:.0e}");
    }
    // ANCHOR_END: comet

    // ANCHOR: root
    println!("\none revolution of the square root");
    let root = Root::of(start, 1.0).ok_or("at the center")?;
    for steps in [10, 100, 1_000] {
        let ds = TAU / f64::from(steps);
        let end = (0..steps).fold(root, |root, _| {
            rk4_step(root, ds, |root| root.change(Vector3::default()))
        });
        let error = (end.state().position - start.position).length();
        println!("{steps:9} steps: error {error:.0e}");
    }
    let end = root.advance(TAU);
    let exact = (end.state().position - start.position).length() < 1e-12;
    println!(
        "   1 exact step: error below 1e-12: {exact}, time {:.6}",
        end.time
    );
    // ANCHOR_END: root

    // ANCHOR: wind
    println!("\nwith a constant wind");
    let wind = Vector3::new(0.0, 0.002, 0.001);
    let blown = |steps: u32| {
        let ds = TAU / f64::from(steps);
        (0..steps).fold(root, |root, _| rk4_step(root, ds, |root| root.change(wind)))
    };
    let best = blown(10_000);
    let reference = best.state().position;
    for steps in [100, 1_000] {
        let error = (blown(steps).state().position - reference).length();
        println!("{steps:9} steps of the root: error {error:.0e}");
    }
    for steps in [100_000, 1_000_000] {
        let error = (direct(start, best.time, steps, wind) - reference).length();
        println!("{steps:9} ordinary steps:    error {error:.0e}");
    }
    // ANCHOR_END: wind

    // ANCHOR: collision
    println!("\na fall into the center");
    let falling = State {
        position: Vector3::E1,
        velocity: Vector3::default(),
    };
    let root = Root::of(falling, 1.0).ok_or("at the center")?;
    // The oscillator's quarter period is one fall.
    let fall = FRAC_PI_2 * SQRT_2;
    for i in 0..=6 {
        let s = fall * f64::from(i) / 3.0;
        let now = root.advance(s);
        // Rounding before adding 0.0 removes the sign of a tiny negative number.
        let (time, u) = (now.time, (now.value.scalar * 1e4).round() / 1e4 + 0.0);
        let x = now.state().position.x;
        println!("s = {s:.3}   t = {time:.4}   U = {u:7.4}   x = {x:.4}");
    }
    // ANCHOR_END: collision
    Ok(())
}
