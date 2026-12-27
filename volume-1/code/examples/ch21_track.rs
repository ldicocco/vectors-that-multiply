// harness: run
//! A railway curve that begins abruptly, and one that begins gently.
//!
//! Run with: `cargo run --example ch21_track`

use bladeworks::calculus::Moment;
use bladeworks::space::Bivector3;
use bladeworks::{Dual, Real};

type Number = Dual<Dual>;

// ANCHOR: curves
/// The radius of the curve, and the length of the gentle beginning, in meters.
const RADIUS: f64 = 400.0;
const LENGTH: f64 = 60.0;

/// Straight on, then at once a circle that touches the straight line.
fn abrupt(x: Number) -> [Number; 3] {
    let zero = Number::from(0.0);
    let radius = Number::from(RADIUS);
    let y = if x < zero {
        zero
    } else {
        radius - (radius * radius - x * x).sqrt()
    };
    [x, y, zero]
}

/// Straight on, then a cubic parabola, whose bend grows with the distance.
fn gentle(x: Number) -> [Number; 3] {
    let zero = Number::from(0.0);
    let y = if x < zero {
        zero
    } else {
        x * x * x / Number::from(6.0 * RADIUS * LENGTH)
    };
    [x, y, zero]
}
// ANCHOR_END: curves

fn main() -> Result<(), &'static str> {
    // ANCHOR: ride
    // The train goes at 72 km/h.
    let speed: f64 = 20.0;
    let sideways = |curve: fn(Number) -> [Number; 3], x: f64| {
        let curvature = Moment::of(curve, x).curvature()?;
        Some(speed.powi(2) * curvature.inner(Bivector3::E12))
    };
    println!("     x   sideways acceleration (m/s²)");
    println!("         abrupt   gentle");
    for x in [-20.0, -0.1, 0.1, 20.0, 40.0, 60.0] {
        let abrupt = sideways(abrupt, x).ok_or("the train stands")?;
        let gentle = sideways(gentle, x).ok_or("the train stands")?;
        println!("{x:6.1}   {abrupt:5.3}    {gentle:5.3}");
    }
    // ANCHOR_END: ride

    // ANCHOR: speed
    // The curvature belongs to the track, not to the ride: go twice as fast,
    // or speed up on the way, and it is the same.
    let twice = |t: Number| gentle(Number::from(2.0) * t);
    let hasty = |t: Number| gentle(t * t);
    println!("\ncurvature at x = 36");
    for moment in [
        Moment::of(gentle, 36.0),
        Moment::of(twice, 18.0),
        Moment::of(hasty, 6.0),
    ] {
        let curvature = moment.curvature().ok_or("no velocity")?;
        println!("speed {:4.1}: {curvature:.6}", moment.velocity.length());
    }
    // ANCHOR_END: speed
    Ok(())
}
