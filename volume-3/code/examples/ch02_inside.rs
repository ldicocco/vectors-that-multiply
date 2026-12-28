// harness: run
//! A field inside a region, calculated from its values on the boundary.
//!
//! Run with: `cargo run --example ch02_inside`

use bladeworks::algebra::{Algebra, G2, G3};
use bladeworks::calculus::{constant, value_at};
use bladeworks::plane::{Rotor2, Vector2};
use bladeworks::{Dual, Multivector, Real};
use std::f64::consts::TAU;

type Field<A> = fn(Multivector<A, Dual>) -> Multivector<A, Dual>;

// ANCHOR: source
/// The field `x / |x|ⁿ` around a point, whose vector derivative is zero everywhere
/// else.
///
/// `n` is the dimension of the space, 2 or 3.
fn source<A: Algebra, const N: i32>(x: Multivector<A>) -> Multivector<A> {
    x / x.norm_squared().sqrt().powi(N)
}
// ANCHOR_END: source

// ANCHOR: rebuild
/// Pieces of a unit circle or unit sphere: a point, which is also the normal, and a
/// size.
type Boundary<A> = Vec<(Multivector<A>, f64)>;

/// The field at a point, from the values on the boundary only.
fn rebuild<A: Algebra, const N: i32>(
    field: Field<A>,
    boundary: &Boundary<A>,
    at: Multivector<A>,
) -> Multivector<A> {
    let whole: f64 = boundary.iter().map(|(_, size)| size).sum();
    boundary
        .iter()
        .map(|&(x, size)| {
            let normal = x;
            source::<A, N>(x - at) * normal * value_at(field, x) * (size / whole)
        })
        .sum()
}
// ANCHOR_END: rebuild

fn circle(n: u32) -> Boundary<G2> {
    let step = TAU / f64::from(n);
    (0..n)
        .map(|i| Rotor2::new(f64::from(i) * step).rotate(Vector2::E1))
        .map(|x| (x.into(), step))
        .collect()
}

fn sphere(n: u32) -> Boundary<G3> {
    let (dz, da) = (2.0 / f64::from(n), TAU / f64::from(2 * n));
    let heights = (0..n).map(|i| -1.0 + (f64::from(i) + 0.5) * dz);
    heights
        .flat_map(|z| {
            (0..2 * n).map(move |j| {
                let (sin, cos) = (f64::from(j) * da).sin_cos();
                let r = (1.0 - z * z).sqrt();
                let [e1, e2, e3] = [0, 1, 2].map(Multivector::basis);
                (e1 * (r * cos) + e2 * (r * sin) + e3 * z, dz * da)
            })
        })
        .collect()
}

// ANCHOR: fields
/// The flow around a corner: `z³`, times a constant vector.
fn plane_flow(x: Multivector<G2, Dual>) -> Multivector<G2, Dual> {
    let z = Multivector::basis(0) * x;
    z * z * z * Multivector::basis(1)
}

/// The gravity of two masses outside of the sphere.
fn gravity(x: Multivector<G3, Dual>) -> Multivector<G3, Dual> {
    let e = |i, size| constant(Multivector::basis(i) * size);
    let pull = |mass: f64, place: Multivector<G3, Dual>| {
        let to_mass = place - x;
        let r = to_mass.norm_squared().sqrt();
        to_mass * (Dual::from(mass) / (r * r * r))
    };
    pull(8.0, e(0, 2.0) + e(1, 1.0)) + pull(3.0, e(2, -1.5))
}
// ANCHOR_END: fields

fn main() {
    // ANCHOR: plane
    let at = Multivector::basis(0) * 0.6 + Multivector::basis(1) * 0.3;
    let outside = at * 2.0;
    println!("in the plane    {:.6}", value_at(plane_flow, at));
    for n in [8, 16, 32, 64] {
        let inside = rebuild::<G2, 2>(plane_flow, &circle(n), at);
        println!("{n:6} points   {inside:.6}");
    }
    let nothing = rebuild::<G2, 2>(plane_flow, &circle(200), outside);
    println!("for a point outside: {}", tidy(nothing));
    // ANCHOR_END: plane

    // ANCHOR: space
    let at = Multivector::basis(0) * 0.3 + Multivector::basis(2) * -0.4;
    println!("\nin space        {:.4}", value_at(gravity, at));
    for n in [10, 20, 40, 80] {
        let inside = rebuild::<G3, 3>(gravity, &sphere(n), at);
        println!("{:6} points   {inside:.4}", 2 * n * n);
    }
    // ANCHOR_END: space
}

/// Rounds to nine digits, so that a tiny rest becomes 0.
fn tidy<A: Algebra>(x: Multivector<A>) -> Multivector<A> {
    x.map(|_, x| (x * 1e9).round() / 1e9 + 0.0)
}
