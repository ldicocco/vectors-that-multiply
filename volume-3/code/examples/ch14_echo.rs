// harness: run
//! Spins that fall out of step, and a pulse that brings them back.
//!
//! Run with: `cargo run --example ch14_echo`

use bladeworks::random::Random;
use bladeworks::space::{Bivector3, Even3, Rotor3, Vector3};
use bladeworks::spinor::{precession, spin};
use std::f64::consts::{FRAC_PI_2, PI};

// ANCHOR: signal
/// The size of the average spin in the plane of `e1` and `e2`, which an antenna hears.
fn signal(states: &[Even3]) -> f64 {
    let sum = states
        .iter()
        .fold(Vector3::default(), |sum, &state| sum + spin(state));
    sum.x.hypot(sum.y) / states.len() as f64
}
// ANCHOR_END: signal

fn main() {
    // ANCHOR: spins
    // Every spin sees a slightly different field. We look from a frame that turns with
    // the average rate, so only the differences are left.
    let mut random = Random::new(1950);
    let fields: Vec<_> = (0..2000)
        .map(|_| Vector3::E3 * (0..12).map(|_| random.between(-0.5, 0.5)).sum::<f64>())
        .collect();
    // ANCHOR_END: spins

    // ANCHOR: sequence
    // The first pulse tips all spins from `e3` into the plane.
    let quarter = Rotor3::exp(Bivector3::E31 * FRAC_PI_2);
    let half = Rotor3::exp(Bivector3::E23 * PI);
    let mut free: Vec<Even3> = fields.iter().map(|_| quarter.into()).collect();
    let mut echo = free.clone();
    println!("time   without   with a half turn at 4");
    for time in 0..=10 {
        if time == 4 {
            for state in &mut echo {
                *state = Even3::from(half) * *state;
            }
        }
        let (a, b) = (signal(&free), signal(&echo));
        let bar = "#".repeat((b * 40.0).round() as usize);
        println!("{time:4}   {a:7.2}   {b:4.2} {bar}");
        for states in [&mut free, &mut echo] {
            for (state, &field) in states.iter_mut().zip(&fields) {
                *state = Even3::from(precession(field, 1.0)) * *state;
            }
        }
    }
    // ANCHOR_END: sequence
}
