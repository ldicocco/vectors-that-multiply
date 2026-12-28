// harness: run
//! From beads to a string, and a test of the principle of stationary action.
//!
//! Run with: `cargo run --example ch16_string`

use std::f64::consts::PI;

// ANCHOR: tones
/// The frequency of a tone of a chain of beads, with the length, the mass and the
/// tension 1. The lowest tone has the number 1.
fn tone(beads: u32, number: u32) -> f64 {
    let springs = f64::from(beads + 1);
    2.0 * springs * (PI * f64::from(number) / (2.0 * springs)).sin()
}
// ANCHOR_END: tones

/// The number of springs, the distance between the beads, and the time step.
const SPRINGS: usize = 100;
const DX: f64 = 1.0 / SPRINGS as f64;
const DT: f64 = DX / 2.0;

// ANCHOR: action
/// The heights of all beads at all times. The first index counts the time.
type Motion = Vec<Vec<f64>>;

/// Kinetic minus potential energy, summed over all beads, all springs and all steps.
fn action(u: &Motion) -> f64 {
    let kinetic = |rows: &[Vec<f64>]| {
        let speeds = rows[0].iter().zip(&rows[1]).map(|(a, b)| (b - a) / DT);
        speeds.map(|v| v * v / 2.0).sum::<f64>()
    };
    let potential = |row: &Vec<f64>| {
        let slopes = row.windows(2).map(|ends| (ends[1] - ends[0]) / DX);
        slopes.map(|s| s * s / 2.0).sum::<f64>()
    };
    let kinetic: f64 = u.windows(2).map(kinetic).sum();
    let potential: f64 = u.iter().map(potential).sum();
    (kinetic - potential) * DX * DT
}
// ANCHOR_END: action

// ANCHOR: motion
/// The motion of a plucked string. `speed` is the speed of the waves, which should be
/// 1.
fn plucked(speed: f64) -> Motion {
    let place = |k: usize| k as f64 * DX;
    let start: Vec<f64> = (0..=SPRINGS)
        .map(place)
        .map(|x| (x / 0.3).min((1.0 - x) / 0.7) * 0.1)
        .collect();
    let ratio = (speed * DT / DX).powi(2);
    let mut rows = vec![start.clone(), start];
    for _ in 1..SPRINGS * 2 {
        let [before, now] = [&rows[rows.len() - 2], &rows[rows.len() - 1]];
        let mut next = now.clone();
        for k in 1..SPRINGS {
            let bend = now[k - 1] - 2.0 * now[k] + now[k + 1];
            next[k] = 2.0 * now[k] - before[k] + ratio * bend;
        }
        rows.push(next);
    }
    rows
}
// ANCHOR_END: motion

// ANCHOR: disturb
/// Adds a small motion that is zero at both ends of the string and at both ends of the
/// time, with some arcs in time and some arcs along the string.
fn disturb(u: &Motion, size: f64, [in_time, in_space]: [f64; 2]) -> Motion {
    let last = (u.len() - 1) as f64;
    let mut u = u.clone();
    for (n, row) in u.iter_mut().enumerate() {
        for (k, height) in row.iter_mut().enumerate() {
            let [t, x] = [n as f64 / last, k as f64 / SPRINGS as f64];
            *height += size * (in_time * PI * t).sin() * (in_space * PI * x).sin();
        }
    }
    u
}
// ANCHOR_END: disturb

fn main() {
    println!("tone    9 beads   99 beads  999 beads    string");
    for number in [1, 2, 3, 9] {
        let [a, b, c] = [9, 99, 999].map(|beads| tone(beads, number));
        println!(
            "{number:4} {a:10.4} {b:10.4} {c:10.4} {:9.4}",
            PI * f64::from(number)
        );
    }

    // ANCHOR: test
    let (right, wrong) = (plucked(1.0), plucked(0.9));
    println!("\nchange of the action, divided by the square of the disturbance");
    println!("size    speed 1, 3 arcs   speed 1, 1 arc   speed 0.9, 1 arc");
    for size in [0.1, 0.01, 0.001] {
        let change = |u: &Motion, arcs| {
            (action(&disturb(u, size, arcs)) - action(u)) / (size * size)
        };
        let a = change(&right, [2.0, 3.0]);
        let b = change(&right, [2.0, 1.0]);
        let c = change(&wrong, [2.0, 1.0]);
        println!("{size:5}   {a:15.3}   {b:14.3}   {c:16.3}");
    }
    // ANCHOR_END: test
}
