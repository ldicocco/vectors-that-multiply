//! Multivectors as lists of terms (Volume 4, Chapter 1).
//!
//! The dense [`Multivector`] stores every coefficient and needs numbers that can be
//! copied. This one stores only the terms that are there, and accepts coefficients of
//! any size: polynomials in Chapter 3, exact sums of floats in Chapter 5.

use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Add, Mul, Neg};

use crate::algebra::{Algebra, blade_name};
use crate::blade::Blade;
use crate::display::write_terms;
use crate::multivector::Multivector;
use crate::scalar::Scalar;
use crate::table::blade_product;

// ANCHOR: coefficient
/// What the coefficients of a sparse multivector must be able to do.
///
/// Unlike [`Scalar`], it does not ask for `Copy`.
pub trait Coefficient:
    Clone + Add<Output = Self> + Mul<Output = Self> + Neg<Output = Self>
{
    /// Is this zero, so that the term can be left out?
    fn is_zero(&self) -> bool;
}

impl<T: Scalar> Coefficient for T {
    fn is_zero(&self) -> bool {
        *self == T::ZERO
    }
}
// ANCHOR_END: coefficient

// ANCHOR: sparse
/// An element of the algebra `A`, stored as its nonzero terms.
#[derive(Clone, Debug, PartialEq)]
pub struct Sparse<A, T = f64> {
    terms: BTreeMap<Blade, T>,
    algebra: PhantomData<A>,
}

/// Adds up terms; several terms with the same blade are summed.
impl<A: Algebra, T: Coefficient> FromIterator<(Blade, T)> for Sparse<A, T> {
    fn from_iter<I: IntoIterator<Item = (Blade, T)>>(list: I) -> Self {
        let mut terms = BTreeMap::new();
        for (blade, x) in list {
            let sum = match terms.remove(&blade) {
                Some(before) => before + x,
                None => x,
            };
            if !sum.is_zero() {
                terms.insert(blade, sum);
            }
        }
        Self {
            terms,
            algebra: PhantomData,
        }
    }
}

impl<A: Algebra, T: Coefficient> Sparse<A, T> {
    /// The terms, ordered by the bit patterns of their blades.
    pub fn terms(&self) -> impl Iterator<Item = (Blade, &T)> {
        self.terms.iter().map(|(&blade, x)| (blade, x))
    }

    /// The coefficient of a blade, or `None` if there is no such term.
    pub fn get(&self, blade: Blade) -> Option<&T> {
        self.terms.get(&blade)
    }

    /// Multiplies term by term and keeps the products that `keep` accepts, as in
    /// [`Multivector`].
    fn product(&self, rhs: &Self, keep: impl Fn(u32, u32, u32) -> bool) -> Self {
        let pairs = self
            .terms()
            .flat_map(|a| rhs.terms().map(move |b| (a, b)))
            .filter_map(|((a, x), (b, y))| {
                let (sign, blade) = blade_product::<A>(a, b);
                let kept = keep(a.grade(), b.grade(), blade.grade());
                let product = || x.clone() * y.clone();
                match sign {
                    1 if kept => Some((blade, product())),
                    -1 if kept => Some((blade, -product())),
                    _ => None,
                }
            });
        pairs.collect()
    }

    /// The outer product.
    pub fn wedge(&self, rhs: &Self) -> Self {
        self.product(rhs, |r, s, k| k == r + s)
    }

    /// Every product written backward.
    pub fn reverse(&self) -> Self {
        let sign = |blade: Blade, x: T| if blade.reverse_sign() == 1 { x } else { -x };
        self.terms()
            .map(|(blade, x)| (blade, sign(blade, x.clone())))
            .collect()
    }
}

/// The geometric product.
impl<A: Algebra, T: Coefficient> Mul for &Sparse<A, T> {
    type Output = Sparse<A, T>;

    fn mul(self, rhs: Self) -> Sparse<A, T> {
        self.product(rhs, |_, _, _| true)
    }
}
// ANCHOR_END: sparse

impl<A: Algebra, T: Scalar> From<Multivector<A, T>> for Sparse<A, T> {
    fn from(dense: Multivector<A, T>) -> Self {
        dense.terms().collect()
    }
}

impl<A: Algebra, T: Scalar> From<Sparse<A, T>> for Multivector<A, T> {
    fn from(sparse: Sparse<A, T>) -> Self {
        sparse.terms().map(|(blade, &x)| (blade, x)).collect()
    }
}

impl<A: Algebra, T: Coefficient + fmt::Display> fmt::Display for Sparse<A, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut terms: Vec<_> = self.terms().collect();
        terms.sort_by_key(|(blade, _)| blade.grade());
        write_terms(f, terms.into_iter().map(|(b, x)| (x, blade_name::<A>(b))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::{Cga3, G3, Pga3, blades};
    use crate::random::Random;

    fn check<A: Algebra>(random: &mut Random) {
        for _ in 0..50 {
            let mut element = || -> Multivector<A, i64> {
                blades::<A>()
                    .into_iter()
                    .map(|b| (b, random.digit() * (random.digit() % 2)))
                    .collect()
            };
            let (a, b) = (element(), element());
            let (s, t) = (Sparse::from(a), Sparse::from(b));
            assert_eq!(Multivector::from(&s * &t), a * b);
            assert_eq!(Multivector::from(s.wedge(&t)), a.wedge(b));
            assert_eq!(Multivector::from(s.reverse()), a.reverse());
        }
    }

    #[test]
    fn sparse_and_dense_products_agree() {
        let mut random = Random::new(41);
        check::<G3>(&mut random);
        check::<Pga3>(&mut random);
        check::<Cga3>(&mut random);
    }

    #[test]
    fn zeros_are_not_stored() {
        let e1 = Blade::vector(0);
        let sum: Sparse<G3> = [(e1, 2.0), (e1, -2.0)].into_iter().collect();
        assert_eq!(sum.terms().count(), 0);
        assert_eq!(sum.to_string(), "0");
        let one: Sparse<G3> = [(Blade::SCALAR, 1.0), (e1, -2.0)].into_iter().collect();
        assert_eq!(one.to_string(), "1 - 2 e1");
        assert_eq!(one.get(e1), Some(&-2.0));
    }
}
