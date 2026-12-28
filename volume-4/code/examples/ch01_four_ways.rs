// harness: run
//! One product in four representations: the same result, at different prices.
//!
//! Run with: `cargo run --example ch01_four_ways`

use bladeworks::algebra::G3;
use bladeworks::generated::compose_rotors;
use bladeworks::random::Random;
use bladeworks::sparse::Sparse;
use bladeworks::{Blade, Multivector, Scalar};
use volume_4::counting::{Counted, count};

type Dense = Multivector<G3, Counted>;

// ANCHOR: matrix
/// A complex number, `re + i im`.
#[derive(Clone, Copy)]
struct Complex<T> {
    re: T,
    im: T,
}

/// A multivector of space as a 2×2 matrix of complex numbers, as in Volume 1, Chapter
/// 9.
#[derive(Clone, Copy)]
struct Matrix<T>([[Complex<T>; 2]; 2]);

impl<T: Scalar> Matrix<T> {
    /// `e1`, `e2` and `e3` are the matrices of Pauli, and `e123` is `i`.
    fn of(m: Multivector<G3, T>) -> Self {
        let [s, x, y, xy, z, xz, yz, xyz] =
            std::array::from_fn(|bits| m[Blade::from_bits(bits as u32)]);
        Self([
            [
                Complex {
                    re: s + z,
                    im: xyz + xy,
                },
                Complex {
                    re: x - xz,
                    im: yz - y,
                },
            ],
            [
                Complex {
                    re: x + xz,
                    im: yz + y,
                },
                Complex {
                    re: s - z,
                    im: xyz - xy,
                },
            ],
        ])
    }

    fn times(self, rhs: Self) -> Self {
        let entry = |row: usize, column: usize| {
            let term = |k: usize| {
                let (a, b) = (self.0[row][k], rhs.0[k][column]);
                let re = a.re * b.re - a.im * b.im;
                let im = a.re * b.im + a.im * b.re;
                Complex { re, im }
            };
            let (p, q) = (term(0), term(1));
            Complex {
                re: p.re + q.re,
                im: p.im + q.im,
            }
        };
        Self([[entry(0, 0), entry(0, 1)], [entry(1, 0), entry(1, 1)]])
    }
}
// ANCHOR_END: matrix

/// The largest difference between the entries of two matrices.
fn difference(a: Matrix<Counted>, b: Matrix<Counted>) -> f64 {
    let entries = a.0.into_iter().flatten().zip(b.0.into_iter().flatten());
    entries
        .map(|(a, b)| (a.re.0 - b.re.0).abs().max((a.im.0 - b.im.0).abs()))
        .fold(0.0, f64::max)
}

/// An element with random coefficients for the blades of some grades.
fn element(random: &mut Random, grades: &[u32]) -> Dense {
    (0..8)
        .map(Blade::from_bits)
        .filter(|blade| grades.contains(&blade.grade()))
        .map(|blade| (blade, Counted(random.between(-1.0, 1.0))))
        .collect()
}

/// The numbers of a rotor in the order `1, e23, e31, e12`.
fn typed(m: Dense) -> [Counted; 4] {
    let [s, yz, xz, xy] = [0b000, 0b110, 0b101, 0b011].map(|b| m[Blade::from_bits(b)]);
    [s, yz, -xz, xy]
}

fn main() {
    let mut random = Random::new(1);
    println!("                 any two elements     two rotors");
    println!("                 numbers   times      numbers   times");
    let row = |name: &str, [n, m, k, l]: [u64; 4]| {
        println!("{name:16} {n:7} {m:7}      {k:7} {l:7}");
    };
    let mut worst = 0.0_f64;
    let [mut dense, mut sparse, mut matrix] = [[0; 4]; 3];
    // ANCHOR: compare
    for (place, grades) in [(0, &[0, 1, 2, 3][..]), (2, &[0, 2])] {
        let (a, b) = (element(&mut random, grades), element(&mut random, grades));
        let (product, times) = count(|| a * b);
        dense[place..place + 2].copy_from_slice(&[8, times.multiplications]);

        let (s, t) = (Sparse::from(a), Sparse::from(b));
        let (again, times) = count(|| &s * &t);
        let stored = s.terms().count() as u64;
        sparse[place..place + 2].copy_from_slice(&[stored, times.multiplications]);
        assert_eq!(Dense::from(again), product);

        let (p, q) = (Matrix::of(a), Matrix::of(b));
        let (again, times) = count(|| p.times(q));
        matrix[place..place + 2].copy_from_slice(&[8, times.multiplications]);
        worst = worst.max(difference(again, Matrix::of(product)));
    }
    // ANCHOR_END: compare
    row("dense", dense);
    row("sparse", sparse);
    row("matrix", matrix);
    let (a, b) = (element(&mut random, &[0, 2]), element(&mut random, &[0, 2]));
    let (again, times) = count(|| compose_rotors(&typed(a), &typed(b)));
    for (x, y) in again.into_iter().zip(typed(a * b)) {
        worst = worst.max((x.0 - y.0).abs());
    }
    println!(
        "typed                  –       –      {:7} {:7}",
        4, times.multiplications
    );
    println!("\nall results agree: {}", worst < 1e-15);
}
