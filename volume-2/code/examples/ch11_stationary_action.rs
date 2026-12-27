// harness: run
//! Euler's equation from least action: the true motion makes the action stationary.
//!
//! Run with: `cargo run --example ch11_stationary_action`

use std::f64::consts::PI;

use bladeworks::mechanics::{Inertia, RigidBody};
use bladeworks::space::{Bivector3, Rotor3};

const INERTIA: Inertia = Inertia {
    yz: 1.0,
    zx: 2.0,
    xy: 3.0,
};
const DURATION: f64 = 4.0;
const STEPS: u32 = 4000;

// ANCHOR: action
/// The action of a path of attitudes: the kinetic energy, summed over time.
fn action(path: &[Rotor3], dt: f64) -> f64 {
    path.windows(2)
        .map(|pair| {
            // The turn from one attitude to the next, seen from the body.
            let rate = (pair[0].inverse() * pair[1]).log() / dt;
            INERTIA.energy(rate) * dt
        })
        .sum()
}
// ANCHOR_END: action

// ANCHOR: vary
/// Shifts a path by a small extra turn that vanishes at both ends.
fn vary(path: &[Rotor3], size: f64) -> Vec<Rotor3> {
    let last = (path.len() - 1) as f64;
    path.iter()
        .enumerate()
        .map(|(i, &attitude)| {
            let t = i as f64 / last;
            let eta =
                Bivector3::new((PI * t).sin(), (2.0 * PI * t).sin(), t * (1.0 - t));
            attitude * Rotor3::exp(eta * size)
        })
        .collect()
}
// ANCHOR_END: vary

// ANCHOR: report
fn report(name: &str, path: &[Rotor3], dt: f64) {
    let at = |size: f64| action(&vary(path, size), dt);
    let size = 1e-3;
    let slope = (at(size) - at(-size)) / (2.0 * size);
    // Three decimals, and no minus sign in front of a zero.
    let slope = (slope * 1000.0).round() / 1000.0 + 0.0;
    println!("{name}: S = {:.4}, dS = {slope:.3}", action(path, dt));
}
// ANCHOR_END: report

fn main() {
    // ANCHOR: paths
    let dt = DURATION / f64::from(STEPS);
    let start = RigidBody {
        inertia: INERTIA,
        attitude: Rotor3::IDENTITY,
        momentum: INERTIA.momentum(Bivector3::new(0.3, 1.0, 0.2)),
    };

    // The motion that follows Ṁ = Ω × M.
    let true_motion: Vec<Rotor3> =
        std::iter::successors(Some(start), |b| Some(b.free_step(dt)))
            .take(STEPS as usize + 1)
            .map(|body| body.attitude)
            .collect();

    // A rival with the same ends: one steady turn from the first to the last attitude.
    let (first, last) = (true_motion[0], true_motion[STEPS as usize]);
    let steady: Vec<Rotor3> = (0..=STEPS)
        .map(|i| first.interpolate(last, f64::from(i) / f64::from(STEPS)))
        .collect();

    report("true motion", &true_motion, dt);
    report("steady turn", &steady, dt);
    // ANCHOR_END: paths
}
