// harness: run
//! Magnets in a row, with random answers, and a full turn that can be seen.
//!
//! Run with: `cargo run --example ch13_stern_gerlach`

use bladeworks::random::Random;
use bladeworks::space::{Bivector3, Even3, Rotor3, Vector3};
use bladeworks::spinor::{part_along, probability, state_along};
use std::f64::consts::FRAC_PI_2;

// ANCHOR: magnet
/// Sends an atom through a magnet with the direction `n`.
///
/// Returns the atom that leaves on the upper way, or `None` for the lower one.
fn magnet(atom: Even3, n: Vector3, random: &mut Random) -> Option<Even3> {
    let up = random.between(0.0, 1.0) < probability(atom, n);
    up.then(|| part_along(atom, n))
}
// ANCHOR_END: magnet

/// The direction in the plane of `e3` and `e1`, at an angle from `e3`.
fn direction(angle: f64) -> Vector3 {
    Vector3::E3 * angle.cos() + Vector3::E1 * angle.sin()
}

fn main() {
    let mut random = Random::new(130);

    // ANCHOR: angles
    // The first magnet has selected atoms with the spin along `e3`.
    println!("angle   counted   cos²(θ/2)");
    for degrees in [0.0_f64, 30.0, 60.0, 90.0, 120.0, 180.0] {
        let angle = degrees.to_radians();
        let up = (0..10_000)
            .filter_map(|_| magnet(Even3::ONE, direction(angle), &mut random))
            .count();
        let theory = (angle / 2.0).cos().powi(2);
        println!("{degrees:4}°   {:7.3}   {theory:9.3}", up as f64 / 10_000.0);
    }
    // ANCHOR_END: angles

    // ANCHOR: chains
    let (x, z) = (Vector3::E1, Vector3::E3);
    let fan: Vec<_> = (1..=9)
        .map(|k| direction(FRAC_PI_2 * f64::from(k) / 9.0))
        .collect();
    let chains = [
        ("z", vec![z]),
        ("z, z", vec![z, z]),
        ("z, x", vec![z, x]),
        ("z, x, z", vec![z, x, z]),
        ("z, -z", vec![z, -z]),
        ("z, x, -z", vec![z, x, -z]),
        ("z, then nine steps to x", [vec![z], fan].concat()),
    ];
    println!("\nmagnets                     of 10000 atoms, always on the upper way");
    for (name, chain) in chains {
        let survivors = (0..10_000)
            .filter_map(|_| {
                // The oven gives the atoms random directions.
                let atom = state_along(random.vector3())?;
                chain
                    .iter()
                    .try_fold(atom, |atom, &n| magnet(atom, n, &mut random))
            })
            .count();
        println!("{name:26} {survivors:6}");
    }
    // ANCHOR_END: chains

    // ANCHOR: neutrons
    println!("\nturn of one half   brightness");
    for degrees in [0.0_f64, 180.0, 360.0, 540.0, 720.0] {
        // The spin points along `e1` and is turned in the plane of `e1` and `e2`.
        let turn = Rotor3::exp(Bivector3::E12 * degrees.to_radians());
        let Some(neutron) = state_along(Vector3::E1) else {
            continue;
        };
        let turned = Even3::from(turn) * neutron;
        let together = (neutron + turned) * 0.5;
        println!("{degrees:15}°   {:10.3}", together.length_squared());
    }
    // ANCHOR_END: neutrons
}
