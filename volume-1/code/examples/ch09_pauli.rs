// harness: run
//! The Pauli matrices multiply exactly as the basis vectors of space do.
//!
//! Run with: `cargo run --example ch09_pauli`

use bladeworks::Multivector;
use bladeworks::algebra::{G3, blades};
use bladeworks::random::Random;

// ANCHOR: matrix
/// A whole complex number, `re + im i`.
type Complex = (i64, i64);

/// A 2×2 matrix of whole complex numbers, by rows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Matrix([[Complex; 2]; 2]);

impl Matrix {
    /// The matrices of physics: `σ₁`, `σ₂` and `σ₃`.
    const PAULI: [Self; 3] = [
        Self([[(0, 0), (1, 0)], [(1, 0), (0, 0)]]),
        Self([[(0, 0), (0, -1)], [(0, 1), (0, 0)]]),
        Self([[(1, 0), (0, 0)], [(0, 0), (-1, 0)]]),
    ];
    const ONE: Self = Self([[(1, 0), (0, 0)], [(0, 0), (1, 0)]]);

    fn times(self, rhs: Self) -> Self {
        let cell = |row: usize, column: usize| {
            (0..2).fold((0, 0), |(re, im), k| {
                let ((a, b), (c, d)) = (self.0[row][k], rhs.0[k][column]);
                (re + a * c - b * d, im + a * d + b * c)
            })
        };
        Self([[cell(0, 0), cell(0, 1)], [cell(1, 0), cell(1, 1)]])
    }

    fn plus(self, rhs: Self, scale: i64) -> Self {
        let mut sum = self;
        for (row, other) in sum.0.iter_mut().zip(rhs.0) {
            for ((re, im), (c, d)) in row.iter_mut().zip(other) {
                *re += scale * c;
                *im += scale * d;
            }
        }
        sum
    }
}
// ANCHOR_END: matrix

// ANCHOR: translate
/// The matrix of a multivector: replace `e1`, `e2`, `e3` by `σ₁`, `σ₂`, `σ₃`.
fn matrix(m: Multivector<G3, i64>) -> Matrix {
    let zero = Matrix([[(0, 0); 2]; 2]);
    m.terms().fold(zero, |sum, (blade, coefficient)| {
        let product = blade.factors().fold(Matrix::ONE, |product, index| {
            product.times(Matrix::PAULI[index as usize])
        });
        sum.plus(product, coefficient)
    })
}
// ANCHOR_END: translate

fn main() {
    // ANCHOR: check
    let mut random = Random::new(9);
    let mut digits = || -> Multivector<G3, i64> {
        blades::<G3>()
            .into_iter()
            .map(|b| (b, random.digit()))
            .collect()
    };
    let trials = 1000;
    let agreeing = (0..trials)
        .map(|_| (digits(), digits()))
        .filter(|&(a, b)| matrix(a * b) == matrix(a).times(matrix(b)))
        .count();
    println!("{agreeing} of {trials} products agree exactly");

    let [e1, e2, e3] = [0, 1, 2].map(Multivector::<G3, i64>::basis);
    println!("e1 e2 e3 is the matrix {:?}", matrix(e1 * e2 * e3).0);
    // ANCHOR_END: check
}
