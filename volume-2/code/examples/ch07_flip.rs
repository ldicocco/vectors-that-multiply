// harness: run
//! A wing nut in free fall flips again and again, at regular intervals.
//!
//! Run with: `cargo run --example ch07_flip`

use bladeworks::mechanics::{Inertia, RigidBody};
use bladeworks::space::{Bivector3, Rotor3, Vector3};

// ANCHOR: nut
/// The inertia of a wing nut, modeled as a few mass points, in grams and centimeters.
fn wing_nut() -> Option<Inertia> {
    let hub = [Vector3::E1, -Vector3::E1, Vector3::E3, -Vector3::E3];
    let hub = hub.map(|x| (2.0, x * 0.4));
    // The wings lean toward the end of the screw, the axis e2.
    let wings = [1.0, -1.0].map(|side| (1.0, Vector3::new(1.5 * side, 1.2, 0.0)));
    let points = [hub.as_slice(), &wings].concat();

    let mass: f64 = points.iter().map(|(m, _)| m).sum();
    let center = points
        .iter()
        .fold(Vector3::default(), |sum, &(m, x)| sum + x * (m / mass));
    let from_center: Vec<_> = points.iter().map(|&(m, x)| (m, x - center)).collect();
    // `of_points` also finds the principal axes. Here they are e1, e2 and e3.
    Inertia::of_points(&from_center).map(|(inertia, _)| inertia)
}
// ANCHOR_END: nut

// ANCHOR: flips
/// The times at which the body flips, if it starts with a rate of `(1, tilt)` in its
/// middle plane and in the plane of the largest moment.
fn flips(inertia: Inertia, tilt: f64, end: f64) -> Vec<f64> {
    let dt = 0.001;
    let start = RigidBody {
        inertia,
        attitude: Rotor3::IDENTITY,
        momentum: inertia.momentum(Bivector3::new(0.0, 1.0, tilt)),
    };
    let steps = (end / dt).round() as u32;
    let (_, times) =
        (1..=steps).fold((start, Vec::new()), |(body, mut times), step| {
            let next = body.free_step(dt);
            if body.momentum.zx * next.momentum.zx < 0.0 {
                times.push(f64::from(step) * dt);
            }
            (next, times)
        });
    times
}
// ANCHOR_END: flips

fn main() -> Result<(), &'static str> {
    let inertia = wing_nut().ok_or("no principal axes")?;
    // ANCHOR: table
    let Inertia { yz, zx, xy } = inertia;
    println!("moments: yz {yz:.2}, zx {zx:.2}, xy {xy:.2}");
    println!("tilt      first flip   from flip to flip");
    for tilt in [1e-1, 1e-2, 1e-3, 1e-4] {
        let times = flips(inertia, tilt, 200.0);
        let gaps: Vec<_> = times
            .windows(2)
            .map(|pair| format!("{:6.2}", pair[1] - pair[0]))
            .take(4)
            .collect();
        println!("{tilt:<7}   {:6.2}      {}", times[0], gaps.join(" "));
    }
    // ANCHOR_END: table

    // ANCHOR: growth
    // How fast a small disturbance grows, from the equation of motion.
    let growth = ((zx - yz) * (xy - zx) / (yz * xy)).sqrt();
    println!(
        "\ngrowth {growth:.4}, 2 ln(10) / growth = {:.2}",
        2.0 * 10f64.ln() / growth
    );
    // ANCHOR_END: growth
    Ok(())
}
