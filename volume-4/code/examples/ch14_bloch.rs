// harness: run
//! One qubit on its way through some gates, and the same gates as pulses.
//!
//! Run with: `cargo run --example ch14_bloch`

use std::f64::consts::FRAC_PI_2;

use bladeworks::qubit::Gate;
use bladeworks::random::Random;
use bladeworks::space::{Even3, Vector3};
use bladeworks::spinor::{column, probability, spin};

// ANCHOR: pulses
/// The same turn with pulses that a machine can make: quarter turns about `e1`, and turns
/// about `e3`, which cost nothing.
fn as_pulses(gate: Gate) -> Gate {
    let quarter = Gate::turn(Vector3::E1 * FRAC_PI_2);
    let about = |angle| Gate::turn(Vector3::E3 * angle);
    let [a, b, c] = gate.angles();
    about(c) * quarter * about(b) * quarter * about(a)
}
// ANCHOR_END: pulses

/// Three digits, and no zeros with a minus sign.
fn rounded(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0 + 0.0
}

/// The angle between two turns, in degrees.
fn apart(a: Gate, b: Gate) -> f64 {
    (a.turn * b.turn.inverse()).log().area().to_degrees()
}

fn main() {
    // ANCHOR: walk
    let steps = [
        ("H", Gate::h()),
        ("T", Gate::t()),
        ("S", Gate::s()),
        ("H", Gate::h()),
        ("X", Gate::x()),
    ];
    println!("gate   arrow of the qubit         chance of 1");
    let mut state = Even3::ONE;
    for (name, gate) in steps {
        state = gate.apply(state);
        let [x, y, z] = <[f64; 3]>::from(spin(state)).map(rounded);
        let one = probability(state, -Vector3::E3);
        println!("{name}      {x:6.3} {y:6.3} {z:6.3}       {one:.3}");
    }
    // ANCHOR_END: walk
    let [zero, one] = column(state).map(|amplitude| amplitude.length_squared());
    println!("from the two complex numbers: {zero:.3} and {one:.3}");

    // ANCHOR: merge
    // Any number of gates in a row is one turn, and one turn is two pulses.
    let mut random = Random::new(14);
    let gates = [Gate::h(), Gate::t(), Gate::s(), Gate::x()];
    let any = |random: &mut Random| gates[random.between(0.0, 4.0) as usize];
    let (long, separate) = (0..100).fold(
        (Gate::turn(Vector3::default()), 0),
        |(product, pulses), _| {
            let gate = any(&mut random);
            // T and S are turns about `e3`. The others need two pulses.
            let is_free = gate == Gate::t() || gate == Gate::s();
            (gate * product, pulses + if is_free { 0 } else { 2 })
        },
    );
    let merged = as_pulses(long);
    println!("\n100 gates, one by one: {separate} pulses");
    println!(
        "merged: 2 pulses, wrong by less than 1e-9°: {}",
        apart(long, merged) < 1e-9
    );
    // ANCHOR_END: merge

    // ANCHOR: faulty
    // A machine whose pulses are too strong by some percent.
    println!("\ntoo strong by   arrow after X   after X in three parts");
    for percent in [0.0, 2.0, 5.0, 10.0] {
        let about = |axis: Vector3, angle: f64| {
            Gate::turn(axis * (angle.to_radians() * (1.0 + percent / 100.0)))
        };
        let simple = about(Vector3::E1, 180.0);
        let careful = about(Vector3::E1, 90.0)
            * about(Vector3::E2, 180.0)
            * about(Vector3::E1, 90.0);
        let height = |gate: Gate| spin(gate.apply(Even3::ONE)).z;
        println!(
            "{percent:11.0}%   {:13.5}   {:15.5}",
            height(simple),
            height(careful)
        );
    }
    // ANCHOR_END: faulty
}
