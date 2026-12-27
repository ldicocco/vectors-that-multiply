//! Linear maps, extended from vectors to all blades (Volume 1, Chapter 15).

use std::ops::Mul;

use crate::algebra::Algebra;
use crate::approx::Approx;
use crate::multivector::Multivector;
use crate::scalar::{Real, Scalar};
use crate::subspace::{Nondegenerate, volume_blade};

/// All basis vectors of an algebra.
fn basis<A: Algebra, T: Scalar>() -> impl Iterator<Item = Multivector<A, T>> {
    (0..).take(A::BASIS.len()).map(Multivector::basis)
}

/// Adds up multivectors.
fn sum<A: Algebra, T: Scalar>(
    terms: impl Iterator<Item = Multivector<A, T>>,
) -> Multivector<A, T> {
    terms.fold(Multivector::zero(), |sum, term| sum + term)
}

// ANCHOR: map
/// A linear map of vectors, together with its effect on areas and volumes.
#[derive(Clone, Debug, PartialEq)]
pub struct LinearMap<A: Algebra, T: Scalar = f64> {
    /// The images of the basis vectors.
    images: Vec<Multivector<A, T>>,
}

impl<A: Algebra, T: Scalar> LinearMap<A, T> {
    /// The linear map that agrees with `map` on the basis vectors.
    pub fn from_fn(map: impl Fn(Multivector<A, T>) -> Multivector<A, T>) -> Self {
        Self {
            images: basis().map(|e| map(e).grade(1)).collect(),
        }
    }

    /// The image of a vector, an area, or any sum of blades.
    pub fn apply(&self, element: Multivector<A, T>) -> Multivector<A, T> {
        sum(element
            .terms()
            .filter(|&(_, x)| x != T::ZERO)
            .map(|(blade, x)| {
                // F(a ∧ b) = F(a) ∧ F(b), for as many factors as there are.
                let images = blade.factors().map(|i| self.images[i as usize]);
                images.fold(Multivector::from(x), Multivector::wedge)
            }))
    }

    /// The factor by which volumes grow: `F(I) = det(F) I`.
    pub fn determinant(&self) -> T {
        self.apply(Multivector::unit_volume())[volume_blade::<A>()]
    }
}

/// Composition: `&second * &first` applies `first`, then `second`.
impl<A: Algebra, T: Scalar> Mul for &LinearMap<A, T> {
    type Output = LinearMap<A, T>;

    fn mul(self, first: Self) -> LinearMap<A, T> {
        LinearMap::from_fn(|v| self.apply(first.apply(v)))
    }
}
// ANCHOR_END: map

// ANCHOR: inverse
impl<A: Nondegenerate, T: Scalar> LinearMap<A, T> {
    /// The adjoint, defined by `a · F(b) = F̄(a) · b` for all vectors.
    pub fn adjoint(&self) -> Self {
        Self::from_fn(|a| {
            // The component of the result along `e` is a · F(e), divided by e².
            sum(basis::<A, T>()
                .zip(&self.images)
                .map(|(e, &image)| e * (e * e).scalar() * a.scalar_product(image)))
        })
    }
}

impl<A: Nondegenerate, T: Real> LinearMap<A, T> {
    /// The inverse, or `None` if the determinant is zero.
    pub fn inverse(&self) -> Option<Self> {
        let determinant = self.determinant();
        let adjoint = self.adjoint();
        (determinant != T::ZERO).then(|| {
            Self::from_fn(|v| adjoint.apply(v.dual()).undual() * (T::ONE / determinant))
        })
    }
}
// ANCHOR_END: inverse

// ANCHOR: axes
/// A symmetric map, described as stretches along the axes of a turned frame.
#[derive(Clone, Debug, PartialEq)]
pub struct PrincipalAxes<A: Algebra> {
    /// The rotor that turns the basis vectors into the axes.
    pub rotor: Multivector<A>,
    /// The perpendicular axes, and the factor by which each is stretched.
    pub axes: Vec<(Multivector<A>, f64)>,
}

impl<A: Algebra> LinearMap<A> {
    /// The principal axes of a symmetric map, by Jacobi's method.
    ///
    /// Expects an algebra in which all squares are 1. `None` if the map is not
    /// symmetric: then there are no such axes.
    pub fn principal_axes(&self) -> Option<PrincipalAxes<A>> {
        let turned = |rotor: Multivector<A>| {
            basis().map(move |e: Multivector<A>| rotor * e * rotor.reverse())
        };
        let mut rotor = Multivector::from(1.0);
        // Every sweep roughly squares the error, so ten are plenty.
        for (i, j) in (0..10).flat_map(|_| pairs(A::BASIS.len())) {
            let axes: Vec<_> = turned(rotor).collect();
            let (a, b) = (axes[i], axes[j]);
            let (fa, fb) = (self.apply(a), self.apply(b));
            // The angle at which the map no longer mixes the two axes.
            let mixing = 2.0 * a.scalar_product(fb);
            let difference = a.scalar_product(fa) - b.scalar_product(fb);
            let angle = (mixing * difference.signum()).atan2(difference.abs()) / 2.0;
            let (sin, cos) = (angle / 2.0).sin_cos();
            rotor = (Multivector::from(cos) - a * b * sin) * rotor;
        }
        let axes: Vec<_> = turned(rotor)
            .map(|axis| (axis, axis.scalar_product(self.apply(axis))))
            .collect();
        // Check the answer instead of the question.
        let size = self.images.iter().fold(0.0, |max, v| v.norm().max(max));
        axes.iter()
            .all(|&(axis, factor)| {
                (self.apply(axis) - axis * factor).norm() <= 1e-9 * size
            })
            .then_some(PrincipalAxes { rotor, axes })
    }
}

/// All pairs `(i, j)` with `i < j < count`.
fn pairs(count: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..count).flat_map(move |j| (0..j).map(move |i| (i, j)))
}
// ANCHOR_END: axes

impl<A: Algebra> Approx for LinearMap<A> {
    fn deviation(&self, other: &Self) -> f64 {
        self.images
            .iter()
            .zip(&other.images)
            .map(|(a, b)| a.deviation(b))
            .fold(0.0, f64::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::{Cga3, G2, G3, Pga2, Pga3, Sta, blades};
    use crate::assert_close;
    use crate::random::Random;

    fn digits<A: Algebra>(random: &mut Random) -> Multivector<A, i64> {
        let blades = blades::<A>().into_iter();
        blades.map(|blade| (blade, random.digit())).collect()
    }

    /// A map whose matrix consists of random digits.
    fn random_map<A: Algebra>(random: &mut Random) -> LinearMap<A, i64> {
        LinearMap {
            images: basis::<A, i64>()
                .map(|_| digits::<A>(random).grade(1))
                .collect(),
        }
    }

    // ANCHOR: laws
    fn check_maps<A: Algebra>() {
        let mut random = Random::new(41);
        for _ in 0..10 {
            let [f, g] = std::array::from_fn(|_| random_map::<A>(&mut random));
            let [a, b] = std::array::from_fn(|_| digits::<A>(&mut random));
            assert_eq!(f.apply(a + b), f.apply(a) + f.apply(b));
            assert_eq!(f.apply(a.wedge(b)), f.apply(a).wedge(f.apply(b)));
            assert_eq!((&f * &g).apply(a), f.apply(g.apply(a)));
            assert_eq!((&f * &g).determinant(), f.determinant() * g.determinant());
        }
    }
    // ANCHOR_END: laws

    #[test]
    fn maps_respect_outer_products_in_every_algebra() {
        check_maps::<G2>();
        check_maps::<G3>();
        check_maps::<Pga2>();
        check_maps::<Pga3>();
        check_maps::<Sta>();
    }

    fn check_adjoints<A: Nondegenerate>() {
        let mut random = Random::new(42);
        for _ in 0..10 {
            let f = random_map::<A>(&mut random);
            let [a, b] = std::array::from_fn(|_| digits::<A>(&mut random));
            // For all grades, not only for vectors.
            let (left, right) = (f.adjoint().apply(a), f.apply(b));
            assert_eq!(a.scalar_product(right), left.scalar_product(b));
            assert_eq!(f.adjoint().determinant(), f.determinant());
            // F̄(F(A)*) = det(F) A*, the formula of the inverse without division.
            let round_trip = f.apply(f.adjoint().apply(a.dual()).undual());
            assert_eq!(round_trip, a * f.determinant());
        }
    }

    #[test]
    fn adjoints_and_inverses_hold_for_every_grade() {
        check_adjoints::<G2>();
        check_adjoints::<G3>();
        check_adjoints::<Sta>();
        check_adjoints::<Cga3>();
    }

    #[test]
    fn a_map_and_its_inverse_cancel() {
        let mut random = Random::new(43);
        let columns: [_; 3] = std::array::from_fn(|_| random.vector3());
        let map = LinearMap::<G3> {
            images: columns.map(Multivector::from).to_vec(),
        };
        let inverse = map.inverse().expect("independent columns");
        let identity = LinearMap::from_fn(|v| v);
        assert_close!(&map * &inverse, identity);
        assert_close!(&inverse * &map, identity);
        let flat = LinearMap::<G3>::from_fn(|v| v - v.grade(1) * 1.0);
        assert!(flat.inverse().is_none());
    }

    #[test]
    fn symmetric_maps_are_stretches_along_principal_axes() {
        let mut random = Random::new(44);
        for _ in 0..50 {
            let f = LinearMap::<G3> {
                images: (0..3)
                    .map(|_| Multivector::from(random.vector3()))
                    .collect(),
            };
            let symmetric = &f.adjoint() * &f;
            let found = symmetric.principal_axes().expect("symmetric");
            let product: f64 = found.axes.iter().map(|(_, factor)| factor).product();
            let determinant = symmetric.determinant();
            assert!((product - determinant).abs() <= 1e-9 * determinant.abs());
            for (e, (axis, _)) in basis().zip(&found.axes) {
                assert_close!(found.rotor * e * found.rotor.reverse(), *axis);
            }
            // A random map is not symmetric.
            assert_eq!(f.principal_axes(), None);
        }
        // Equal factors, and a map that is zero, must not disturb the method.
        let zero = LinearMap::<G3>::from_fn(|v| v * 0.0);
        assert!(zero.principal_axes().is_some());
        let identity = LinearMap::<G3>::from_fn(|v| v);
        assert!(identity.principal_axes().is_some());
    }
}
