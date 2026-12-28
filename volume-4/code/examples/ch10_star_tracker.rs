// harness: run
//! A satellite finds its attitude from a photograph of the stars.
//!
//! Run with: `cargo run --example ch10_star_tracker`

use bladeworks::fit::{best_rotor, mean_rotor};
use bladeworks::mechanics::Inertia;
use bladeworks::random::Random;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

/// The error of a direction in the image: 10 seconds of arc, in radians.
const NOISE: f64 = 10.0 / ARC;
/// Seconds of arc in a radian.
const ARC: f64 = 3600.0 * 180.0 / std::f64::consts::PI;

// ANCHOR: sky
/// Directions in the frame of the camera, which looks along `e3` and sees 10° to each side.
fn stars(random: &mut Random, count: usize) -> Vec<Vector3> {
    let half = f64::to_radians(10.0).tan();
    let mut star = || {
        let (x, y) = (random.between(-half, half), random.between(-half, half));
        Vector3::new(x, y, 1.0) / (1.0 + x * x + y * y).sqrt()
    };
    (0..count).map(|_| star()).collect()
}
// ANCHOR_END: sky

/// The square root of the mean square, of the errors about each axis of the camera.
fn typical(errors: &[Bivector3]) -> [f64; 3] {
    let squares = |part: fn(&Bivector3) -> f64| -> f64 {
        errors.iter().map(|e| part(e).powi(2)).sum()
    };
    [squares(|e| e.yz), squares(|e| e.zx), squares(|e| e.xy)]
        .map(|sum| (sum / errors.len() as f64).sqrt() * ARC)
}

fn main() -> Result<(), &'static str> {
    let mut random = Random::new(42);
    // ANCHOR: runs
    println!("errors in seconds of arc   across the view    about the line of sight");
    for count in [2, 4, 12, 40] {
        let seen = stars(&mut random, count);
        let mut errors = Vec::new();
        for _ in 0..1000 {
            // The attitude: from the frame of the camera to the frame of the catalog.
            let attitude = Rotor3::exp(random.vector3().plane() * 0.1);
            let photo = |star: &Vector3| *star + random.normal3() * NOISE;
            let pairs: Vec<_> = seen
                .iter()
                .map(photo)
                .zip(&seen)
                .map(|(photo, &star)| [photo, attitude.rotate(star)])
                .collect();
            let found = best_rotor(&pairs).ok_or("the stars are in one place")?;
            // What is wrong, seen from the camera.
            errors.push((attitude.inverse() * found).log());
        }
        let [x, y, z] = typical(&errors);
        println!("{count:4} stars, measured {x:12.1} {y:8.1} {z:18.1}");
        // The prediction: noise divided by the root of a moment of inertia.
        let masses: Vec<_> = seen.iter().map(|&star| (1.0, star)).collect();
        let (inertia, axes) = Inertia::of_points(&masses).ok_or("not finite")?;
        let variance = |about: Bivector3| {
            let b = axes.inverse().rotate_plane(about);
            b.yz * b.yz / inertia.yz
                + b.zx * b.zx / inertia.zx
                + b.xy * b.xy / inertia.xy
        };
        let [x, y, z] = [Bivector3::E23, Bivector3::E31, Bivector3::E12]
            .map(|plane| variance(plane).sqrt() * NOISE * ARC);
        println!("           predicted{x:12.1} {y:8.1} {z:18.1}");
    }
    // ANCHOR_END: runs

    // ANCHOR: means
    println!("\nspread of 20 rotations   between the two means");
    for spread in [1.0, 10.0, 40.0, 80.0_f64] {
        let rotors: Vec<Rotor3> = (0..20)
            .map(|_| Rotor3::exp(random.normal3().plane() * spread.to_radians()))
            .collect();
        let start = mean_rotor(&rotors).ok_or("no rotations")?;
        // The other mean: the logarithms of what is missing have the sum zero.
        let mut mean = start;
        for _ in 0..200 {
            let rest = |r: &Rotor3| (*r * mean.inverse()).log();
            let sum = rotors
                .iter()
                .map(rest)
                .fold(Bivector3::default(), |a, b| a + b);
            mean = Rotor3::exp(sum / rotors.len() as f64) * mean;
        }
        let apart = (mean * start.inverse()).log().area().to_degrees();
        println!("{spread:21.0}°   {apart:20.3}°");
    }
    // ANCHOR_END: means
    Ok(())
}
