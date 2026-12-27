//! Derivatives of curves and fields (Volume 1, Chapter 21, and Volume 3, Chapter 1).

use crate::algebra::{Algebra, blades};
use crate::dual::Dual;
use crate::multivector::Multivector;
use crate::space::{Bivector3, Vector3};
use crate::subspace::Nondegenerate;

// ANCHOR: curve
/// The motion of a point at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Where the point is.
    pub position: Vector3,
    /// The first derivative.
    pub velocity: Vector3,
    /// The second derivative.
    pub acceleration: Vector3,
}

impl Moment {
    /// Differentiates a curve twice, with dual numbers whose parts are dual numbers.
    pub fn of(curve: impl Fn(Dual<Dual>) -> [Dual<Dual>; 3], time: f64) -> Self {
        let coordinates = curve(Dual::variable(Dual::variable(time)));
        Self {
            position: coordinates.map(|x| x.value.value).into(),
            velocity: coordinates.map(|x| x.value.slope).into(),
            acceleration: coordinates.map(|x| x.slope.slope).into(),
        }
    }

    /// The curvature `v ∧ a / |v|³`: one over the radius of the circle that fits best,
    /// in the plane of that circle.
    ///
    /// `None` if the point stands still.
    pub fn curvature(self) -> Option<Bivector3> {
        let speed = self.velocity.length();
        let area = self.velocity.wedge(self.acceleration);
        (speed > 0.0).then(|| area / speed.powi(3))
    }
}
// ANCHOR_END: curve

// ANCHOR: along
/// How fast a field changes if you start at `at` and walk along `direction`.
///
/// The field may have values of any grade: numbers, vectors, planes.
pub fn derivative_along<A: Algebra>(
    field: impl Fn(Multivector<A, Dual>) -> Multivector<A, Dual>,
    at: Multivector<A>,
    direction: Multivector<A>,
) -> Multivector<A> {
    let start = at.terms().zip(direction.terms());
    let start =
        start.map(|((blade, value), (_, slope))| (blade, Dual { value, slope }));
    let value = field(start.collect());
    value.terms().map(|(blade, x)| (blade, x.slope)).collect()
}
// ANCHOR_END: along

// ANCHOR: nabla
/// The vector derivative `∇F`: the sum of `eₖ⁻¹` times the change of `F` along `eₖ`.
///
/// For a field of numbers it is the gradient. For a field of vectors its grade 0 is the
/// divergence, and its grade 2 the rotation, as a plane.
pub fn vector_derivative<A: Nondegenerate>(
    field: impl Fn(Multivector<A, Dual>) -> Multivector<A, Dual>,
    at: Multivector<A>,
) -> Multivector<A> {
    (0..)
        .take(A::BASIS.len())
        .map(Multivector::<A>::basis)
        .fold(Multivector::zero(), |sum, e| {
            // The square of `e` is 1 or -1, so its inverse is `e` times the square.
            let inverse = e * (e * e).scalar();
            sum + inverse * derivative_along(&field, at, e)
        })
}
// ANCHOR_END: nabla

// ANCHOR: laplacian
/// The vector derivative applied twice, `∇²F`.
///
/// `∇²` behaves like a number: it does not mix the parts of the field. In a space with
/// negative squares it is the operator of the wave equation.
pub fn laplacian<A: Nondegenerate>(
    field: impl Fn(Multivector<A, Dual<Dual>>) -> Multivector<A, Dual<Dual>>,
    at: Multivector<A>,
) -> Multivector<A> {
    (0..)
        .take(A::BASIS.len())
        .map(Multivector::<A>::basis)
        .fold(Multivector::zero(), |sum, e| {
            // The value and the slope both have the slope `e`.
            let start = at.terms().zip(e.terms()).map(|((blade, x), (_, slope))| {
                let value = Dual { value: x, slope };
                let slope = Dual::constant(slope);
                (blade, Dual { value, slope })
            });
            let value = field(start.collect());
            let second = value.terms().map(|(blade, x)| (blade, x.slope.slope));
            let second: Multivector<A> = second.collect();
            sum + second * (e * e).scalar()
        })
}
// ANCHOR_END: laplacian

// ANCHOR: constant
/// An element that does not change, with coefficients that could.
pub fn constant<A: Algebra>(element: Multivector<A>) -> Multivector<A, Dual> {
    element
        .terms()
        .map(|(b, x)| (b, Dual::constant(x)))
        .collect()
}
// ANCHOR_END: constant

// ANCHOR: value
/// The value of a field at a point, without its derivatives.
pub fn value_at<A: Algebra>(
    field: impl Fn(Multivector<A, Dual>) -> Multivector<A, Dual>,
    at: Multivector<A>,
) -> Multivector<A> {
    let value = field(constant(at));
    value.terms().map(|(blade, x)| (blade, x.value)).collect()
}
// ANCHOR_END: value

// ANCHOR: multivector
/// The derivative `∂f` of a number by a multivector: `df = ⟨dX ∂f⟩` for every small `dX`.
///
/// It has a part for every grade. If `X` is known to be a vector, only the vector part of
/// the result has a meaning, and so on.
pub fn multivector_derivative<A: Nondegenerate>(
    f: impl Fn(Multivector<A, Dual>) -> Dual,
    at: Multivector<A>,
) -> Multivector<A> {
    let f = |x| Multivector::from(f(x));
    let all = blades::<A>().into_iter();
    all.fold(Multivector::zero(), |sum, blade| {
        let blade = Multivector::term(blade, 1.0);
        // The blade that gives 1 with this one, and 0 with all others.
        let inverse = blade * (blade * blade).scalar();
        sum + inverse * derivative_along(f, at, blade).scalar()
    })
}
// ANCHOR_END: multivector

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::{G2, G3, Sta};
    use crate::random::Random;
    use crate::scalar::Real;
    use crate::{Approx, assert_close};

    type M = Multivector<G3>;
    type D = Multivector<G3, Dual>;

    #[test]
    fn a_circle_has_the_curvature_of_its_radius() {
        let mut random = Random::new(101);
        for _ in 0..50 {
            let [r, rate, t] = std::array::from_fn(|_| random.between(0.3, 3.0));
            let (radius, omega) = (Dual::from(r), Dual::from(rate));
            let circle = |t: Dual<Dual>| {
                let angle = omega * t;
                [radius * angle.cos(), radius * angle.sin(), Dual::from(2.0)]
            };
            let moment = Moment::of(circle, t);
            let plane = Bivector3::E12;
            assert_close!(moment.curvature(), Some(plane / r));
            let from_center = moment.position - Vector3::E3 * 2.0;
            // The formulas of Chapter 5 and Chapter 8.
            assert_close!(moment.velocity, from_center.contract(plane) * rate);
            assert_close!(moment.acceleration, -from_center * (rate * rate));
        }
    }

    #[test]
    fn curvature_does_not_depend_on_the_speed() {
        let parabola = |t: Dual<Dual>| [t, t * t, Dual::from(0.0)];
        // The same parabola, traveled at another speed.
        let faster = |t: Dual<Dual>| parabola(t * t * t);
        let (slow, fast) = (Moment::of(parabola, 0.512), Moment::of(faster, 0.8));
        assert_close!(slow.position, fast.position);
        assert_close!(slow.curvature(), fast.curvature());
        let still = Moment::of(|_| [Dual::from(1.0); 3], 0.0);
        assert_eq!(still.curvature(), None);
    }

    #[test]
    fn the_derivative_along_a_direction_combines_the_slopes() {
        let mut random = Random::new(102);
        let field = |x: D| x * x.grade(1) * x + x.wedge(D::basis(1)) * D::basis(2);
        for _ in 0..50 {
            let [at, u] = std::array::from_fn(|_| M::from(random.vector3() / 10.0));
            let slopes = [0, 1, 2]
                .map(M::basis)
                .map(|e| derivative_along(field, at, e) * u.scalar_product(e));
            let sum = slopes[0] + slopes[1] + slopes[2];
            assert_close!(derivative_along(field, at, u), sum);
        }
    }

    #[test]
    fn derivatives_with_known_answers() {
        let mut random = Random::new(103);
        for _ in 0..50 {
            let at = M::from(random.vector3() / 5.0);
            let a = M::from(random.vector3() / 5.0);
            let plane = M::from(random.vector3().plane() / 5.0);
            let (da, dp) = (constant(a), constant(plane));
            assert_close!(vector_derivative(|x: D| x, at), M::from(3.0));
            assert_close!(vector_derivative(|x: D| x * x, at), at * 2.0);
            let along = |x: D| D::from(da.scalar_product(x));
            assert_close!(vector_derivative(along, at), a);
            // A turning body: twice the rate of turning.
            assert_close!(vector_derivative(|x: D| x.contract(dp), at), plane * 2.0);
            // A constant factor on the right can wait outside, one on the left cannot.
            assert_close!(vector_derivative(|x: D| x * da, at), a * 3.0);
            assert_close!(vector_derivative(|x: D| da * x, at), -a);
            // The inverse square law has no sources and no rotation.
            let gravity = |x: D| {
                let r = (x * x).scalar().sqrt();
                x * (Dual::from(-1.0) / (r * r * r))
            };
            let far = at + M::basis(0) * 5.0;
            assert_close!(vector_derivative(gravity, far), M::zero());
        }
    }

    #[test]
    fn the_laplacian_is_the_derivative_of_the_derivative() {
        let mut random = Random::new(104);
        for _ in 0..20 {
            let at = M::from(random.vector3() / 5.0) + M::basis(1) * 4.0;
            // ∇² x² = 6, and ∇² (x² x) = 10 x.
            assert_close!(laplacian(|x| x * x, at), M::from(6.0));
            assert_close!(laplacian(|x| x * x * x, at), at * 10.0);
            // The potential of a charge.
            let potential = |x: Multivector<G3, Dual<Dual>>| {
                let r = (x * x).scalar().sqrt();
                Multivector::from(Dual::from(1.0) / r)
            };
            assert_close!(laplacian(potential, at), M::zero());
        }
        // A wave in spacetime that runs along e1 with the speed of light.
        let at = Multivector::<Sta>::basis(0) * 0.4 + Multivector::basis(1) * 1.1;
        let e = [0, 1].map(Multivector::<Sta, Dual<Dual>>::basis);
        let wave = |x: Multivector<Sta, Dual<Dual>>| {
            let phase = x.scalar_product(e[0]) + x.scalar_product(e[1]);
            Multivector::from(phase.sin())
        };
        assert_close!(laplacian(wave, at), Multivector::zero());
    }

    #[test]
    fn a_field_has_the_same_value_with_and_without_slopes() {
        let at = M::basis(0) * 2.0 + M::basis(2);
        assert_eq!(value_at(|x| x * x * D::basis(1), at), M::basis(1) * 5.0);
    }

    #[test]
    fn negative_squares_are_taken_into_account() {
        let at = Multivector::<Sta>::basis(0) * 2.0 + Multivector::basis(1);
        let nabla = vector_derivative(|x: Multivector<Sta, Dual>| x, at);
        assert_close!(nabla, Multivector::from(4.0));
        let square = vector_derivative(|x: Multivector<Sta, Dual>| x * x, at);
        assert_close!(square, at * 2.0);
        // In the plane, z = e1 x has the vector derivative zero, and so have its powers.
        let e1 = Multivector::<G2, Dual>::basis(0);
        let power = |x: Multivector<G2, Dual>| e1 * x * e1 * x * e1 * x;
        let at = Multivector::<G2>::basis(0) * 0.7 + Multivector::basis(1) * 1.9;
        assert!(vector_derivative(power, at).is_close(&Multivector::zero()));
    }

    /// The rules of Volume 2, Chapter 10, for all grades at once.
    fn check_rules<A: Nondegenerate>() {
        let mut random = Random::new(150);
        let mut element = || -> Multivector<A> {
            let all = blades::<A>().into_iter();
            all.map(|blade| (blade, random.between(-1.0, 1.0)))
                .collect()
        };
        for _ in 0..20 {
            let [x, a, b] = std::array::from_fn(|_| element());
            let [da, db] = [a, b].map(constant);
            let close =
                |found: Multivector<A>, expected| assert_close!(found, expected);
            close(multivector_derivative(|x| (x * da).scalar(), x), a);
            close(
                multivector_derivative(|x| (x.reverse() * da).scalar(), x),
                a.reverse(),
            );
            close(
                multivector_derivative(|x| (x * x.reverse()).scalar(), x),
                x.reverse() * 2.0,
            );
            close(
                multivector_derivative(|x| (x * da * x.reverse() * db).scalar(), x),
                a * x.reverse() * b + a.reverse() * x.reverse() * b.reverse(),
            );
        }
    }

    #[test]
    fn rules_for_derivatives_by_multivectors() {
        check_rules::<G2>();
        check_rules::<G3>();
        check_rules::<Sta>();
    }
}
