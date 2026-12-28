// harness: run
//! Electrons that hop along a chain of atoms: a rotor in many dimensions.
//!
//! Run with: `cargo run --example ch15_electrons`

use bladeworks::Blade;
use bladeworks::plane::Even2;
use bladeworks::strings::PauliString;

/// The time of one step. The time in which an electron hops to a neighbor is about 1.
const STEP: f64 = 0.01;

// ANCHOR: rotor
/// Turns a vector of `2n` dimensions by a small angle in the planes of two neighbors.
fn turn(vector: &mut [f64], step: f64) {
    let (sin, cos) = step.sin_cos();
    for site in 0..vector.len() / 2 - 1 {
        // The planes of the vectors 2j and 2j + 3, and of 2j + 2 and 2j + 1.
        for (a, b) in [(2 * site, 2 * site + 3), (2 * site + 2, 2 * site + 1)] {
            let (x, y) = (vector[a], vector[b]);
            (vector[a], vector[b]) = (cos * x - sin * y, sin * x + cos * y);
        }
    }
}

/// How probable it is to find the electron at each atom.
fn by_rotor(sites: usize, start: usize, steps: u32) -> Vec<f64> {
    let mut vector = vec![0.0; 2 * sites];
    vector[2 * start] = 1.0;
    for _ in 0..steps {
        turn(&mut vector, STEP);
    }
    vector
        .as_chunks()
        .0
        .iter()
        .map(|[x, y]| x * x + y * y)
        .collect()
}
// ANCHOR_END: rotor

// ANCHOR: amplitudes
/// The same with one amplitude for each way to fill the atoms with electrons.
fn by_amplitudes(sites: u32, start: u32, steps: u32) -> Vec<f64> {
    let mut state = vec![Even2::from(0.0); 1 << sites];
    state[1 << start] = Even2::ONE;
    let (sin, cos) = (0.5 * STEP).sin_cos();
    // Each plane is a string, and `e^(-θB/2)` is `cos(θ/2) - sin(θ/2) B` for strings
    // too.
    let planes: Vec<PauliString> = (0..sites - 1)
        .flat_map(|site| [(2 * site, 2 * site + 3), (2 * site + 2, 2 * site + 1)])
        .map(|(a, b)| {
            PauliString::from(Blade::vector(a)) * PauliString::from(Blade::vector(b))
        })
        .collect();
    for _ in 0..steps {
        for plane in &planes {
            let turned = plane.apply(&state);
            for (old, new) in state.iter_mut().zip(turned) {
                *old = *old * cos - new * sin;
            }
        }
    }
    let there = |site: u32| {
        let rows = state.iter().enumerate();
        let filled = rows.filter(move |(row, _)| row >> site & 1 == 1);
        filled
            .map(|(_, amplitude)| amplitude.length_squared())
            .sum()
    };
    (0..sites).map(there).collect()
}
// ANCHOR_END: amplitudes

fn main() {
    // ANCHOR: compare
    println!("time   probability at each of eight atoms");
    let mut largest = 0.0_f64;
    for steps in [0, 100, 200, 300, 400] {
        let found = by_rotor(8, 0, steps);
        let slow = by_amplitudes(8, 0, steps);
        for (a, b) in found.iter().zip(&slow) {
            largest = largest.max((a - b).abs());
        }
        let row: Vec<String> = found.iter().map(|p| format!("{p:.3}")).collect();
        println!("{:4.1}   {}", f64::from(steps) * STEP, row.join("  "));
    }
    println!(
        "numbers: 16 and 256, with the same result: {}",
        largest < 1e-9
    );
    // ANCHOR_END: compare

    // ANCHOR: long
    // A chain of a thousand atoms, with the electron in the middle.
    println!("\ntime   typical distance from the start, in atoms");
    for steps in [1000, 2000, 4000, 8000] {
        let found = by_rotor(1000, 500, steps);
        let squares = (0..)
            .zip(&found)
            .map(|(i, p)| f64::from(i - 500).powi(2) * p);
        let distance = squares.sum::<f64>().sqrt();
        println!("{:4.0}   {distance:7.2}", f64::from(steps) * STEP);
    }
    // ANCHOR_END: long
}
