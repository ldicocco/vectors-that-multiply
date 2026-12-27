// harness: run
//! A skater pulls in the arms and spins faster. Who pays for the energy?
//!
//! Run with: `cargo run --example ch04_skater`

use bladeworks::space::{Bivector3, Vector3};

// ANCHOR: skater
/// A body that does not change, and two hands of 4 kg each (arms included).
const TRUNK: f64 = 1.2;
const HANDS: f64 = 8.0;

/// The rate of turning, when the angular momentum is `momentum` and the hands are at the
/// distance `reach` from the axis.
fn rate(momentum: Bivector3, reach: f64) -> Bivector3 {
    momentum / (TRUNK + HANDS * reach * reach)
}

/// The kinetic energy, `½ Ω · L`.
fn energy(momentum: Bivector3, reach: f64) -> f64 {
    0.5 * rate(momentum, reach).inner(momentum)
}
// ANCHOR_END: skater

fn main() {
    // ANCHOR: pull
    // One turn per second with the arms stretched out.
    let far = 0.8;
    let momentum =
        Bivector3::E12 * (std::f64::consts::TAU * (TRUNK + HANDS * far * far));

    let steps = 10_000;
    let pull = (far - 0.2) / f64::from(steps);
    let mut work = 0.0;
    println!("reach   turns per second   energy    work of the arms");
    for step in 0..=steps {
        let reach = far - pull * f64::from(step);
        if step % 2_500 == 0 {
            let turns = rate(momentum, reach).area() / std::f64::consts::TAU;
            let energy = energy(momentum, reach);
            println!("{reach:.2} m {turns:12.2} {energy:14.1} J {work:12.1} J");
        }
        // The centrifugal force on the hands, in the middle of the next small pull.
        let hands = Vector3::E1 * (reach - pull / 2.0);
        let rate = rate(momentum, reach - pull / 2.0);
        let outward = -hands.contract(rate).contract(rate) * HANDS;
        work += outward.dot(Vector3::E1) * pull;
    }
    // ANCHOR_END: pull
}
