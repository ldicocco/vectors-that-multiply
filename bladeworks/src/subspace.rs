//! Blades as subspaces: duality, meet and join, projection (Volume 1, Chapter 14).

use crate::algebra::{Algebra, Cga3, G2, G3, Sta, blade_product};
use crate::blade::Blade;
use crate::multivector::Multivector;
use crate::scalar::{Real, Scalar};

// ANCHOR: nondegenerate
/// An algebra in which no basis vector squares to 0.
///
/// Only there does the unit volume have an inverse, and only there is a [dual] the
/// subspace of everything perpendicular.
///
/// [dual]: Multivector::dual
pub trait Nondegenerate: Algebra {}

impl Nondegenerate for G2 {}
impl Nondegenerate for G3 {}
impl Nondegenerate for Sta {}
impl Nondegenerate for Cga3 {}
// ANCHOR_END: nondegenerate

/// The blade that contains every basis vector.
pub(crate) fn volume_blade<A: Algebra>() -> Blade {
    Blade::from_bits((1 << A::BASIS.len()) - 1)
}

// ANCHOR: dual
impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// The product `I` of all basis vectors.
    pub fn unit_volume() -> Self {
        Self::term(volume_blade::<A>(), T::ONE)
    }
}

impl<A: Nondegenerate, T: Scalar> Multivector<A, T> {
    /// The dual `A I⁻¹`: for a blade, everything perpendicular to it.
    pub fn dual(self) -> Self {
        let volume = Self::unit_volume();
        // I² is 1 or -1, so I⁻¹ = I² I.
        self * volume * (volume * volume).scalar()
    }

    /// The multivector whose dual this is: `A I`.
    pub fn undual(self) -> Self {
        self * Self::unit_volume()
    }
}
// ANCHOR_END: dual

// ANCHOR: complement
impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// The missing factors: `a ∧ a.complement()` is `I` for every basis blade `a`.
    ///
    /// Unlike the dual, it asks for no squares and exists in every algebra.
    pub fn complement(self) -> Self {
        self.exchange(|blade, missing| blade.order_sign(missing))
    }

    /// The multivector whose complement this is.
    pub fn uncomplement(self) -> Self {
        self.exchange(|missing, blade| blade.order_sign(missing))
    }

    /// Replaces every blade by the blade of the missing factors, with a sign.
    fn exchange(self, sign: impl Fn(Blade, Blade) -> i8) -> Self {
        self.terms()
            .map(|(blade, x)| {
                let other = volume_blade::<A>().symmetric_difference(blade);
                (other, if sign(blade, other) == 1 { x } else { -x })
            })
            .collect()
    }

    /// The product `A ∨ B`: the outer product of the complements, translated back.
    ///
    /// For two subspaces that together span the whole space, this is their
    /// intersection. If they do not, it is zero.
    pub fn vee(self, rhs: Self) -> Self {
        self.complement().wedge(rhs.complement()).uncomplement()
    }
}
// ANCHOR_END: complement

// ANCHOR: inverse
impl<A: Algebra, T: Real> Multivector<A, T> {
    /// The inverse `M̃ / (M M̃)` of a blade or of a product of vectors.
    ///
    /// `None` if `M M̃` is zero, or if it is not a number up to rounding errors.
    pub fn inverse(self) -> Option<Self> {
        let product = self * self.reverse();
        let number = product.scalar();
        let rest = product - Self::from(number);
        // How large the rounding errors of a sum of squares can be.
        let errors = |m: Self| {
            m.terms().fold(T::ZERO, |sum, (_, x)| sum + x * x) * T::from(1e-12)
        };
        let limit = errors(self);
        let is_number = rest.terms().all(|(_, x)| -limit <= x && x <= limit);
        // Blades whose square is zero have no part in the number.
        let counts = |&(b, _): &(Blade, T)| blade_product::<A>(b, b).0 != 0;
        let tiny = errors(self.terms().filter(counts).collect());
        let is_large = number > tiny || number < -tiny;
        (is_number && is_large).then(|| self.reverse() * (T::ONE / number))
    }

    /// The part inside a blade `B`, its projection: `(A ⌋ B) ⌋ B⁻¹`.
    pub fn along(self, blade: Self) -> Option<Self> {
        Some(self.contract(blade).contract(blade.inverse()?))
    }

    /// The rest, `A - A.along(B)`. For a vector, the part perpendicular to `B`.
    pub fn across(self, blade: Self) -> Option<Self> {
        Some(self - self.along(blade)?)
    }
}
// ANCHOR_END: inverse

// ANCHOR: factors
/// Methods that measure sizes. They expect an algebra with positive squares.
impl<A: Algebra> Multivector<A> {
    /// The size `√⟨M M̃⟩`: a length, an area, a volume.
    pub fn norm(self) -> f64 {
        self.norm_squared().abs().sqrt()
    }

    /// The same blade with size 1, or `None` if the size is zero.
    pub fn normalized(self) -> Option<Self> {
        let norm = self.norm();
        (norm > 0.0).then(|| self * (1.0 / norm))
    }

    /// Perpendicular vectors with this blade as their product.
    ///
    /// `None` for zero and for numbers, which have no factors.
    pub fn factors(self) -> Option<Vec<Self>> {
        // The basis blade that the subspace resembles most.
        let (nearest, _) = self
            .terms()
            .max_by(|(_, x), (_, y)| x.abs().total_cmp(&y.abs()))?;
        let mut rest = self;
        let mut factors = Vec::new();
        for index in nearest.factors().skip(1) {
            // The shadow of a basis vector lies in the blade: take it out.
            let shadow = Self::basis(index).along(rest)?;
            rest = shadow.inverse()?.contract(rest);
            factors.push(shadow);
        }
        factors.push(rest);
        (nearest.grade() > 0).then_some(factors)
    }
}
// ANCHOR_END: factors

// ANCHOR: join
impl<A: Algebra> Multivector<A> {
    /// The smallest subspace that contains both blades, as a blade of size 1.
    ///
    /// `None` if a blade is zero, or if `rhs` is a number, which has no directions. A
    /// direction counts as new if it leaves the other subspace at an angle whose
    /// sine is larger than `tolerance`.
    pub fn join(self, rhs: Self, tolerance: f64) -> Option<Self> {
        let directions = rhs.factors()?;
        directions
            .into_iter()
            .try_fold(self.normalized()?, |joined, direction| {
                let new = direction.normalized()?.across(joined)?;
                if new.norm() > tolerance {
                    joined.wedge(new).normalized()
                } else {
                    Some(joined)
                }
            })
    }

    /// The subspace that both blades share, also when they do not span the space.
    ///
    /// A number means that they share nothing but the origin.
    pub fn meet(self, rhs: Self, tolerance: f64) -> Option<Self> {
        // The formula for the whole space, with the join in the role of `I`.
        let whole = self.join(rhs, tolerance)?;
        Some(rhs.contract(whole.inverse()?).contract(self))
    }
}
// ANCHOR_END: join

// ANCHOR: reciprocal
/// The reciprocal frame: vectors `bᵢ` in the same subspace with `bᵢ · aⱼ = 1` for
/// `i = j` and 0 otherwise.
///
/// `None` if the given vectors are linearly dependent.
pub fn reciprocal_frame<A: Algebra, T: Real, const N: usize>(
    vectors: [Multivector<A, T>; N],
) -> Option<[Multivector<A, T>; N]> {
    let one = Multivector::from(T::ONE);
    let volume = vectors.into_iter().fold(one, Multivector::wedge);
    let inverse = volume.inverse()?;
    Some(std::array::from_fn(|i| {
        // The outer product of all the others, with `aᵢ` moved to the front.
        let (before, after) = (&vectors[..i], &vectors[i + 1..]);
        let others = before.iter().chain(after).copied();
        let sign = if i % 2 == 0 { one } else { -one };
        others.fold(sign, Multivector::wedge).contract(inverse)
    }))
}
// ANCHOR_END: reciprocal

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra;
    use crate::algebra::{Pga2, Pga3, blades};
    use crate::assert_close;
    use crate::random::Random;

    algebra! {
        /// Five perpendicular directions: enough room for subspaces to miss each other.
        E5: [e1 = 1, e2 = 1, e3 = 1, e4 = 1, e5 = 1]
    }

    fn digits<A: Algebra>(random: &mut Random) -> Multivector<A, i64> {
        let blades = blades::<A>().into_iter();
        blades.map(|blade| (blade, random.digit())).collect()
    }

    fn vector<A: Algebra>(random: &mut Random) -> Multivector<A> {
        (0..)
            .take(A::BASIS.len())
            .map(|i| (Blade::vector(i), random.between(-1.0, 1.0)))
            .collect()
    }

    // ANCHOR: dual_laws
    fn check_duals<A: Nondegenerate>() {
        let mut random = Random::new(31);
        for _ in 0..20 {
            let [a, b] = std::array::from_fn(|_| digits::<A>(&mut random));
            assert_eq!(a.dual().undual(), a);
            assert_eq!(a.wedge(b).dual(), a.contract(b.dual()));
            assert_eq!(a.contract(b).dual(), a.wedge(b.dual()));
            // The meet, with squares and without.
            assert_eq!(a.vee(b), b.dual().contract(a));
            assert_eq!(a.vee(b).dual(), b.dual().wedge(a.dual()));
        }
    }

    #[test]
    fn duality_exchanges_the_products() {
        check_duals::<G2>();
        check_duals::<G3>();
        check_duals::<Sta>();
        check_duals::<Cga3>();
    }
    // ANCHOR_END: dual_laws

    fn check_complements<A: Algebra>() {
        let volume = Multivector::<A, i64>::unit_volume();
        for blade in blades::<A>() {
            let blade = Multivector::<A, i64>::term(blade, 1);
            assert_eq!(blade.wedge(blade.complement()), volume);
            assert_eq!(blade.complement().uncomplement(), blade);
            // The whole space changes nothing.
            assert_eq!(volume.vee(blade), blade);
        }
        let mut random = Random::new(32);
        for _ in 0..20 {
            let [a, b, c] = std::array::from_fn(|_| digits::<A>(&mut random));
            assert_eq!(a.vee(b).vee(c), a.vee(b.vee(c)));
            // (a ∧ s) ∨ (s ∧ b) = [a ∧ s ∧ b] s for three vectors of a 3D algebra.
            if A::BASIS.len() == 3 {
                let [a, b, s] = [a, b, c].map(|m| m.grade(1));
                let volume = a.wedge(s).wedge(b)[volume_blade::<A>()];
                assert_eq!(a.wedge(s).vee(s.wedge(b)), s * volume);
            }
        }
    }

    #[test]
    fn complements_work_in_every_algebra() {
        check_complements::<G2>();
        check_complements::<G3>();
        check_complements::<Pga2>();
        check_complements::<Pga3>();
        check_complements::<Sta>();
        check_complements::<Cga3>();
    }

    #[test]
    fn duals_and_shadows_agree_with_the_hand_written_types() {
        type M = Multivector<G3>;
        let mut random = Random::new(33);
        for _ in 0..100 {
            let (v, plane) = (random.vector3(), random.vector3().plane());
            assert_close!(M::from(plane).dual(), M::from(plane.dual()));
            assert_close!(M::from(v).undual(), M::from(v.plane()));
            let (v3, b3) = (M::from(v), M::from(plane));
            assert_close!(v3.along(b3), v.along(plane).map(M::from));
            assert_close!(v3.across(b3), v.across(plane).map(M::from));
        }
    }

    #[test]
    fn a_blade_is_the_product_of_its_factors() {
        let mut random = Random::new(34);
        for count in 1..=5 {
            for _ in 0..20 {
                let one = Multivector::<E5>::from(1.0);
                let blade = (0..count).fold(one, |b, _| b.wedge(vector(&mut random)));
                let factors = blade.factors().expect("not zero");
                assert_eq!(factors.len(), count);
                assert_close!(factors.iter().fold(one, |p, &v| p * v), blade);
            }
        }
        assert_eq!(Multivector::<E5>::from(2.0).factors(), None);
        assert_eq!(Multivector::<E5>::zero().factors(), None);
    }

    #[test]
    fn join_and_meet_find_a_shared_direction() {
        let mut random = Random::new(35);
        for _ in 0..50 {
            let [a, b, c, shared] = std::array::from_fn(|_| vector::<E5>(&mut random));
            let (p, q) = (a.wedge(b).wedge(shared), shared.wedge(c));
            let join = p.join(q, 1e-6).expect("not zero");
            assert_close!(join.norm(), 1.0);
            for v in [a, b, c, shared] {
                assert_close!(v.wedge(join), Multivector::zero());
            }
            let meet = p.meet(q, 1e-6).expect("not zero");
            assert_eq!(meet.grade(1), meet);
            assert_close!(meet.wedge(shared), Multivector::zero());
            assert!(meet.norm() > 1e-6);
        }
    }

    #[test]
    fn a_reciprocal_frame_reads_off_components() {
        let mut random = Random::new(36);
        for _ in 0..50 {
            let frame: [_; 3] = std::array::from_fn(|_| vector::<E5>(&mut random));
            let reciprocal = reciprocal_frame(frame).expect("independent");
            let x = frame[0] * 2.0 - frame[1] + frame[2] * 0.5;
            let components = reciprocal.map(|r| r.scalar_product(x));
            for (found, expected) in components.into_iter().zip([2.0, -1.0, 0.5]) {
                assert_close!(found, expected);
            }
        }
        let [a, b] = std::array::from_fn(|_| vector::<E5>(&mut random));
        assert!(reciprocal_frame([a, b, a + b]).is_none());
    }

    #[test]
    fn inverses_exist_far_away_from_the_origin() {
        // The coefficients with `e0` are large, but they do not count for the size.
        let far = Multivector::<Pga3>::basis(1) + Multivector::basis(0) * 1e8;
        let inverse = far.inverse().expect("a plane");
        assert_close!((far * inverse).scalar(), 1.0);
        assert!(Multivector::<Pga3>::basis(0).inverse().is_none());
    }
}
