// harness: run
//! A derivative on a grid that keeps the laws of the derivative exactly.
//!
//! Run with: `cargo run --example ch03_exact_zero`

use bladeworks::Blade;
use bladeworks::grid::GridField;
use bladeworks::random::Random;

/// The point of the algebra and of the grid that has no direction.
const POINT: Blade = Blade::SCALAR;

// ANCHOR: random
/// Random whole numbers from -9 to 9 on all points, edges, faces and cells.
fn random_field<const D: usize>(size: [usize; D], seed: u64) -> GridField<i64, D> {
    let mut random = Random::new(seed);
    let blades = (0..1 << D).map(Blade::from_bits);
    GridField::from_fn(size, blades, |_, _| {
        random.between(-9.5, 9.5).round() as i64
    })
}

/// The largest number in a field, without its sign.
fn largest<const D: usize>(field: &GridField<i64, D>) -> i64 {
    field.numbers().map(|x| x.abs()).max().unwrap_or(0)
}
// ANCHOR_END: random

// ANCHOR: naive
/// The gradient of a field of numbers with all components at the same points: half the
/// difference between the neighbors on both sides.
fn naive_gradient(f: &GridField<f64, 2>) -> GridField<f64, 2> {
    let [n, m] = f.size();
    let edges = [0, 1].map(Blade::vector);
    GridField::from_fn(f.size(), edges, |edge, [i, j]| {
        let [next, previous] = if edge == edges[0] {
            [[(i + 1) % n, j], [(i + n - 1) % n, j]]
        } else {
            [[i, (j + 1) % m], [i, (j + m - 1) % m]]
        };
        (f.at(POINT, next) - f.at(POINT, previous)) / 2.0
    })
}
// ANCHOR_END: naive

fn main() {
    // ANCHOR: laws
    let f = random_field([6, 5, 4], 31);
    println!("largest number in space");
    println!("  F                {:3}", largest(&f));
    println!("  ∇∧F              {:3}", largest(&f.outer()));
    println!("  ∇∧(∇∧F)          {:3}", largest(&f.outer().outer()));
    println!("  ∇·F              {:3}", largest(&f.inner()));
    println!("  ∇·(∇·F)          {:3}", largest(&f.inner().inner()));
    // ANCHOR_END: laws

    // ANCHOR: stokes
    // The rotation in a patch of 3 by 2 faces, and the way around the patch.
    let v = random_field([8, 7], 32).grade(1);
    let (e1, e2, face) = (Blade::vector(0), Blade::vector(1), Blade::from_bits(0b11));
    let rotation = v.outer();
    let inside: i64 = (2..5)
        .flat_map(|i| (3..5).map(move |j| [i, j]))
        .map(|point| rotation.at(face, point))
        .sum();
    let bottom_and_top = (2..5).map(|i| v.at(e1, [i, 3]) - v.at(e1, [i, 5]));
    let right_and_left = (3..5).map(|j| v.at(e2, [5, j]) - v.at(e2, [2, j]));
    let around: i64 = bottom_and_top.chain(right_and_left).sum();
    println!("\nrotation inside {inside}, circulation around {around}");
    // ANCHOR_END: stokes

    // ANCHOR: board
    let sign = |_, [i, j]: [usize; 2]| if (i + j) % 2 == 0 { 1.0 } else { -1.0 };
    let board = GridField::from_fn([8, 8], [POINT], sign);
    let size = |x: GridField<f64, 2>| x.dot(&x);
    let (naive, edges) = (naive_gradient(&board), board.outer());
    println!("\na checkerboard, sum of squares: {}", size(board));
    println!("  gradient, all at the points   {}", size(naive));
    println!("  gradient, on the edges        {}", size(edges));
    // ANCHOR_END: board
}
