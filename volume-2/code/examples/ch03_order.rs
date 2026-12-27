// harness: run
//! How the error of a method shrinks with the step, and where that ends.
//!
//! Run with: `cargo run --example ch03_order`

use bladeworks::mechanics::{Motion, euler_step, midpoint_step, rk4_step};
use bladeworks::plane::Vector2;
use bladeworks::space::{Bivector3, Even3, Rotor3};

// ANCHOR: problem
type State = Motion<Vector2>;

/// The attraction of a center, in units in which its strength is 1.
fn gravity(position: Vector2) -> Vector2 {
    let r = position.length();
    position * (-1.0 / (r * r * r))
}

fn rate(state: State) -> State {
    Motion {
        position: state.velocity,
        velocity: gravity(state.position),
    }
}
// ANCHOR_END: problem

// ANCHOR: error
/// How far a planet is from its starting point after one revolution on a circle.
fn error(steps: u32, step: impl Fn(State, f64) -> State) -> f64 {
    let start = Motion {
        position: Vector2::E1,
        velocity: Vector2::E2,
    };
    let dt = std::f64::consts::TAU / f64::from(steps);
    let end = (0..steps).fold(start, |state, _| step(state, dt));
    (end.position - start.position).length()
}
// ANCHOR_END: error

fn main() -> Result<(), &'static str> {
    // ANCHOR: table
    type Method = (&'static str, fn(State, f64) -> State);
    let methods: [Method; 4] = [
        ("Euler", |state, dt| euler_step(state, dt, rate)),
        ("midpoint", |state, dt| midpoint_step(state, dt, rate)),
        ("leapfrog", |state, dt| state.leapfrog(dt, gravity)),
        ("Runge-Kutta 4", |state, dt| rk4_step(state, dt, rate)),
    ];
    println!("error after one revolution, for 200, 400 and 800 steps");
    for (name, step) in methods {
        let [a, b, c] = [200, 400, 800].map(|steps| error(steps, step));
        println!("{name:<14} {a:.1e}  {b:.1e}  {c:.1e}   ratio {:4.1}", b / c);
    }
    // ANCHOR_END: table

    // ANCHOR: floor
    println!("\nRunge-Kutta 4 with more and more steps");
    for steps in [100, 1_000, 10_000, 100_000] {
        let error = error(steps, |state, dt| rk4_step(state, dt, rate));
        println!("{steps:7} steps: error {error:.0e}");
    }
    // ANCHOR_END: floor

    // ANCHOR: time
    let step = 0.1;
    let added = (0..10_000_000).fold(0.0, |t, _| t + step);
    println!("\nten million times 0.1 is {added:.6}");
    println!("ten million   * 0.1 is {:.6}", 10_000_000.0 * step);
    // ANCHOR_END: time

    // ANCHOR: rotors
    // A rate that changes its plane. The body's frame follows it.
    let rate = |t: f64| Bivector3::E12 * 2.0 + Bivector3::E23 * t;
    let turn = |steps: u32| {
        let dt = 3.0 / f64::from(steps);
        let middle = |i: u32| rate((f64::from(i) + 0.5) * dt);
        // Add the change, as for a vector.
        let added = (0..steps).fold(Even3::ONE, |r, i| r + r * middle(i) * (-dt / 2.0));
        // Turn by a rotor.
        let turned =
            (0..steps).fold(Rotor3::IDENTITY, |r, i| r * Rotor3::exp(middle(i) * dt));
        (added, turned)
    };
    let (_, exact) = turn(100_000);
    println!("\nsteps   length if added   error if added   error if turned");
    for steps in [50, 100, 200] {
        let (added, turned) = turn(steps);
        let length = added.length_squared().sqrt();
        let added = Rotor3::normalize(added).ok_or("nothing left")?;
        let error = |r: Rotor3| (r.inverse() * exact).log().area();
        let [added, turned] = [added, turned].map(error);
        println!("{steps:5}   {length:15.4}   {added:14.1e}   {turned:15.1e}");
    }
    // ANCHOR_END: rotors
    Ok(())
}
