// harness: run
//! A double pendulum and a planet, each simulated from its Lagrangian alone.
//!
//! Run with: `cargo run --example ch09_double_pendulum`

use bladeworks::Real;
use bladeworks::lagrange::{Coordinates, Lagrangian, accelerations, energy, momenta};
use bladeworks::mechanics::{Many, Motion, rk4_step};

// ANCHOR: pendulum
/// Two rods of 1 m that hang from each other, with a weight of 1 kg at each end.
struct DoublePendulum;

impl Lagrangian<2> for DoublePendulum {
    /// `a` and `b` are the angles of the rods from the vertical, `u` and `v` their
    /// rates.
    fn value<T: Real>(&self, [a, b]: [T; 2], [u, v]: [T; 2]) -> T {
        let half = T::from(0.5);
        let kinetic = u * u + half * v * v + u * v * (a - b).cos();
        let height = -(a.cos() + a.cos() + b.cos());
        kinetic - T::from(9.81) * height
    }
}
// ANCHOR_END: pendulum

// ANCHOR: planet
/// A planet in polar coordinates, around a star of strength 1.
struct Planet;

impl Lagrangian<2> for Planet {
    fn value<T: Real>(&self, [r, _angle]: [T; 2], [speed, turn]: [T; 2]) -> T {
        T::from(0.5) * (speed * speed + r * r * turn * turn) + T::ONE / r
    }
}
// ANCHOR_END: planet

// ANCHOR: follow
/// One step of a simulation of any system.
fn step<const N: usize>(
    system: &impl Lagrangian<N>,
    at: Coordinates<N>,
    dt: f64,
) -> Coordinates<N> {
    rk4_step(at, dt, |at| Motion {
        position: at.velocity,
        // Without an answer, the result is not a number, and the table shows it.
        velocity: Many(accelerations(system, at).unwrap_or([f64::NAN; N])),
    })
}
// ANCHOR_END: follow

fn main() -> Result<(), &'static str> {
    // ANCHOR: swing
    let start = Motion {
        position: Many([2.0, 1.0]),
        velocity: Many([0.0, 0.0]),
    };
    println!("time    angles of the rods    energy");
    for second in 0..=5 {
        let end =
            (0..1_000 * second).fold(start, |at, _| step(&DoublePendulum, at, 0.001));
        let [a, b] = end.position.0;
        let energy = energy(&DoublePendulum, end);
        println!("{second:3}    {a:8.3} {b:8.3}    {energy:.6}");
    }
    // ANCHOR_END: swing

    // ANCHOR: polar
    let at = Motion {
        position: Many([2.0, 0.3]),
        velocity: Many([0.1, 0.4]),
    };
    let [radial, angular] = accelerations(&Planet, at).ok_or("no mass")?;
    println!("\nplanet: r'' = {radial:.4}, angle'' = {angular:.4}");
    println!("r turn² - 1/r² = {:.4}", 2.0 * 0.4 * 0.4 - 0.25);
    println!("momentum of the angle = {:.4}", momenta(&Planet, at)[1]);
    // ANCHOR_END: polar
    Ok(())
}
