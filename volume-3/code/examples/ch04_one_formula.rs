// harness: run
//! Two charges and a ring of current: the same formula, and far away the same field.
//!
//! Run with: `cargo run --example ch04_one_formula`

use bladeworks::algebra::G3;
use bladeworks::calculus::{constant, vector_derivative};
use bladeworks::fields::{Source, ring, split, static_field};
use bladeworks::random::Random;
use bladeworks::space::Vector3;
use bladeworks::{Approx, Dual, Multivector, Real};
use std::f64::consts::PI;

// ANCHOR: potential
/// The sum of `S / 4π|r|` over all sources: the electric potential minus the magnetic
/// one.
fn potential(sources: &[Source], x: Multivector<G3, Dual>) -> Multivector<G3, Dual> {
    sources
        .iter()
        .map(|source| {
            let r = x - constant(source.place.into());
            let distance = (r * r).scalar().sqrt();
            constant(source.strength / (4.0 * PI)) / distance
        })
        .sum()
}
// ANCHOR_END: potential

fn main() {
    // ANCHOR: sources
    // Both have the moment 1: a charge times a distance, and a current times an area.
    let half = Vector3::E3 * 0.5;
    let pair = [Source::charge(1.0, half), Source::charge(-1.0, -half)];
    let axes = [Vector3::E1 * 0.5, Vector3::E2 * 0.5];
    let current = 1.0 / (PI * 0.25);
    let ring = ring(current, Vector3::default(), axes, 720);
    // ANCHOR_END: sources

    // ANCHOR: table
    println!("distance      E of the charges         B of the ring");
    for distance in [0.0, 1.0, 2.0, 4.0, 8.0] {
        let at = Vector3::new(0.6, 0.0, 0.8) * distance;
        let [e, _] = split(static_field(&pair, at));
        let [_, b] = split(static_field(&ring, at));
        println!(
            "{distance:5}      {:8.5} {:8.5}        {:8.5} {:8.5}",
            e.x, e.z, b.x, b.z
        );
    }
    // ANCHOR_END: table

    // ANCHOR: check
    let mut random = Random::new(41);
    let mut agrees = |sources: &[Source]| {
        (0..50).all(|_| {
            let at = random.vector3() / 4.0;
            let slope = vector_derivative(|x| potential(sources, x), at.into());
            static_field(sources, at).is_close(&-slope)
        })
    };
    println!("\nF = -∇P for the charges: {}", agrees(&pair));
    println!("F = -∇P for the ring:    {}", agrees(&ring));
    // ANCHOR_END: check
}
