// harness: run
//! Hamilton's equations for a pendulum: write the energy, get the motion.
//!
//! Run with: `cargo run --example ch15_pendulum`

use bladeworks::Real;
use bladeworks::dual::Dual;
use bladeworks::mechanics::{hamilton_flow, rk4_step};
use bladeworks::plane::Vector2;

// ANCHOR: energy
/// The energy of a pendulum of length 1 and mass 1, in units where `g = 1`.
fn energy<T: Real>(angle: T, momentum: T) -> T {
    momentum * momentum / T::from(2.0) + T::ONE - angle.cos()
}
// ANCHOR_END: energy

fn main() {
    // ANCHOR: swing
    let at_rest = |angle: f64| Vector2::new(angle, 0.0);
    let hamiltonian = energy::<Dual>;
    println!(
        "flow at angle 1: {:.4}",
        hamilton_flow(hamiltonian, at_rest(1.0))
    );

    println!("release   period   energy drift below 1e-9");
    for release in [0.1, 1.0, 2.0, 3.0] {
        let (dt, start) = (0.001, at_rest(release));
        let mut state = start;
        let mut steps = 1_u32;
        // Half a period ends when the momentum is back at zero, on the other side.
        loop {
            let next = rk4_step(state, dt, |x| hamilton_flow(hamiltonian, x));
            if state.y < 0.0 && next.y >= 0.0 {
                break;
            }
            state = next;
            steps += 1;
        }
        let drift = energy(state.x, state.y) - energy(start.x, start.y);
        println!(
            "{release:.1}       {:.2}     {}",
            2.0 * f64::from(steps) * dt,
            drift.abs() < 1e-9
        );
    }
    // ANCHOR_END: swing
}
