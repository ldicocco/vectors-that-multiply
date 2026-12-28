// harness: run
//! A secret key from spins, and what gives an eavesdropper away.
//!
//! Run with: `cargo run --example ch13_key`

use bladeworks::random::Random;
use bladeworks::space::{Even3, Vector3};
use bladeworks::spinor::{part_along, probability, state_along};

// ANCHOR: measure
/// A coin toss.
fn coin(random: &mut Random) -> bool {
    random.between(0.0, 1.0) < 0.5
}

/// One of the two agreed directions.
fn axis(flat: bool) -> Vector3 {
    if flat { Vector3::E1 } else { Vector3::E3 }
}

/// The answer along an axis, and the state that is left.
fn ask(spin: Even3, n: Vector3, random: &mut Random) -> (bool, Even3) {
    let up = random.between(0.0, 1.0) < probability(spin, n);
    (up, part_along(spin, if up { n } else { -n }))
}
// ANCHOR_END: measure

// ANCHOR: exchange
/// Sends spins and returns how many both sides keep, and how many of these differ.
fn exchange(spins: u32, listening: bool, random: &mut Random) -> (u32, u32) {
    let (mut kept, mut wrong) = (0, 0);
    for _ in 0..spins {
        // The sender: a random bit, written along a random axis.
        let (bit, sent) = (coin(random), axis(coin(random)));
        let Some(mut spin) = state_along(if bit { sent } else { -sent }) else {
            continue;
        };
        // Somebody in between looks at the spin and sends on what is left.
        if listening {
            (_, spin) = ask(spin, axis(coin(random)), random);
        }
        // The receiver: another random axis.
        let read = axis(coin(random));
        let (answer, _) = ask(spin, read, random);
        // Afterward, both tell their axes in public, and keep the bits where they
        // agree.
        if read == sent {
            kept += 1;
            wrong += u32::from(answer != bit);
        }
    }
    (kept, wrong)
}
// ANCHOR_END: exchange

fn main() {
    let mut random = Random::new(1984);
    for (name, listening) in [("nobody listens", false), ("somebody listens", true)] {
        let (kept, wrong) = exchange(20_000, listening, &mut random);
        println!("{name:18} {kept} bits kept, {wrong} of them wrong");
    }
}
