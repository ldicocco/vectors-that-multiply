// harness: run
//! What does a product cost? Counts of multiplications, and times if you ask for them.
//!
//! Run with: `cargo run --example ch22_measure`, and for the times with
//! `cargo run --release --example ch22_measure times`

use std::fmt;
use std::hint::black_box;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use bladeworks::algebra::{self, Algebra, Cga3, G2, G3, Pga3};
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use bladeworks::{Blade, Multivector, Scalar, Versor, table};

// ANCHOR: counted
/// How many multiplications of numbers there have been so far.
static MULTIPLICATIONS: AtomicU64 = AtomicU64::new(0);

/// A number that counts how often it is multiplied.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Counted(f64);

impl Mul for Counted {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        MULTIPLICATIONS.fetch_add(1, Ordering::Relaxed);
        Self(self.0 * rhs.0)
    }
}
// ANCHOR_END: counted

impl Add for Counted {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for Counted {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl Sub for Counted {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl Neg for Counted {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl fmt::Display for Counted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Scalar for Counted {
    const ZERO: Self = Self(0.0);
    const ONE: Self = Self(1.0);
}

/// All basis blades of an algebra.
fn blades<A: Algebra>() -> impl Iterator<Item = Blade> {
    (0..1 << A::BASIS.len()).map(Blade::from_bits)
}

// ANCHOR: count
/// The multiplications in the product of two elements with all blades of these grades.
fn count<A: Algebra>(grades: &[u32]) -> u64 {
    let element: Multivector<A, Counted> = blades::<A>()
        .filter(|blade| grades.contains(&blade.grade()))
        .map(|blade| (blade, Counted(1.5)))
        .collect();
    let before = MULTIPLICATIONS.load(Ordering::Relaxed);
    black_box(element * element);
    MULTIPLICATIONS.load(Ordering::Relaxed) - before
}
// ANCHOR_END: count

// ANCHOR: timer
/// The time that `work` takes, in nanoseconds: the best of 15 runs.
fn nanoseconds<R>(work: impl Fn() -> R) -> f64 {
    const REPEATS: u32 = 100_000;
    (0..15)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..REPEATS {
                // Without this, the compiler may drop work whose result nobody reads.
                black_box(work());
            }
            start.elapsed().as_secs_f64() * 1e9 / f64::from(REPEATS)
        })
        .fold(f64::INFINITY, f64::min)
}
// ANCHOR_END: timer

// ANCHOR: signs
/// Looks at every pair of blades once, with one of the two sign functions.
fn all_signs<A: Algebra>(product: fn(Blade, Blade) -> (i8, Blade)) -> i32 {
    blades::<A>()
        .flat_map(|a| blades::<A>().map(move |b| (a, b)))
        .map(|(a, b)| i32::from(product(black_box(a), black_box(b)).0))
        .sum()
}
// ANCHOR_END: signs

/// A multivector in which no coefficient is zero.
fn full<A: Algebra>() -> Multivector<A> {
    blades::<A>()
        .zip(1..)
        .map(|(b, i)| (b, 1.0 / f64::from(i)))
        .collect()
}

fn main() {
    // ANCHOR: report
    println!("multiplications in one product");
    println!("all blades:  G2 {:4}", count::<G2>(&[0, 1, 2]));
    println!("             G3 {:4}", count::<G3>(&[0, 1, 2, 3]));
    println!("           Pga3 {:4}", count::<Pga3>(&[0, 1, 2, 3, 4]));
    println!("           Cga3 {:4}", count::<Cga3>(&[0, 1, 2, 3, 4, 5]));
    println!("rotors:      G3 {:4}", count::<G3>(&[0, 2]));
    println!("motors:    Pga3 {:4}", count::<Pga3>(&[0, 2, 4]));
    println!("           Cga3 {:4}", count::<Cga3>(&[0, 2, 4]));
    // ANCHOR_END: report

    if std::env::args().nth(1).as_deref() == Some("times") {
        times();
    }
}

fn times() {
    let swaps = nanoseconds(|| all_signs::<Pga3>(algebra::blade_product::<Pga3>));
    let looked_up = nanoseconds(|| all_signs::<Pga3>(table::blade_product::<Pga3>));
    println!("\nall 256 signs of Pga3, in ns");
    println!("counting swaps {swaps:6.0}\nfrom the table {looked_up:6.0}");

    let (a, b, c) = (full::<G3>(), full::<Pga3>(), full::<Cga3>());
    println!("\none product, in ns");
    println!(
        "all blades:   G3 {:6.1}",
        nanoseconds(|| black_box(a) * black_box(a))
    );
    println!(
        "            Pga3 {:6.1}",
        nanoseconds(|| black_box(b) * black_box(b))
    );
    println!(
        "            Cga3 {:6.1}",
        nanoseconds(|| black_box(c) * black_box(c))
    );

    // The same rotation in three forms.
    let rotor = Rotor3::exp(Bivector3::new(0.3, 0.2, 0.1));
    let versor = Versor::<G3>::from(rotor);
    let motor = Versor::<Pga3>::translation([1.0, 2.0, 3.0]) * Versor::from(rotor);
    println!(
        "rotors:   Rotor3 {:6.1}",
        nanoseconds(|| black_box(rotor) * black_box(rotor))
    );
    println!(
        "          engine {:6.1}",
        nanoseconds(|| black_box(versor) * black_box(versor))
    );
    println!(
        "motors:   engine {:6.1}",
        nanoseconds(|| black_box(motor) * black_box(motor))
    );

    let vector = Vector3::new(1.0, 2.0, 3.0);
    let point = Multivector::<Pga3>::point(vector);
    println!("\nmoving one vector or point, in ns");
    println!(
        "Rotor3           {:6.1}",
        nanoseconds(|| black_box(rotor).rotate(black_box(vector)))
    );
    println!(
        "motor, engine    {:6.1}",
        nanoseconds(|| black_box(motor).apply(black_box(point)))
    );
    let rows = motor.to_matrix();
    let by_matrix = || {
        let (rows, v) = (black_box(rows), black_box(vector));
        rows.map(|[a, b, c, d]| a * v.x + b * v.y + c * v.z + d)
    };
    println!("motor as matrix  {:6.1}", nanoseconds(by_matrix));
}
