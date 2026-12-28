//! Multivectors of any geometric algebra (Volume 1, Chapters 12 and 13).

use std::fmt;
use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Div, Index, Mul, Neg, Sub};

use crate::algebra::{Algebra, G2, G3, blade_name, blades};
use crate::approx::{Approx, largest};
use crate::blade::Blade;
use crate::display::write_terms;
use crate::plane::{Bivector2, Even2, Vector2};
use crate::scalar::Scalar;
use crate::space::{Bivector3, Even3, Odd3, Trivector3, Vector3};
use crate::table::blade_product;

// ANCHOR: multivector
/// An element of the geometric algebra `A`, with coefficients of type `T`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Multivector<A: Algebra, T: Scalar = f64> {
    /// The coefficient of every blade, indexed by the blade's bit pattern.
    coefficients: A::Coefficients<T>,
}

impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// The multivector with every coefficient zero.
    pub fn zero() -> Self {
        Self {
            coefficients: A::filled(T::ZERO),
        }
    }

    /// The multivector with a single term.
    pub fn term(blade: Blade, coefficient: T) -> Self {
        [(blade, coefficient)].into_iter().collect()
    }

    /// The `index`-th basis vector, counted from 0.
    ///
    /// # Panics
    ///
    /// Panics if the algebra has fewer basis vectors.
    pub fn basis(index: u32) -> Self {
        Self::term(Blade::vector(index), T::ONE)
    }

    /// Every blade with its coefficient.
    pub fn terms(&self) -> impl Iterator<Item = (Blade, T)> {
        (0..)
            .map(Blade::from_bits)
            .zip(self.coefficients.as_ref().iter().copied())
    }
}
// ANCHOR_END: multivector

// ANCHOR: collect
/// Adds up terms; several terms with the same blade are summed.
impl<A: Algebra, T: Scalar> FromIterator<(Blade, T)> for Multivector<A, T> {
    fn from_iter<I: IntoIterator<Item = (Blade, T)>>(terms: I) -> Self {
        let mut sum = Self::zero();
        for (blade, coefficient) in terms {
            sum.coefficients.as_mut()[blade.index()] += coefficient;
        }
        sum
    }
}

impl<A: Algebra, T: Scalar> Index<Blade> for Multivector<A, T> {
    type Output = T;

    fn index(&self, blade: Blade) -> &T {
        &self.coefficients.as_ref()[blade.index()]
    }
}

impl<A: Algebra, T: Scalar> From<T> for Multivector<A, T> {
    fn from(scalar: T) -> Self {
        Self::term(Blade::SCALAR, scalar)
    }
}
// ANCHOR_END: collect

// ANCHOR: linear
impl<A: Algebra, T: Scalar> Add for Multivector<A, T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        self.terms().chain(rhs.terms()).collect()
    }
}

impl<A: Algebra, T: Scalar> Neg for Multivector<A, T> {
    type Output = Self;

    fn neg(self) -> Self {
        self.map(|_, coefficient| -coefficient)
    }
}

impl<A: Algebra, T: Scalar> Sub for Multivector<A, T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl<A: Algebra, T: Scalar> Mul<T> for Multivector<A, T> {
    type Output = Self;

    fn mul(self, scale: T) -> Self {
        self.map(|_, coefficient| coefficient * scale)
    }
}

impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// Changes every coefficient with a function of its blade and its value.
    pub fn map(self, change: impl Fn(Blade, T) -> T) -> Self {
        self.terms()
            .map(|(blade, coefficient)| (blade, change(blade, coefficient)))
            .collect()
    }
}
// ANCHOR_END: linear

impl<A: Algebra, T: Scalar> AddAssign for Multivector<A, T> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<A: Algebra, T: Scalar> Sum for Multivector<A, T> {
    fn sum<I: Iterator<Item = Self>>(terms: I) -> Self {
        terms.fold(Self::zero(), Add::add)
    }
}

impl<A: Algebra, T: Scalar> Product for Multivector<A, T> {
    fn product<I: Iterator<Item = Self>>(factors: I) -> Self {
        factors.fold(T::ONE.into(), Mul::mul)
    }
}

impl<A: Algebra, T: Scalar + Div<Output = T>> Div<T> for Multivector<A, T> {
    type Output = Self;

    fn div(self, divisor: T) -> Self {
        self.map(|_, coefficient| coefficient / divisor)
    }
}

// ANCHOR: product
impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// Multiplies term by term and keeps the products that `keep` accepts.
    ///
    /// `keep` receives the grades of the left factor, the right factor and the result.
    fn product(self, rhs: Self, keep: impl Fn(u32, u32, u32) -> bool) -> Self {
        let mut sum = Self::zero();
        for (a, x) in self.terms().filter(|&(_, x)| x != T::ZERO) {
            for (b, y) in rhs.terms().filter(|&(_, y)| y != T::ZERO) {
                let (sign, blade) = blade_product::<A>(a, b);
                if !keep(a.grade(), b.grade(), blade.grade()) {
                    continue;
                }
                let target = &mut sum.coefficients.as_mut()[blade.index()];
                match sign {
                    1 => *target += x * y,
                    -1 => *target += -(x * y),
                    _ => {} // a basis vector with square 0
                }
            }
        }
        sum
    }
}

/// The geometric product.
impl<A: Algebra, T: Scalar> Mul for Multivector<A, T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.product(rhs, |_, _, _| true)
    }
}
// ANCHOR_END: product

// ANCHOR: family
impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// The outer product: the part of the product where the grades add up.
    pub fn wedge(self, rhs: Self) -> Self {
        self.product(rhs, |r, s, k| k == r + s)
    }

    /// The left contraction `A ⌋ B`: what is left of `B` when `A` is taken out.
    pub fn contract(self, rhs: Self) -> Self {
        self.product(rhs, |r, s, k| k + r == s)
    }

    /// The scalar product: the number in the geometric product.
    pub fn scalar_product(self, rhs: Self) -> T {
        self.product(rhs, |_, _, k| k == 0).scalar()
    }
}
// ANCHOR_END: family

impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// Twice the commutator product, `A B - B A`.
    ///
    /// The factor stays, because whole numbers have no half.
    pub fn bracket(self, rhs: Self) -> Self {
        self * rhs - rhs * self
    }

    // ANCHOR: grades
    /// The number in the multivector, its part of grade 0.
    pub fn scalar(&self) -> T {
        self[Blade::SCALAR]
    }

    /// The part of one grade: vectors for 1, areas for 2, and so on.
    pub fn grade(self, grade: u32) -> Self {
        self.terms().filter(|(b, _)| b.grade() == grade).collect()
    }

    /// The part with even grades.
    pub fn even(self) -> Self {
        self.terms().filter(|(b, _)| b.grade() % 2 == 0).collect()
    }
    // ANCHOR_END: grades

    // ANCHOR: involutions
    /// Every product written backward: `(A B)~ = B~ A~`.
    pub fn reverse(self) -> Self {
        self.map(|blade, x| if blade.reverse_sign() == 1 { x } else { -x })
    }

    /// Every vector replaced by its opposite: odd grades change sign.
    pub fn involute(self) -> Self {
        self.map(|blade, x| if blade.grade() % 2 == 0 { x } else { -x })
    }

    /// The number in `A Ã`: in a Euclidean algebra, the square of the size.
    pub fn norm_squared(self) -> T {
        self.scalar_product(self.reverse())
    }
    // ANCHOR_END: involutions
}

// ANCHOR: display
impl<A: Algebra, T: Scalar> fmt::Display for Multivector<A, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let by_grade = blades::<A>().into_iter();
        write_terms(f, by_grade.map(|b| (self[b], blade_name::<A>(b))))
    }
}
// ANCHOR_END: display

impl<A: Algebra> Approx for Multivector<A> {
    fn deviation(&self, other: &Self) -> f64 {
        let pairs = self.terms().zip(other.terms());
        largest(pairs.map(|((_, x), (_, y))| x.deviation(&y)))
    }
}

// ANCHOR: from_plane
impl From<Vector2> for Multivector<G2> {
    fn from(v: Vector2) -> Self {
        Self::basis(0) * v.x + Self::basis(1) * v.y
    }
}

impl From<Even2> for Multivector<G2> {
    fn from(z: Even2) -> Self {
        let e12 = Self::basis(0) * Self::basis(1);
        Self::from(z.scalar) + e12 * z.bivector.xy
    }
}
// ANCHOR_END: from_plane

impl From<Bivector2> for Multivector<G2> {
    fn from(area: Bivector2) -> Self {
        Even2::from(area).into()
    }
}

impl From<Vector3> for Multivector<G3> {
    fn from(v: Vector3) -> Self {
        Self::basis(0) * v.x + Self::basis(1) * v.y + Self::basis(2) * v.z
    }
}

impl From<Bivector3> for Multivector<G3> {
    fn from(area: Bivector3) -> Self {
        let [e1, e2, e3] = [0, 1, 2].map(Self::basis);
        e2 * e3 * area.yz + e3 * e1 * area.zx + e1 * e2 * area.xy
    }
}

impl From<Trivector3> for Multivector<G3> {
    fn from(volume: Trivector3) -> Self {
        Self::term(Blade::from_bits(0b111), volume.xyz)
    }
}

impl From<Even3> for Multivector<G3> {
    fn from(element: Even3) -> Self {
        Self::from(element.scalar) + element.bivector.into()
    }
}

impl From<Odd3> for Multivector<G3> {
    fn from(element: Odd3) -> Self {
        Self::from(element.vector) + element.trivector.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::{Cga3, Pga2, Pga3, Sta};
    use crate::assert_close;
    use crate::random::Random;

    /// A multivector whose coefficients are random digits.
    fn digits<A: Algebra>(random: &mut Random) -> Multivector<A, i64> {
        let blades = blades::<A>().into_iter();
        blades.map(|blade| (blade, random.digit())).collect()
    }

    // ANCHOR: exact_laws
    /// Checks laws that hold in every geometric algebra, in exact arithmetic.
    fn check_laws<A: Algebra>() {
        let mut random = Random::new(21);
        for _ in 0..20 {
            let [a, b, c] = std::array::from_fn(|_| digits::<A>(&mut random));
            assert_eq!((a * b) * c, a * (b * c));
            assert_eq!(a * (b + c), a * b + a * c);
            assert_eq!((a * b).reverse(), b.reverse() * a.reverse());
            assert_eq!((a * b).involute(), a.involute() * b.involute());
            assert_eq!(a.wedge(b).wedge(c), a.wedge(b.wedge(c)));
            assert_eq!(a.wedge(b).contract(c), a.contract(b.contract(c)));
            assert_eq!((a * b).scalar(), (b * a).scalar());

            let v = a.grade(1);
            assert_eq!(v * b, v.contract(b) + v.wedge(b));
        }
    }

    #[test]
    fn laws_hold_in_every_algebra() {
        check_laws::<G2>();
        check_laws::<G3>();
        check_laws::<Pga2>();
        check_laws::<Pga3>();
        check_laws::<Sta>();
        check_laws::<Cga3>();
    }
    // ANCHOR_END: exact_laws

    // ANCHOR: identities
    /// Checks the identities of Chapter 13; both sides are doubled to avoid halves.
    fn check_identities<A: Algebra>() {
        let mut random = Random::new(23);
        for _ in 0..20 {
            let [m, n, p] = std::array::from_fn(|_| digits::<A>(&mut random));
            let [a, b, c] = [m, n, p].map(|x| x.grade(1));
            assert_eq!(a.contract(m) * 2, a * m - m.involute() * a);
            assert_eq!(a.wedge(m) * 2, a * m + m.involute() * a);
            assert_eq!(a.contract(b.wedge(c)), {
                c * a.scalar_product(b) - b * a.scalar_product(c)
            });
            assert_eq!((m * n * p).scalar(), (p * m * n).scalar());

            let (r, s) = (m.grade(2), n.grade(2));
            assert_eq!(r.bracket(s), r.bracket(s).grade(2));
        }
    }

    #[test]
    fn identities_hold_in_every_algebra() {
        check_identities::<G2>();
        check_identities::<G3>();
        check_identities::<Pga2>();
        check_identities::<Pga3>();
        check_identities::<Sta>();
        check_identities::<Cga3>();
    }
    // ANCHOR_END: identities

    // ANCHOR: agreement
    #[test]
    fn the_engine_agrees_with_the_hand_written_types() {
        type M2 = Multivector<G2>;
        type M3 = Multivector<G3>;
        let mut random = Random::new(22);
        for _ in 0..100 {
            let (a, b, c) = (random.vector2(), random.vector2(), random.vector2());
            assert_close!(M2::from(a) * M2::from(b), M2::from(a * b));
            assert_close!(M2::from(a * b) * M2::from(c), M2::from(a * b * c));
            assert_close!(M2::from(a * b) * M2::from(b * c), {
                M2::from(a * b * (b * c))
            });

            let (a, b, c) = (random.vector3(), random.vector3(), random.vector3());
            assert_close!(M3::from(a) * M3::from(b), M3::from(a * b));
            assert_close!(M3::from(a * b) * M3::from(c), M3::from(a * b * c));
            assert_close!(M3::from(a.wedge(b)), M3::from(a).wedge(b.into()));
            assert_close!(M3::from(a.contract(b.wedge(c))), {
                M3::from(a).contract(M3::from(b).wedge(c.into()))
            });

            // Even and odd elements with all their parts.
            let (even, odd) = (a * b, a * b * c);
            let (even2, odd2) = (b * c, c * a * b);
            assert_close!(M3::from(even) * M3::from(even2), M3::from(even * even2));
            assert_close!(M3::from(even) * M3::from(odd2), M3::from(even * odd2));
            assert_close!(M3::from(odd) * M3::from(even2), M3::from(odd * even2));
            assert_close!(M3::from(odd) * M3::from(odd2), M3::from(odd * odd2));
        }
    }
    // ANCHOR_END: agreement

    #[test]
    fn text_is_sorted_by_grade() {
        type M = Multivector<G3, i64>;
        let [e1, e2, e3] = [0, 1, 2].map(M::basis);
        assert_eq!(
            (e1 * e2 * e3 * 2 + e3 - e1 * e2 + M::from(4)).to_string(),
            "4 + e3 - e12 + 2 e123"
        );
        assert_eq!(M::zero().to_string(), "0");
    }
}
