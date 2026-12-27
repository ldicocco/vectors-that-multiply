// harness: run
//! The energy of a plucked string over many periods, with two methods.
//!
//! Run with: `cargo run --example ch18_lattice`

use bladeworks::mechanics::{Many, Motion, rk4_step};

/// The number of beads between the two fixed ends of the string, and their distance.
const BEADS: usize = 99;
const DX: f64 = 1.0 / (BEADS + 1) as f64;

// ANCHOR: string
/// The heights of all beads: one point in a space with 99 dimensions.
type Heights = Many<f64, BEADS>;

/// The height next to a bead, or zero at the ends of the string.
fn neighbor(u: &Heights, k: usize, step: isize) -> f64 {
    let place = k.checked_add_signed(step);
    place.and_then(|k| u.0.get(k)).copied().unwrap_or(0.0)
}

/// The acceleration `∂²u/∂x²` of every bead.
fn pull(u: Heights) -> Heights {
    Many(std::array::from_fn(|k| {
        (neighbor(&u, k, -1) - 2.0 * u.0[k] + neighbor(&u, k, 1)) / (DX * DX)
    }))
}

/// Hamilton's function: a sum over the beads, and one over the pieces between them.
fn energy(string: &Motion<Heights>) -> f64 {
    let kinetic: f64 = string.velocity.0.iter().map(|p| p * p / 2.0).sum();
    let first = string.position.0[0];
    let slopes =
        (0..BEADS).map(|k| neighbor(&string.position, k, 1) - string.position.0[k]);
    let slopes = slopes.chain([first]).map(|s| (s / DX).powi(2) / 2.0);
    (kinetic + slopes.sum::<f64>()) * DX
}
// ANCHOR_END: string

fn main() {
    // ANCHOR: test
    let plucked = |k: usize| {
        let x = (k + 1) as f64 * DX;
        (x / 0.3).min((1.0 - x) / 0.7) * 0.1
    };
    let start = Motion {
        position: Many(std::array::from_fn(plucked)),
        velocity: Many([0.0; BEADS]),
    };
    // In one period, every wave runs to both ends and back.
    let (period, dt) = (2.0, DX / 2.0);
    let steps = (period / dt).round() as u32;
    let rate = |s: Motion<Heights>| Motion {
        position: s.velocity,
        velocity: pull(s.position),
    };
    let [mut a, mut b] = [start; 2];
    println!("periods   leapfrog   Runge-Kutta");
    let mut done = 0;
    for periods in [0, 1, 10, 100, 1000] {
        for _ in done..periods * steps {
            a = a.leapfrog(dt, pull);
            b = rk4_step(b, dt, rate);
        }
        done = periods * steps;
        let [a, b] = [a, b].map(|s| energy(&s) / energy(&start));
        println!("{periods:7}   {a:8.4}   {b:11.4}");
    }
    // ANCHOR_END: test
}
