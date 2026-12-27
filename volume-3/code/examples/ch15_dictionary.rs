// harness: run
//! The columns of Dirac and the even elements of spacetime, compared.
//!
//! Run with: `cargo run --example ch15_dictionary`

use bladeworks::Approx;
use bladeworks::algebra::{Sta, blades};
use bladeworks::blade::Blade;
use bladeworks::plane::Even2;
use bladeworks::random::Random;
use bladeworks::spacetime::Spacetime;
use bladeworks::spinor::{flow, phase_plane};

// ANCHOR: matrices
/// Four complex numbers, as in the books.
type Column = [Even2; 4];

/// The unit imaginary.
const I: Even2 = Even2::new(0.0, 1.0);

/// Dirac's matrices with an upper index, in the usual form.
const UPPER: [fn(Column) -> Column; 4] = [
    |[a, b, c, d]| [a, b, -c, -d],
    |[a, b, c, d]| [d, c, -b, -a],
    |[a, b, c, d]| [d * -I, c * I, b * I, a * -I],
    |[a, b, c, d]| [c, -d, -a, b],
];

/// The matrix of the *vector* `γ_k`. For the directions of space, the sign changes.
fn vector(k: usize, column: Column) -> Column {
    let image = UPPER[k](column);
    if k == 0 { image } else { image.map(|z| -z) }
}
// ANCHOR_END: matrices

// ANCHOR: column
/// The column of an even element: its matrix, applied to the first column of all.
fn column(state: Spacetime) -> Column {
    let first = [1.0, 0.0, 0.0, 0.0].map(Even2::from);
    let mut sum = [0.0; 4].map(Even2::from);
    for (blade, x) in state.terms() {
        // The matrix that stands on the right acts first.
        let factors: Vec<_> = blade.factors().collect();
        let image = factors
            .iter()
            .rev()
            .fold(first, |c, &k| vector(k as usize, c));
        for (total, z) in sum.iter_mut().zip(image) {
            *total += z * x;
        }
    }
    sum
}
// ANCHOR_END: column

fn close(a: Column, b: Column) -> bool {
    a.iter().zip(&b).all(|(x, y)| x.is_close(y))
}

/// The number `ψ̄ φ = ψ† γ^0 φ` of the books.
fn bar(a: Column, b: Column) -> Even2 {
    let pairs = a.into_iter().zip(UPPER[0](b));
    pairs.fold(Even2::from(0.0), |sum, (x, y)| sum + x.reverse() * y)
}

// ANCHOR: compare
fn dictionary(psi: Spacetime) -> [(&'static str, bool); 4] {
    let g0 = Spacetime::basis(0);
    let c = column(psi);
    let vectors = (0..4).all(|k| {
        let image = Spacetime::basis(k) * psi * g0;
        close(vector(k as usize, c), column(image))
    });
    let imaginary = close(c.map(|z| z * I), column(psi * phase_plane()));
    let currents = (0..4).all(|k| {
        let component = flow(psi)[Blade::vector(k)];
        bar(c, UPPER[k as usize](c)).is_close(&component.into())
    });
    let density = (psi * psi.reverse()).scalar();
    let density = bar(c, c).is_close(&density.into());
    [
        ("matrix of γ_k times column    γ_k ψ γ0", vectors),
        ("i times column                ψ γ2 γ1", imaginary),
        ("four numbers ψ̄ γ^k ψ          flow ψ γ0 ψ̃", currents),
        ("the number ψ̄ ψ                number in ψ ψ̃", density),
    ]
}
// ANCHOR_END: compare

/// An even element with eight random numbers.
fn state(random: &mut Random) -> Spacetime {
    let even = blades::<Sta>().into_iter().filter(|b| b.grade() % 2 == 0);
    even.map(|blade| (blade, random.between(-1.0, 1.0)))
        .collect()
}

fn main() {
    let mut random = Random::new(1928);
    let mut counts = [("", 0); 4];
    for _ in 0..1000 {
        for (count, (name, holds)) in
            counts.iter_mut().zip(dictionary(state(&mut random)))
        {
            *count = (name, count.1 + u32::from(holds));
        }
    }
    println!("of 1000   columns                       even elements");
    for (name, count) in counts {
        println!("{count:7}   {name}");
    }
}
