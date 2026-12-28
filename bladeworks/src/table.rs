//! The signs of all products, computed by the compiler (Volume 1, Chapter 22).

use std::marker::PhantomData;

use crate::algebra::{self, Algebra};
use crate::blade::Blade;

// ANCHOR: table
/// The number of blades for which there is room: algebras with up to five basis
/// vectors.
const SIZE: usize = 32;

/// A place for a constant that depends on the algebra `A`. It has no values.
struct Table<A>(PhantomData<A>);

impl<A: Algebra> Table<A> {
    /// The sign of `a b` in row `a` and column `b`: 1, -1 or 0.
    const SIGNS: [[i8; SIZE]; SIZE] = {
        let mut signs = [[0; SIZE]; SIZE];
        let count = if A::BASIS.len() > 5 {
            0
        } else {
            1 << A::BASIS.len()
        };
        let mut a = 0;
        while a < count {
            let mut b = 0;
            while b < count {
                signs[a as usize][b as usize] =
                    sign::<A>(Blade::from_bits(a), Blade::from_bits(b));
                b += 1;
            }
            a += 1;
        }
        signs
    };
}

/// The sign of a product, in the part of Rust that the compiler can run.
const fn sign<A: Algebra>(a: Blade, b: Blade) -> i8 {
    let mut sign = a.order_sign(b);
    let common = a.common(b).bits();
    let mut index = 0;
    while index < A::BASIS.len() {
        if common & (1 << index) != 0 {
            sign *= A::BASIS[index].1;
        }
        index += 1;
    }
    sign
}
// ANCHOR_END: table

// ANCHOR: product
/// The product of two basis blades, like [`algebra::blade_product`], but looked up.
#[inline]
pub fn blade_product<A: Algebra>(a: Blade, b: Blade) -> (i8, Blade) {
    if A::BASIS.len() > 5 {
        return algebra::blade_product::<A>(a, b);
    }
    let sign = Table::<A>::SIGNS[a.index()][b.index()];
    (sign, a.symmetric_difference(b))
}
// ANCHOR_END: product

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra;
    use crate::algebra::{Cga3, G2, G3, Pga2, Pga3, Sta, blades};

    algebra! {
        /// Too large for the table.
        G6: [e1 = 1, e2 = -1, e3 = 1, e4 = 0, e5 = 1, e6 = -1]
    }

    // ANCHOR: agreement
    fn check_table<A: Algebra>() {
        for a in blades::<A>() {
            for b in blades::<A>() {
                assert_eq!(blade_product::<A>(a, b), algebra::blade_product::<A>(a, b));
            }
        }
    }

    #[test]
    fn the_table_agrees_with_counting() {
        check_table::<G2>();
        check_table::<G3>();
        check_table::<Pga2>();
        check_table::<Pga3>();
        check_table::<Sta>();
        check_table::<Cga3>();
        check_table::<G6>();
    }
    // ANCHOR_END: agreement
}
