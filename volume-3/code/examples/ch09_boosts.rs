// harness: run
//! A clock and a rod in motion, rapidities that add up, and what is left of two boosts.
//!
//! Run with: `cargo run --example ch09_boosts`

use bladeworks::Versor;
use bladeworks::algebra::Sta;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, event, observe};

/// The ordinary speed of a motion, for the observer `γ0`.
fn speed(boost: Versor<Sta>) -> f64 {
    let u = boost.velocity();
    let (time, distance) = observe(u, Spacetime::basis(0));
    distance.norm() / time
}

fn main() {
    // ANCHOR: classics
    // Somebody flies past with 0.6 of the speed of light, with a clock and a rod.
    let boost = Versor::boost(Vector3::E1 * 0.6_f64.atanh());
    let here = Vector3::default();
    let events = [
        ("the clock shows 1", event(1.0, here)),
        ("the front end of the rod", event(0.0, Vector3::E1)),
    ];
    for (name, x) in events {
        println!("{name:25} {:.2}", boost.apply(x));
    }
    // Where is the front end when the time is 0 for us?
    let [u, front] = events.map(|(_, x)| boost.apply(x));
    let [step, late] = [u, front].map(|x| x.scalar_product(Spacetime::basis(0)));
    println!(
        "the front end at the time 0: {:.2}",
        front - u * (late / step)
    );
    // ANCHOR_END: classics

    // ANCHOR: add
    let step = Versor::boost(Vector3::E1 * 0.5_f64.atanh());
    let mut total = Versor::identity();
    println!("\nstages  rapidity     speed");
    for stage in 1..=6 {
        total = step * total;
        let rapidity = f64::from(stage) * 0.5_f64.atanh();
        println!("{stage:6}  {rapidity:8.4}  {:8.6}", speed(total));
    }
    // ANCHOR_END: add

    // ANCHOR: precision
    // The energy as a multiple of the rest energy.
    let particles = [
        ("electron in a television tube", 1.05),
        ("proton in the LHC", 7247.0),
        ("cosmic ray of 1991", 3.4e11),
    ];
    println!("\n                               rapidity   1 - v, naive   1 - v");
    for (name, energy) in particles {
        let rapidity: f64 = f64::acosh(energy);
        let naive = 1.0 - rapidity.tanh();
        let better = 2.0 / ((2.0 * rapidity).exp() + 1.0);
        println!("{name:30} {rapidity:8.3}   {naive:12.3e}   {better:.3e}");
    }
    // ANCHOR_END: precision

    // ANCHOR: wigner
    println!("\nboosts along e1, then along e2      turn     formula");
    for speed in [0.01_f64, 0.5, 0.9, 0.999] {
        let alpha = speed.atanh();
        let boosts =
            Versor::boost(Vector3::E2 * alpha) * Versor::boost(Vector3::E1 * alpha);
        if let Some((_, turn)) = boosts.boost_and_turn() {
            let formula = 2.0 * (alpha / 2.0).tanh().powi(2).atan();
            let [angle, formula] = [turn.log().xy, formula].map(f64::to_degrees);
            println!(
                "both with {speed:5.3}                 {angle:8.4}°   {formula:8.4}°"
            );
        }
    }
    // ANCHOR_END: wigner
}
