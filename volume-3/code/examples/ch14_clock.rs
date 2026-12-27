// harness: run
//! An atomic clock: two short pulses with a long pause between them.
//!
//! Run with: `cargo run --example ch14_clock`

use bladeworks::space::{Bivector3, Even3, Rotor3, Vector3};
use bladeworks::spinor::{precession, probability};
use std::f64::consts::{FRAC_PI_2, TAU};

// ANCHOR: ramsey
/// The share of the atoms that has changed the state, if the oscillator of the clock is
/// wrong by `hertz`.
fn changed(hertz: f64, pause: f64) -> f64 {
    let quarter = Even3::from(Rotor3::exp(Bivector3::E23 * FRAC_PI_2));
    // In a frame that turns with the oscillator, only the error is left.
    let wait = precession(Vector3::E3 * (TAU * hertz), pause);
    let state = quarter * Even3::from(wait) * quarter;
    probability(state, -Vector3::E3)
}
// ANCHOR_END: ramsey

fn main() {
    // ANCHOR: table
    println!("error in Hz    pause 0.01 s    pause 0.5 s");
    for hertz in [0.0, 0.1, 0.25, 0.5, 1.0, 2.0] {
        println!(
            "{hertz:11.2}    {:12.4}    {:11.4}",
            changed(hertz, 0.01),
            changed(hertz, 0.5)
        );
    }
    // ANCHOR_END: table
}
