// harness: run
//! An orbit in space, what stays constant on it, and its shape.
//!
//! Run with: `cargo run --example ch05_ellipse`

use bladeworks::mechanics::{Motion, rk4_step};
use bladeworks::orbit::{Orbit, State};
use bladeworks::space::Vector3;

// ANCHOR: motion
const GRAVITY: f64 = 1.0;

/// The orbit after a time, by many small steps.
fn after(start: State, time: f64, steps: u32) -> State {
    let start = Motion {
        position: start.position,
        velocity: start.velocity,
    };
    let dt = time / f64::from(steps);
    let Motion { position, velocity } = (0..steps).fold(start, |state, _| {
        rk4_step(state, dt, |Motion { position, velocity }| Motion {
            position: velocity,
            velocity: position * (-GRAVITY / position.length().powi(3)),
        })
    });
    State { position, velocity }
}
// ANCHOR_END: motion

fn main() -> Result<(), &'static str> {
    // ANCHOR: constant
    let start = State {
        position: Vector3::new(1.0, 0.0, 0.5),
        velocity: Vector3::new(-0.3, 0.8, 0.2),
    };
    println!("time      r       h                              e");
    for time in [0.0, 2.0, 4.0, 6.0, 8.0] {
        let state = after(start, time, 4_000);
        let r = state.position.length();
        let (h, e) = (state.area_rate(), state.eccentricity(GRAVITY));
        println!("{time:3}  {r:7.4}   {h:.4}   {e:.4}");
    }
    // ANCHOR_END: constant

    // ANCHOR: shape
    let e = start.eccentricity(GRAVITY);
    let size = start.area_rate().area_squared() / GRAVITY;
    let worst = (0..100)
        .map(|i| after(start, 0.08 * f64::from(i), 1_000).position)
        .map(|x| (x.length() + e.dot(x) - size).abs())
        .fold(0.0, f64::max);
    println!("\nr + e·x = h²/k = {size:.4}, largest deviation {worst:.0e}");
    // ANCHOR_END: shape

    // ANCHOR: predict
    let (orbit, since) = Orbit::through(start, GRAVITY).ok_or("not an ellipse")?;
    println!(
        "half axis {:.4}, period {:.4}",
        orbit.half_axis(),
        orbit.period()
    );
    let formula = orbit.at(since + 100.0).ok_or("Kepler's equation")?;
    let steps = after(start, 100.0, 200_000);
    println!("at time 100, by formula: {:.6}", formula.position);
    println!("at time 100, by steps:   {:.6}", steps.position);
    // ANCHOR_END: predict
    Ok(())
}
