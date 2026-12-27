// harness: run
//! Will it settle? A satellite in the gradient of gravity, released at many rates.
//!
//! Run with: `cargo run --example ch20_laboratory`

use bladeworks::mechanics::Inertia;
use bladeworks::satellite::Satellite;
use bladeworks::space::Bivector3;
use std::f64::consts::TAU;

// ANCHOR: numbers
/// A long, thin satellite. The unit of time is chosen so that the orbit has the rate 1.
const INERTIA: Inertia = Inertia {
    yz: 0.2,
    zx: 1.0,
    xy: 1.1,
};

/// The budget that is needed to bring the long axis into the horizontal plane.
fn threshold() -> f64 {
    1.5 * INERTIA.zx - 0.5 * INERTIA.xy
}
// ANCHOR_END: numbers

// ANCHOR: tumbles
/// Does the long axis become horizontal within this number of orbits?
fn tumbles(start: Satellite, orbits: u32) -> bool {
    const STEPS: u32 = 100;
    let dt = TAU / f64::from(STEPS);
    (0..orbits * STEPS)
        .scan(start, |at, _| {
            *at = at.step(dt);
            Some(at.uprightness())
        })
        .any(|uprightness| uprightness < 0.0)
}
// ANCHOR_END: tumbles

// ANCHOR: starts
/// A release for each point of a grid: one line per rate of tilt.
fn starts() -> impl Iterator<Item = (f64, Vec<Satellite>)> {
    (0..=12).rev().map(|row| {
        let tilt = 0.2 * f64::from(row);
        let line = (-12..=12).map(|column| {
            let rate = Bivector3::new(0.0, -tilt, 0.2 * f64::from(column));
            Satellite::released(INERTIA, 1.0, rate)
        });
        (tilt, line.collect())
    })
}
// ANCHOR_END: starts

fn main() {
    // ANCHOR: real
    // An orbit 700 km above the ground, in km and s.
    let (gravity, radius) = (398_600.4_f64, 6371.0 + 700.0_f64);
    let rate = (gravity / radius.powi(3)).sqrt();
    let per_minute = (rate * 60.0).to_degrees();
    println!("one orbit:       {:5.1} min", TAU / rate / 60.0);
    println!("rate of orbit:   {per_minute:5.2}° per minute");
    // In the plane of the orbit, ½ moment · rate² may use up what is missing.
    let rest = Satellite::released(INERTIA, 1.0, Bivector3::default()).budget();
    let largest = (2.0 * (threshold() - rest) / INERTIA.xy).sqrt();
    println!("largest pitch:   {:5.2}° per minute", largest * per_minute);
    // ANCHOR_END: real

    // ANCHOR: map
    println!("\ntilt rate");
    for (tilt, line) in starts() {
        let line: String = line
            .into_iter()
            .map(|start| {
                if start.budget() < threshold() {
                    '.'
                } else if tumbles(start, 10) {
                    '#'
                } else {
                    'o'
                }
            })
            .collect();
        println!("{tilt:5.1}  {line}");
    }
    println!("      -2.4        0.0        2.4  pitch rate");
    // ANCHOR_END: map

    // ANCHOR: long
    let (below, above): (Vec<_>, Vec<_>) = starts()
        .flat_map(|(_, line)| line)
        .partition(|start| start.budget() < threshold());
    for (name, group, orbits) in [("below", below, 100), ("above", above, 3000)] {
        let all = group.len();
        let tumbled = group.into_iter().filter(|&start| tumbles(start, orbits));
        let tumbled = tumbled.count();
        println!("{name}: {tumbled} of {all} tumbled within {orbits} orbits");
    }
    // ANCHOR_END: long
}
