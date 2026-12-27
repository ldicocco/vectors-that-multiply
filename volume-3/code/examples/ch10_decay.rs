// harness: run
//! Decays, a collision with light, and the mass of a particle that nobody sees.
//!
//! Run with: `cargo run --example ch10_decay`

use bladeworks::Versor;
use bladeworks::random::Random;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, event, mass, momentum, time_and_place};

/// Masses in MeV.
const ELECTRON: f64 = 0.510_999;
const MUON: f64 = 105.658;
const PION: f64 = 139.570;
const KAON: f64 = 497.611;

// ANCHOR: compton
/// The energy of light after it has hit a resting electron, for an angle in degrees.
fn compton(energy: f64, degrees: f64) -> f64 {
    let direction = |angle: f64| Vector3::E1 * angle.cos() + Vector3::E2 * angle.sin();
    let electron = event(ELECTRON, Vector3::default());
    let before = event(energy, Vector3::E1 * energy);
    // The light afterward, but with the energy 1: the size is what we look for.
    let after = event(1.0, direction(degrees.to_radians()));
    electron.scalar_product(before) / (electron + before).scalar_product(after)
}
// ANCHOR_END: compton

// ANCHOR: split
/// Two equal particles from the decay of a resting one, in a random direction.
fn halves(whole: f64, part: f64, random: &mut Random) -> [Spacetime; 2] {
    let size = (whole * whole / 4.0 - part * part).sqrt();
    let direction = random.vector3().normalized().unwrap_or(Vector3::E1);
    [direction, -direction].map(|n| momentum(part, n * size))
}
// ANCHOR_END: split

/// A random number with the mean 0 and the standard deviation 1, nearly normal.
fn normal(random: &mut Random) -> f64 {
    (0..12).map(|_| random.between(-0.5, 0.5)).sum()
}

fn main() {
    // ANCHOR: pion
    let muon = (PION * PION + MUON * MUON) / (2.0 * PION);
    println!(
        "pion at rest: a muon with {muon:.2} MeV and a neutrino with {:.2} MeV",
        PION - muon
    );
    // ANCHOR_END: pion

    // ANCHOR: light
    println!("\nlight with 662 keV on an electron");
    for degrees in [0.0, 45.0, 90.0, 180.0] {
        let after = compton(0.662, degrees);
        println!("{degrees:4}°   {:5.1} keV", after * 1000.0);
    }
    // ANCHOR_END: light

    // ANCHOR: detector
    let mut random = Random::new(10);
    let mut measured = Vec::new();
    for _ in 0..5000 {
        // A kaon flies along a random direction and decays into two pions.
        let kaon = Versor::boost(random.vector3() * 0.15);
        let tracks = halves(KAON, PION, &mut random).map(|pion| kaon.apply(pion));
        // The detector measures the momentum in space, with an error of one percent.
        let seen = tracks.map(|pion| {
            let (_, p) = time_and_place(pion);
            momentum(PION, p * (1.0 + 0.01 * normal(&mut random)))
        });
        measured.extend(mass(seen[0] + seen[1]));
    }
    // ANCHOR_END: detector

    // ANCHOR: histogram
    println!("\nmass of the pair in MeV, 5000 decays");
    for low in (489..507).step_by(2) {
        let bin = f64::from(low)..f64::from(low + 2);
        let count = measured.iter().filter(|m| bin.contains(m)).count();
        println!(
            "{low} to {}  {:4}  {}",
            low + 2,
            count,
            "#".repeat(count / 40)
        );
    }
    let mean = measured.iter().sum::<f64>() / measured.len() as f64;
    println!("mean {mean:.1}, the mass of a kaon is {KAON:.1}");
    // ANCHOR_END: histogram
}
