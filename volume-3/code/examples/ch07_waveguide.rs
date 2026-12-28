// harness: run
//! Microwaves in a metal channel: below a certain frequency, nothing gets through.
//!
//! Run with: `cargo run --example ch07_waveguide`

use bladeworks::Blade;
use bladeworks::grid::GridField;
use std::f64::consts::PI;
use std::ops::Range;

type Plane = GridField<f64, 2>;

/// The electric field is perpendicular to the plane of the grid: one number per point.
const E: Blade = Blade::SCALAR;

/// The points along the channel, and across it. The first row is metal, and since the
/// grid closes in itself, it is the wall on both sides.
const SIZE: [usize; 2] = [360, 16];

/// The step of time. The limit is `1/√2`.
const DT: f64 = 0.7;

// ANCHOR: walls
/// What a step leaves of the field: no electric field in the metal, everything in the
/// channel, and a little less of both fields toward the two ends.
fn walls() -> Plane {
    let [length, _] = SIZE;
    let all = [E, Blade::vector(0), Blade::vector(1)];
    Plane::from_fn(SIZE, all, |blade, [i, j]| {
        let to_end = i.min(length - 1 - i) as f64;
        let depth = (1.0 - to_end / 100.0).max(0.0);
        if blade == E && j == 0 {
            0.0
        } else {
            1.0 - 0.1 * depth * depth
        }
    })
}
// ANCHOR_END: walls

// ANCHOR: run
/// The electric field in the channel, driven with one frequency for a long time.
///
/// The frequency is given as a multiple of the one whose half wave fits into the
/// channel. The result is two snapshots, about a quarter of a period apart.
fn run(frequency: f64) -> Snapshots {
    let width = SIZE[1] as f64;
    let rate = frequency * PI / width;
    let antenna = Plane::from_fn(SIZE, [E], |_, [i, j]| {
        if i == 110 {
            (PI * j as f64 / width).sin()
        } else {
            0.0
        }
    });
    let walls = walls();
    let mut field = Plane::zero(SIZE);
    let mut run_until = |steps: Range<u32>| {
        for time in steps.map(|k| f64::from(k) * DT) {
            field.leap(1, DT);
            field.leap(0, DT);
            // Switched on smoothly, so that only one frequency is left in the end.
            let strength = (PI / 2.0 * (time / 4000.0).min(1.0)).sin().powi(2);
            field.add_scaled(&antenna, strength * (rate * time).sin() * DT);
            field = field.times(&walls);
        }
        field.grade(0)
    };
    let quarter = (PI / 2.0 / rate / DT).round() as u32;
    Snapshots {
        first: run_until(0..9000),
        second: run_until(9000..9000 + quarter),
        turn: rate * f64::from(quarter) * DT,
    }
}
// ANCHOR_END: run

// ANCHOR: amplitude
/// The electric field at two moments, and the angle by which the swing goes on between.
struct Snapshots {
    first: Plane,
    second: Plane,
    turn: f64,
}

impl Snapshots {
    /// The largest value that the field reaches in the middle of the channel.
    fn amplitude(&self, along: usize) -> f64 {
        let at = [along, SIZE[1] / 2];
        let (now, later) = (self.first.at(E, at), self.second.at(E, at));
        // `now` is A cos φ, and `later` is A cos(φ + turn).
        let sine = (now * self.turn.cos() - later) / self.turn.sin();
        now.hypot(sine)
    }
}
// ANCHOR_END: amplitude

fn main() {
    // ANCHOR: table
    println!("frequency   after 30 points   60 points   what the formula says");
    let width = SIZE[1] as f64;
    for frequency in [0.5, 0.8, 0.95, 1.1, 1.3, 2.0] {
        let field = run(frequency);
        let [near, a, b] = [120, 150, 180].map(|along| field.amplitude(along));
        let rate = PI / width * (1.0 - frequency * frequency).abs().sqrt();
        let formula = if frequency < 1.0 {
            format!("{:.3}   {:.3}", (-rate * 30.0).exp(), (-rate * 60.0).exp())
        } else {
            format!("a wave of the length {:.0}", 2.0 * PI / rate)
        };
        println!(
            "{frequency:7.2}     {:13.3}   {:9.3}   {formula}",
            a / near,
            b / near
        );
    }
    // ANCHOR_END: table
}
