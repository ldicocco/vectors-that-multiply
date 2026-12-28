// harness: run
//! A thousand years of a planet, with the same amount of work for each method.
//!
//! Run with: `cargo run --example ch03_long_run`

use std::f64::consts::TAU;

use bladeworks::mechanics::{Motion, euler_step, midpoint_step, rk4_step};
use bladeworks::plane::Vector2;

type State = Motion<Vector2>;

/// The attraction of the Sun, with the distance in astronomical units and one year as
/// 2π.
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

// ANCHOR: energy
/// Kinetic and potential energy, per unit of mass.
fn energy(state: State) -> f64 {
    state.velocity.length_squared() / 2.0 - 1.0 / state.position.length()
}
// ANCHOR_END: energy

fn main() {
    // ANCHOR: run
    // An orbit between 0.8 and 1.2 astronomical units. Its year is 2π long.
    let start = Motion {
        position: Vector2::new(0.8, 0.0),
        velocity: Vector2::new(0.0, 1.5_f64.sqrt()),
    };
    // Each method may compute the force 400 times a year.
    type Method = (&'static str, u32, fn(State, f64) -> State);
    let methods: [Method; 4] = [
        ("Euler", 400, |state, dt| euler_step(state, dt, rate)),
        ("midpoint", 200, |state, dt| midpoint_step(state, dt, rate)),
        ("Runge-Kutta 4", 100, |state, dt| rk4_step(state, dt, rate)),
        ("leapfrog", 400, |state, dt| state.leapfrog(dt, gravity)),
    ];
    let years = [1, 10, 100, 1000];
    println!("largest relative error of the energy, up to this year");
    println!("{:<14} {:>8} {:>8} {:>8} {:>8}", "", 1, 10, 100, 1000);
    for (name, steps, step) in methods {
        let dt = TAU / f64::from(steps);
        let (mut state, mut worst) = (start, 0.0_f64);
        print!("{name:<14}");
        for year in 1..=years[3] {
            for _ in 0..steps {
                state = step(state, dt);
                let error = energy(state) / energy(start) - 1.0;
                worst = worst.max(error.abs());
            }
            if years.contains(&year) {
                print!(" {worst:8.0e}");
            }
        }
        println!();
    }
    // ANCHOR_END: run
}
