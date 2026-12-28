// harness: run
//! Even and odd elements as types: what the compiler can work out on stable Rust.
//!
//! Run with: `cargo run --example ch02_parity`

use std::marker::PhantomData;
use std::ops::{Add, Mul};

use bladeworks::Multivector;
use bladeworks::algebra::{Algebra, G3};

// ANCHOR: parity
/// Products of an even number of vectors.
struct Even;
/// Products of an odd number of vectors.
struct Odd;

/// The parity of a product: a multiplication table that the compiler reads.
trait Times<Rhs> {
    type Product;
}

impl Times<Even> for Even {
    type Product = Even;
}
impl Times<Odd> for Even {
    type Product = Odd;
}
impl Times<Even> for Odd {
    type Product = Odd;
}
impl Times<Odd> for Odd {
    type Product = Even;
}

/// A multivector whose parity is part of its type.
struct Graded<P, A: Algebra>(Multivector<A>, PhantomData<P>);

impl<P: Times<Q>, Q, A: Algebra> Mul<Graded<Q, A>> for Graded<P, A> {
    type Output = Graded<P::Product, A>;

    fn mul(self, rhs: Graded<Q, A>) -> Self::Output {
        Graded(self.0 * rhs.0, PhantomData)
    }
}

/// Only elements of the same parity can be added.
impl<P, A: Algebra> Add for Graded<P, A> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Graded(self.0 + rhs.0, PhantomData)
    }
}
// ANCHOR_END: parity

fn vector(x: f64, y: f64, z: f64) -> Graded<Odd, G3> {
    let [e1, e2, e3] = [0, 1, 2].map(Multivector::basis);
    Graded(e1 * x + e2 * y + e3 * z, PhantomData)
}

fn main() {
    // ANCHOR: use
    // The compiler knows that this is a rotor, up to its size.
    let turn: Graded<Even, G3> = vector(0.0, 1.0, 1.0) * vector(0.0, 1.0, 0.0);
    // And that this is a vector or a volume, or both.
    let mixed: Graded<Odd, G3> = turn * vector(1.0, 0.0, 0.0);
    let sum = mixed + vector(0.0, 0.0, 2.0);
    // ANCHOR_END: use
    println!("{}", sum.0);
    println!("{} bytes", size_of::<Graded<Odd, G3>>());
}
