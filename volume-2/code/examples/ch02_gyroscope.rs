// harness: run
//! From the readings of a gyroscope to an attitude, right and wrong.
//!
//! Run with: `cargo run --example ch02_gyroscope`

use bladeworks::random::Random;
use bladeworks::space::{Bivector3, Rotor3};

// ANCHOR: attitude
/// The true attitude of a device that somebody turns in the hand.
fn attitude(t: f64) -> Rotor3 {
    Rotor3::exp(Bivector3::E12 * (1.2 * t.sin()))
        * Rotor3::exp(Bivector3::E23 * (0.8 * (1.7 * t).sin()))
        * Rotor3::exp(Bivector3::E31 * (0.3 * t))
}

/// What a gyroscope reads: the rate of turning, in the directions of the device.
fn reading(t: f64) -> Bivector3 {
    let h = 1e-4;
    let turn = attitude(t - h).inverse() * attitude(t + h);
    turn.log() / (2.0 * h)
}
// ANCHOR_END: attitude

fn main() {
    // ANCHOR: integrate
    /// How many degrees apart two attitudes are.
    fn apart(a: Rotor3, b: Rotor3) -> f64 {
        (a.inverse() * b).log().area().to_degrees()
    }

    // One hundred samples per second, taken in the middle of each interval.
    let dt = 0.01;
    let mut random = Random::new(2);
    let start = attitude(0.0);
    let (mut body, mut space, mut real) = (start, start, start);
    println!("time   R := R step   R := step R   with a real sensor");
    for sample in 0..6000_u32 {
        let t = f64::from(sample) * dt;
        if sample % 1000 == 0 {
            let [a, b, c] = [body, space, real].map(|r| apart(r, attitude(t)));
            println!("{t:4.0}   {a:9.3}°   {b:9.1}°   {c:9.2}°");
        }
        let rate = reading(t + dt / 2.0);
        body = body * Rotor3::exp(rate * dt);
        space = Rotor3::exp(rate * dt) * space;
        // A real sensor is noisy, and its zero is off by a hundredth of a degree per
        // second.
        let noise = random.vector3().plane() * 0.0002;
        let offset = Bivector3::E31 * 0.01_f64.to_radians();
        real = real * Rotor3::exp((rate + noise + offset) * dt);
    }
    // ANCHOR_END: integrate
}
