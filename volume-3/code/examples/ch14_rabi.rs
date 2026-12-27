// harness: run
//! A weak field that keeps step with a spin turns it over completely.
//!
//! Run with: `cargo run --example ch14_rabi`

use bladeworks::space::{Even3, Vector3};
use bladeworks::spinor::{precession, probability};
use std::f64::consts::{PI, TAU};

/// The rate of the precession in the strong field along `e3`.
const LARMOR: f64 = 1.0;

/// The rate that belongs to the weak field.
const WEAK: f64 = 0.02;

// ANCHOR: simulate
/// The probability of finding the spin turned over after some time in both fields.
fn flipped(frequency: f64, time: f64) -> f64 {
    // About fifty steps for one turn.
    let steps = (time * 50.0 / TAU).ceil().max(1.0);
    let dt = time / steps;
    let mut state = Even3::ONE;
    let mut now = dt / 2.0;
    while now < time {
        let (sin, cos) = (frequency * now).sin_cos();
        let field = Vector3::new(WEAK * cos, -WEAK * sin, LARMOR);
        state = Even3::from(precession(field, dt)) * state;
        now += dt;
    }
    probability(state, -Vector3::E3)
}
// ANCHOR_END: simulate

// ANCHOR: formula
/// The formula of Rabi.
fn rabi(frequency: f64, time: f64) -> f64 {
    let rate = (LARMOR - frequency).hypot(WEAK);
    (WEAK / rate * (rate * time / 2.0).sin()).powi(2)
}
// ANCHOR_END: formula

fn main() {
    // ANCHOR: time
    let half = PI / WEAK;
    println!("in step with the spin");
    println!("time     simulated   formula");
    for part in [0.0, 0.25, 0.5, 0.75, 1.0, 2.0] {
        let time = part * half;
        let (a, b) = (flipped(LARMOR, time), rabi(LARMOR, time));
        println!("{time:6.1}   {a:9.4}   {b:7.4}");
    }
    // ANCHOR_END: time

    // ANCHOR: curve
    println!("\nafter the time {half:.1}, for different frequencies");
    println!("frequency  simulated   formula");
    for step in -5..=5 {
        let frequency = LARMOR + f64::from(step) * 0.01;
        let (a, b) = (flipped(frequency, half), rabi(frequency, half));
        let bar = "#".repeat((a * 40.0).round() as usize);
        println!("{frequency:8.2}   {a:9.4}   {b:7.4}  {bar}");
    }
    // ANCHOR_END: curve
}
