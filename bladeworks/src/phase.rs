//! Phase space with any number of planes (Volume 2, Chapters 16 and 18).

use crate::algebra::Algebra;
use crate::dual::{Dual, partials};
use crate::multivector::Multivector;
use crate::space::Bivector3;
use crate::subspace::reciprocal_frame;

// ANCHOR: space
/// A phase space with `D` coordinates: first the positions, then their momenta.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseSpace<A: Algebra, const D: usize> {
    /// One vector for each coordinate.
    frame: [Multivector<A>; D],
    /// The vectors that read off the coordinates.
    reciprocal: [Multivector<A>; D],
    /// One plane for each pair, added up.
    planes: Multivector<A>,
}

impl<A: Algebra, const D: usize> PhaseSpace<A, D> {
    /// The space with these axes. The momentum of axis `i` is axis `i + D/2`.
    ///
    /// `None` if the vectors are not independent, or if `D` is odd.
    pub fn new(frame: [Multivector<A>; D]) -> Option<Self> {
        let (positions, momenta) = frame.split_at(D / 2);
        let pairs = positions.iter().zip(momenta);
        let planes = pairs.fold(Multivector::zero(), |sum, (&a, &b)| sum + a.wedge(b));
        let reciprocal = reciprocal_frame(frame)?;
        (D % 2 == 0).then_some(Self {
            frame,
            reciprocal,
            planes,
        })
    }

    /// The bivector `J` that adds up the planes.
    pub fn planes(&self) -> Multivector<A> {
        self.planes
    }

    /// The state with these coordinates.
    pub fn state(&self, coordinates: [f64; D]) -> Multivector<A> {
        let terms = self.frame.into_iter().zip(coordinates);
        terms.fold(Multivector::zero(), |sum, (axis, x)| sum + axis * x)
    }

    /// The coordinates of a state.
    pub fn coordinates(&self, state: Multivector<A>) -> [f64; D] {
        self.reciprocal.map(|axis| axis.scalar_product(state))
    }
}
// ANCHOR_END: space

// ANCHOR: flow
impl<A: Algebra, const D: usize> PhaseSpace<A, D> {
    /// The gradient of a function of the coordinates.
    pub fn gradient(
        &self,
        f: impl Fn([Dual; D]) -> Dual,
        at: Multivector<A>,
    ) -> Multivector<A> {
        let slopes = partials(f, self.coordinates(at));
        let terms = self.reciprocal.into_iter().zip(slopes);
        terms.fold(Multivector::zero(), |sum, (axis, x)| sum + axis * x)
    }

    /// Hamilton's equations: `ẋ = -∇H ⌋ J`.
    pub fn flow(
        &self,
        energy: impl Fn([Dual; D]) -> Dual,
        at: Multivector<A>,
    ) -> Multivector<A> {
        -self.gradient(energy, at).contract(self.planes)
    }

    /// The Poisson bracket `{f, g} = -(∇f ∧ ∇g) ⌋ J`.
    pub fn bracket(
        &self,
        f: impl Fn([Dual; D]) -> Dual,
        g: impl Fn([Dual; D]) -> Dual,
        at: Multivector<A>,
    ) -> f64 {
        let area = self.gradient(f, at).wedge(self.gradient(g, at));
        -area.contract(self.planes).scalar()
    }
}
// ANCHOR_END: flow

// ANCHOR: body
/// The bracket of two functions of the angular momentum in a body's own frame,
/// `{f, g}(M) = M · (∇f × ∇g)`.
///
/// The functions take the components of `M` in the planes `e23`, `e31` and `e12`.
pub fn body_bracket(
    f: impl Fn([Dual; 3]) -> Dual,
    g: impl Fn([Dual; 3]) -> Dual,
    at: Bivector3,
) -> f64 {
    let coordinates = [at.yz, at.zx, at.xy];
    let [f, g] = [partials(f, coordinates), partials(g, coordinates)]
        .map(|[yz, zx, xy]| Bivector3::new(yz, zx, xy));
    at.inner(f.commutator(g))
}
// ANCHOR_END: body

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mechanics::Inertia;
    use crate::random::Random;
    use crate::scalar::Real;
    use crate::{algebra, assert_close};

    algebra! {
        /// Two positions and two momenta, all perpendicular.
        Euclidean4: [q1 = 1, q2 = 1, p1 = 1, p2 = 1]
    }

    algebra! {
        /// Two planes in which one axis has a negative square.
        Balanced4: [a1 = 1, a2 = 1, b1 = -1, b2 = -1]
    }

    fn euclidean() -> PhaseSpace<Euclidean4, 4> {
        PhaseSpace::new([0, 1, 2, 3].map(Multivector::basis)).expect("a basis")
    }

    /// `q` and `p` square to zero, and `q · p = 1`.
    fn balanced() -> PhaseSpace<Balanced4, 4> {
        let [a1, a2, b1, b2] = [0, 1, 2, 3].map(Multivector::basis);
        let half = 0.5_f64.sqrt();
        let frame = [a1 + b1, a2 + b2, a1 - b1, a2 - b2].map(|v| v * half);
        PhaseSpace::new(frame).expect("a basis")
    }

    /// A function without any symmetry.
    fn energy([a, b, c, d]: [Dual; 4]) -> Dual {
        c * c * a.cos() + d * d * d + a * b * d + (b * c).sin()
    }

    fn other([a, b, c, d]: [Dual; 4]) -> Dual {
        a * d - b * c + a * a * b
    }

    fn check<A: Algebra>(space: PhaseSpace<A, 4>) {
        let mut random = Random::new(140);
        for _ in 0..50 {
            let at = std::array::from_fn(|_| random.between(-1.5, 1.5));
            let state = space.state(at);
            let [f1, f2, f3, f4] = partials(other, at);
            let [h1, h2, h3, h4] = partials(energy, at);
            // q̇ = ∂H/∂p, ṗ = -∂H/∂q.
            let flow = space.coordinates(space.flow(energy, state));
            for (found, expected) in flow.into_iter().zip([h3, h4, -h1, -h2]) {
                assert_close!(found, expected);
            }
            let bracket = space.bracket(other, energy, state);
            assert_close!(bracket, f1 * h3 - f3 * h1 + f2 * h4 - f4 * h2);
        }
    }

    #[test]
    fn hamiltons_equations_do_not_depend_on_the_metric() {
        check(euclidean());
        check(balanced());
        assert!(PhaseSpace::new([Multivector::<Euclidean4>::basis(0); 2]).is_none());
    }

    #[test]
    fn the_bracket_of_a_body_gives_eulers_equation() {
        let mut random = Random::new(141);
        let inertia = Inertia {
            yz: 1.0,
            zx: 2.0,
            xy: 3.5,
        };
        let energy = |[a, b, c]: [Dual; 3]| {
            let part = |m: Dual, moment: f64| m * m * Dual::from(0.5 / moment);
            part(a, inertia.yz) + part(b, inertia.zx) + part(c, inertia.xy)
        };
        for _ in 0..50 {
            let m = random.vector3().plane();
            let change = inertia.rate(m).commutator(m);
            let rates = [
                body_bracket(|[a, _, _]| a, energy, m),
                body_bracket(|[_, b, _]| b, energy, m),
                body_bracket(|[_, _, c]| c, energy, m),
            ];
            assert_close!(Bivector3::new(rates[0], rates[1], rates[2]), change);
            assert_close!(body_bracket(|[a, _, _]| a, |[_, b, _]| b, m), -m.xy);
            // The size of M has the bracket 0 with everything.
            let size = |[a, b, c]: [Dual; 3]| a * a + b * b + c * c;
            assert_close!(body_bracket(size, |[a, b, c]| a * b.sin() + c, m), 0.0);
        }
    }
}
