// harness: run
//! What a simulation of light keeps exactly, and what happens if its steps are too
//! large.
//!
//! Run with: `cargo run --release --example ch07_exact`

use bladeworks::Blade;
use bladeworks::grid::GridField;
use bladeworks::random::Random;
use std::f64::consts::TAU;

type Field = GridField<f64, 3>;

// ANCHOR: start
/// A wild field in a box: a random number on every edge.
fn random_edges(random: &mut Random) -> Field {
    let edges = [0, 1, 2].map(Blade::vector);
    Field::from_fn([12; 3], edges, |_, _| random.between(-1.0, 1.0))
}

/// The electric field is random, and the magnetic one is `∇ ∧ A` with a random `A`.
fn random_field(random: &mut Random) -> Field {
    let mut field = random_edges(random).outer();
    field.add_scaled(&random_edges(random), 1.0);
    field
}
// ANCHOR_END: start

fn largest(field: &Field) -> f64 {
    field.numbers().map(f64::abs).fold(0.0, f64::max)
}

// ANCHOR: speed
/// The speed of a wave on a square grid, with `cells` points per wavelength.
fn speed(cells: usize, diagonal: bool) -> f64 {
    let dt = 0.5;
    let rate = TAU / cells as f64;
    let wave = |_, [i, j]: [usize; 2]| {
        let phase = if diagonal { i + j } else { i };
        (rate * phase as f64).cos()
    };
    let start = GridField::from_fn([cells; 2], [Blade::SCALAR], wave);
    // A standing wave. After one step, it has the size `cos(ω dt)`.
    let mut field = start.clone();
    field.leap(1, dt / 2.0);
    field.leap(0, dt);
    let frequency = (field.dot(&start) / start.dot(&start)).acos() / dt;
    let along = if diagonal { rate * 2f64.sqrt() } else { rate };
    frequency / along
}
// ANCHOR_END: speed

fn main() {
    // ANCHOR: charge
    let mut field = random_field(&mut Random::new(71));
    let electric_charge = field.inner().grade(0);
    for _ in 0..2000 {
        field.leap(1, 0.5);
        field.leap(2, 0.5);
    }
    let mut change = field.inner().grade(0);
    change.add_scaled(&electric_charge, -1.0);
    let magnetic_charge = field.outer().grade(3);
    println!("after 2000 steps");
    println!(
        "  largest component of the field      {:.0}",
        largest(&field)
    );
    println!(
        "  magnetic charge   below 1e-11: {}",
        largest(&magnetic_charge) < 1e-11
    );
    println!(
        "  change of charge  below 1e-11: {}",
        largest(&change) < 1e-11
    );
    // ANCHOR_END: charge

    // ANCHOR: limit
    println!("\nlargest component after   50 steps   100 steps   200 steps");
    for dt in [0.50, 0.57, 0.58, 0.60] {
        let mut field = random_field(&mut Random::new(71));
        let sizes = [50, 50, 100].map(|steps| {
            for _ in 0..steps {
                field.leap(1, dt);
                field.leap(2, dt);
            }
            largest(&field)
        });
        let [a, b, c] = sizes.map(|size| match size {
            0.0..1000.0 => format!("{size:.0}"),
            _ => format!("{size:.0e}"),
        });
        println!("  dt = {dt:.2}               {a:>9}   {b:>9}   {c:>9}");
    }
    // ANCHOR_END: limit

    // ANCHOR: speeds
    println!("\nspeed of a wave   along the grid   diagonal");
    for cells in [4, 8, 16, 32, 64] {
        println!(
            "{cells:3} cells long     {:14.4}   {:8.4}",
            speed(cells, false),
            speed(cells, true)
        );
    }
    // ANCHOR_END: speeds
}
