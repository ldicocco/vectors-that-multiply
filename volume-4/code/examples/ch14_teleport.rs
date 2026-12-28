// harness: run
//! The state of a qubit travels to another one, with two ordinary bits.
//!
//! Run with: `cargo run --example ch14_teleport`

use bladeworks::qubit::{Gate, Register};
use bladeworks::random::Random;
use bladeworks::space::Vector3;

// ANCHOR: teleport
/// Moves the state of qubit 0 to qubit 2. Returns the two bits that were sent.
fn teleport(register: &mut Register, random: &mut Random, repair: bool) -> [bool; 2] {
    // Qubits 1 and 2 are prepared together. Then 2 is taken away, to any distance.
    register.apply(Gate::h(), &[], 1);
    register.apply(Gate::x(), &[1], 2);
    // The sender lets the unknown state act on qubit 1, and asks both.
    register.apply(Gate::x(), &[0], 1);
    register.apply(Gate::h(), &[], 0);
    let answers = [register.measure(0, random), register.measure(1, random)];
    // The receiver makes a half turn, or two, or none.
    if repair {
        for (is_needed, gate) in answers.into_iter().rev().zip([Gate::x(), Gate::z()]) {
            if is_needed {
                register.apply(gate, &[], 2);
            }
        }
    }
    answers
}
// ANCHOR_END: teleport

fn main() {
    // ANCHOR: runs
    let mut random = Random::new(21);
    let runs = 4000;
    for repair in [true, false] {
        let mut farthest = 0.0_f64;
        let mut mean = Vector3::default();
        let mut counts = [0; 4];
        let secret = random.normal3();
        for _ in 0..runs {
            let mut register = Register::new(3);
            register.apply(Gate::turn(secret), &[], 0);
            let sent = register.arrow(0);
            let [first, second] = teleport(&mut register, &mut random, repair);
            counts[usize::from(first) + 2 * usize::from(second)] += 1;
            let received = register.arrow(2);
            farthest = farthest.max((received - sent).length());
            mean += received / f64::from(runs);
        }
        let name = if repair { "with" } else { "without" };
        println!("{name} the two bits:");
        println!("  bits 00, 10, 01, 11: {counts:?}");
        println!("  always the same arrow: {}", farthest < 1e-9);
        println!("  length of the mean arrow: {:.2}", mean.length());
    }
    // ANCHOR_END: runs
}
