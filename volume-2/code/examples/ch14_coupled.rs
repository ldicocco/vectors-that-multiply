// harness: run
//! Two pendulums, joined by a weak spring, pass their energy back and forth.
//!
//! Run with: `cargo run --example ch14_coupled`

use bladeworks::modes::{Mode, modes};
use bladeworks::{Dual, Real};

// ANCHOR: potential
/// The potential energy for small angles, divided by the square of the length: two rods
/// of 1 m with weights of 1 kg, and a spring between the weights.
fn potential<T: Real>([a, b]: [T; 2]) -> T {
    let gravity = T::from(9.81);
    let spring = T::from(1.0);
    let heights = (T::ONE - a.cos()) + (T::ONE - b.cos());
    let stretch = b.sin() - a.sin();
    gravity * heights + spring * stretch * stretch / T::from(2.0)
}
// ANCHOR_END: potential

// ANCHOR: superpose
/// The angles after a time, if the motion starts at rest: a sum over the modes, each
/// with its own cosine.
fn motion(modes: [Mode<2>; 2], start: [f64; 2], time: f64) -> [f64; 2] {
    modes.iter().fold([0.0, 0.0], |sum, mode| {
        // How much of this pattern is in the start. The masses are 1.
        let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
        let share = dot(start, mode.shape) / dot(mode.shape, mode.shape);
        let swing = share * (mode.square.sqrt() * time).cos();
        [
            sum[0] + swing * mode.shape[0],
            sum[1] + swing * mode.shape[1],
        ]
    })
}
// ANCHOR_END: superpose

fn main() {
    // ANCHOR: report
    let found = modes([1.0, 1.0], potential::<Dual<Dual>>, [0.0, 0.0]);
    for Mode {
        square,
        shape: [a, b],
    } in found
    {
        let kind = if a * b > 0.0 {
            "together"
        } else {
            "against each other"
        };
        println!("ω² = {square:.2}, period {:.3} s: {kind}", period(square));
    }

    // Only the first pendulum is pulled aside, by 5 degrees.
    println!("\ntime    first    second   (largest angle within one swing)");
    for beat in 0..=5 {
        let time = 5.0 * f64::from(beat);
        let within =
            (0..200).map(|i| motion(found, [5.0, 0.0], time + 0.01 * f64::from(i)));
        let [a, b] = within.fold([0.0_f64; 2], |[a, b], [x, y]| {
            [a.max(x.abs()), b.max(y.abs())]
        });
        println!("{time:4}    {a:4.2}°    {b:4.2}°");
    }
    let [slow, fast] = found.map(|mode| mode.square.sqrt());
    println!(
        "time for one exchange: {:.1} s",
        std::f64::consts::PI / (fast - slow)
    );
    // ANCHOR_END: report
}

fn period(square: f64) -> f64 {
    std::f64::consts::TAU / square.sqrt()
}
