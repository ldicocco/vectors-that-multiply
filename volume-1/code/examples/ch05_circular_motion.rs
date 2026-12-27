// harness: run
//! Circular motion without sines: velocity and acceleration by multiplication.
//!
//! Run with: `cargo run --example ch05_circular_motion`

use std::f64::consts::TAU;

use bladeworks::plane::{Bivector2, Even2, Vector2};

fn main() {
    // ANCHOR: station
    // The International Space Station: about 6790 km from the center of the Earth,
    // one turn in about 92.9 minutes.
    let start = 6.79e6 * Vector2::E1;
    let omega = TAU / (92.9 * 60.0) * Bivector2::I;

    let position = |t: f64| start * Even2::from(omega * t).exp();
    let velocity = |t: f64| position(t) * omega;
    let acceleration = |t: f64| velocity(t) * omega;
    // ANCHOR_END: station

    // ANCHOR: report
    let t = 600.0;
    println!("after 10 minutes: {:.0} m", position(t));
    println!("speed:        {:.0} m/s", velocity(t).length());
    println!("acceleration: {:.2} m/s²", acceleration(t).length());

    // Check the formulas against small differences of the position.
    let h = 0.01;
    let measured = (position(t + h) - position(t - h)) / (2.0 * h);
    println!("v by formula:    {:.3} m/s", velocity(t));
    println!("v by difference: {measured:.3} m/s");
    // The acceleration points back to the center.
    println!("a · x / |a||x| = {:.3}", {
        let (a, x) = (acceleration(t), position(t));
        a.dot(x) / (a.length() * x.length())
    });
    // ANCHOR_END: report
}
