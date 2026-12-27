// harness: run
//! The rules of the vector derivative, tested, and what differences make of them.
//!
//! Run with: `cargo run --example ch01_rules`

use bladeworks::algebra::{G2, G3};
use bladeworks::calculus::{constant, value_at, vector_derivative};
use bladeworks::random::Random;
use bladeworks::subspace::Nondegenerate;
use bladeworks::{Approx, Dual, Multivector};

/// A field that also gets a constant vector.
type Field<A> = fn([Multivector<A, Dual>; 2]) -> Multivector<A, Dual>;

// ANCHOR: rules
/// Tests each rule at a random point, with a random constant vector `a`.
fn rules<A: Nondegenerate>(n: f64) -> [(&'static str, bool); 6] {
    let mut random = Random::new(11);
    let mut vector = || -> Multivector<A> {
        (0..)
            .take(A::BASIS.len())
            .map(|i| Multivector::<A>::basis(i) * random.between(-1.0, 1.0))
            .sum()
    };
    let (x, a) = (vector(), vector());
    let da = constant(a);
    let nabla = |field: Field<A>| vector_derivative(|x| field([x, da]), x);
    [
        ("∇ x     = n", nabla(|[x, _]| x), Multivector::from(n)),
        ("∇ x²    = 2x", nabla(|[x, _]| x * x), x * 2.0),
        ("∇ (a·x) = a", nabla(|[x, a]| (a * x).grade(0)), a),
        (
            "∇ (a∧x) = (1-n) a",
            nabla(|[x, a]| a.wedge(x)),
            a * (1.0 - n),
        ),
        ("∇ (x a) = n a", nabla(|[x, a]| x * a), a * n),
        ("∇ (a x) = (2-n) a", nabla(|[x, a]| a * x), a * (2.0 - n)),
    ]
    .map(|(rule, found, expected)| (rule, found.is_close(&expected)))
}
// ANCHOR_END: rules

// ANCHOR: field
/// Water that turns around the origin and runs into a drain there.
fn drain(x: Multivector<G2, Dual>) -> Multivector<G2, Dual> {
    let turning = x * Multivector::basis(0) * Multivector::basis(1);
    let flow = turning * Dual::from(2.0) - x * Dual::from(0.5);
    // The speed falls off outside of a radius of about 1.
    flow * (Dual::from(1.0) / (Dual::from(1.0) + (x * x).scalar()))
}
// ANCHOR_END: field

// ANCHOR: differences
/// The derivative from the values at four points around `at`, with the distance `h`.
fn from_differences(at: Multivector<G2>, h: f64) -> Multivector<G2> {
    let value = |x| value_at(drain, x);
    [0, 1]
        .map(Multivector::basis)
        .map(|e| e * (value(at + e * h) - value(at - e * h)) / (2.0 * h))
        .into_iter()
        .sum()
}
// ANCHOR_END: differences

fn main() {
    // ANCHOR: report
    println!("rule                 plane   space");
    for ((rule, plane), (_, space)) in
        rules::<G2>(2.0).into_iter().zip(rules::<G3>(3.0))
    {
        let mark = |ok| if ok { "ok" } else { "wrong" };
        println!("{rule:<19}  {:<5}   {}", mark(plane), mark(space));
    }
    // ANCHOR_END: report

    // ANCHOR: errors
    let at = Multivector::basis(0) * 0.75 + Multivector::basis(1) * 0.5;
    let exact = vector_derivative(drain, at);
    println!("\ndivergence and rotation at one point: {exact:.6}");
    println!("distance   error of the differences");
    for h in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-7, 1e-9, 1e-11] {
        let error = (from_differences(at, h) - exact).norm_squared().sqrt();
        println!("{h:8.0e}   {error:.0e}");
    }
    // ANCHOR_END: errors
}
