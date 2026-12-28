// harness: compile-fail E0308
use std::marker::PhantomData;
use std::ops::{Add, Mul};

use bladeworks::Multivector;
use bladeworks::algebra::{Algebra, G3};

pub struct Even;
pub struct Odd;

pub trait Times<Rhs> {
    type Product;
}

impl Times<Odd> for Odd {
    type Product = Even;
}

pub struct Graded<P, A: Algebra>(Multivector<A>, PhantomData<P>);

impl<P: Times<Q>, Q, A: Algebra> Mul<Graded<Q, A>> for Graded<P, A> {
    type Output = Graded<P::Product, A>;

    fn mul(self, rhs: Graded<Q, A>) -> Self::Output {
        Graded(self.0 * rhs.0, PhantomData)
    }
}

impl<P, A: Algebra> Add for Graded<P, A> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Graded(self.0 + rhs.0, PhantomData)
    }
}

// ANCHOR: sum
pub fn confused(a: Graded<Odd, G3>, b: Graded<Odd, G3>, c: Graded<Odd, G3>) {
    // A rotor plus a vector.
    let sum = a * b + c;
}
// ANCHOR_END: sum
