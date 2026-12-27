// harness: run
//! Water flows around a pillar: a field without sources and without rotation.
//!
//! Run with: `cargo run --example ch01_cylinder`

use bladeworks::algebra::G2;
use bladeworks::calculus::{value_at, vector_derivative};
use bladeworks::plane::{Rotor2, Vector2};
use bladeworks::random::Random;
use bladeworks::{Dual, Multivector};

type Plane = Multivector<G2, Dual>;

// ANCHOR: flow
/// The flow around a pillar of radius 1: `v = e1 - x⁻¹ e1 x⁻¹`.
fn around_pillar(x: Plane) -> Plane {
    let along = Plane::basis(0);
    let inverse = x * (Dual::from(1.0) / (x * x).scalar());
    along - inverse * along * inverse
}

/// The powers of `z = e1 x`, the complex numbers of Volume 1.
fn power(x: Plane, n: usize) -> Plane {
    let z = Plane::basis(0) * x;
    (0..n).fold(Plane::from(Dual::from(1.0)), |product, _| product * z)
}
// ANCHOR_END: flow

fn main() {
    // ANCHOR: check
    let mut random = Random::new(12);
    let outside = std::iter::repeat_with(|| random.vector2())
        .filter(|x| x.length() > 1.0)
        .take(100);
    let largest = outside
        .flat_map(|x| {
            [around_pillar, |x| power(x, 2), |x| power(x, 3)]
                .map(|field| vector_derivative(field, x.into()))
        })
        .map(|derivative| derivative.norm_squared().sqrt())
        .fold(0.0, f64::max);
    println!("∇F = 0 for the flow, z² and z³: {}", largest < 1e-9);
    // ANCHOR_END: check

    // ANCHOR: speeds
    println!("\nangle   through the wall   along the wall");
    for angle in [180, 150, 120, 90] {
        let normal = Rotor2::new(f64::from(angle).to_radians()).rotate(Vector2::E1);
        let normal = Multivector::from(normal);
        let product = value_at(around_pillar, normal) * normal;
        let (through, along) = (product.grade(0), product.grade(2));
        let size = |part: Multivector<G2>| part.norm_squared().sqrt();
        println!("{angle:4}°   {:12.3}   {:16.3}", size(through), size(along));
    }
    // ANCHOR_END: speeds
}
