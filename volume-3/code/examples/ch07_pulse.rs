// harness: run
//! A flash of light hits a glass plate, on a line of grid points.
//!
//! Run with: `cargo run --example ch07_pulse`

use bladeworks::Blade;
use bladeworks::grid::GridField;
use std::f64::consts::PI;

type Line = GridField<f64, 1>;

/// The electric field lives on the points, the magnetic field on the edges between
/// them.
const E: Blade = Blade::SCALAR;
const B: Blade = Blade::vector(0);

const POINTS: usize = 1200;
/// The glass begins here.
const GLASS: usize = 600;
const INDEX: f64 = 1.5;

// ANCHOR: step
/// One step of the time 1/2. In glass, the electric field answers more slowly.
fn step(field: &mut Line, softness: &Line) {
    let dt = 0.5;
    field.leap(1, dt);
    let change = field.nabla().grade(0).times(softness);
    field.add_scaled(&change, -dt);
}
// ANCHOR_END: step

// ANCHOR: start
/// A smooth pulse, 60 points wide, that runs to the right.
fn pulse(x: f64) -> f64 {
    let from_center = (x - 300.0) / 60.0;
    if from_center.abs() < 0.5 {
        (PI * from_center).cos().powi(2)
    } else {
        0.0
    }
}
// ANCHOR_END: start

fn main() {
    // ANCHOR: main
    let softness = Line::from_fn([POINTS], [E], |_, [i]| {
        if i < GLASS {
            1.0
        } else {
            1.0 / (INDEX * INDEX)
        }
    });
    // The magnetic field is half a point further, and half a step (1/4) earlier.
    let mut field = Line::from_fn([POINTS], [E, B], |blade, [i]| {
        let x = i as f64;
        if blade == E {
            pulse(x)
        } else {
            pulse(x + 0.75)
        }
    });
    println!("time   highest point   lowest point");
    for time in 0..=600 {
        if time % 120 == 0 {
            let values = (0..POINTS).map(|i| (field.at(E, [i]), i));
            let (high, there) = values
                .clone()
                .fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
            let (low, here) =
                values.fold((0.0, 0), |a, b| if b.0 < a.0 { b } else { a });
            print!("{time:4}   {high:6.3} at {there:4}");
            if low < -0.01 {
                print!("  {low:6.3} at {here:4}");
            }
            println!();
        }
        step(&mut field, &softness);
        step(&mut field, &softness);
    }
    println!(
        "reflected by the formula: {:.3}",
        (1.0 - INDEX) / (1.0 + INDEX)
    );
    println!("transmitted:              {:.3}", 2.0 / (1.0 + INDEX));
    // ANCHOR_END: main
}
