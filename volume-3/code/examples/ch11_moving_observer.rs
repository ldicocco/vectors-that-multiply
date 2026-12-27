// harness: run
//! What becomes of a field when the observer moves, and the field of a fast charge.
//!
//! Run with: `cargo run --example ch11_moving_observer`

use bladeworks::algebra::Sta;
use bladeworks::calculus::{constant, vector_derivative};
use bladeworks::fields::{join, split};
use bladeworks::random::Random;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, event, in_space, seen_by};
use bladeworks::{Approx, Multivector, Real, Versor};
use std::f64::consts::PI;

// ANCHOR: charge
/// The field at `x` of a charge of size 1 that moves with `u` through the origin.
fn charge<T: Real>(
    u: Multivector<Sta, T>,
    x: Multivector<Sta, T>,
) -> Multivector<Sta, T> {
    // The time and the squared distance for somebody who moves with the charge.
    let time = x.scalar_product(u);
    let square = time * time - (x * x).scalar();
    let sphere = T::from(4.0 * PI) * square * square.sqrt();
    x.wedge(u) * (T::ONE / sphere)
}
// ANCHOR_END: charge

fn main() {
    // ANCHOR: magnet
    let nothing = Vector3::default();
    let fields = [
        ("a magnet at rest", join(nothing, Vector3::E3)),
        ("a capacitor at rest", join(Vector3::E2, nothing)),
    ];
    for (name, field) in fields {
        println!("{name}, for an observer who moves along e1");
        for speed in [0.0_f64, 0.1, 0.6] {
            let observer = Versor::boost(Vector3::E1 * speed.atanh());
            let [e, b] = split(seen_by(observer, field));
            println!("  speed {speed:.1}   E = {e:.3}   B = {b:.3}");
        }
    }
    // ANCHOR_END: magnet

    // ANCHOR: pancake
    println!("\n         4π × the electric field at the distance 1");
    println!("angle    speed 0   speed 0.5   speed 0.9   speed 0.99");
    for degrees in [0.0_f64, 30.0, 60.0, 90.0] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let x = event(0.0, Vector3::E1 * cos + Vector3::E2 * sin);
        print!("{degrees:4}°");
        for speed in [0.0_f64, 0.5, 0.9, 0.99] {
            let u = Versor::boost(Vector3::E1 * speed.atanh()).velocity();
            let [e, _] = split(in_space(charge(u, x)));
            print!("    {:8.4}", e.length() * 4.0 * PI);
        }
        println!();
    }
    // ANCHOR_END: pancake

    // ANCHOR: maxwell
    let mut random = Random::new(11);
    let largest = (0..1000)
        .map(|_| {
            let u = Versor::boost(random.vector3() * 0.1).velocity();
            let x = event(random.between(-1.0, 1.0), random.vector3() * 0.2);
            let field = |x| charge(constant(u), x);
            vector_derivative::<Sta>(field, x).deviation(&Spacetime::zero())
        })
        .fold(0.0, f64::max);
    println!("\nnabla F is zero away from the charge: {}", largest < 1e-9);
    // ANCHOR_END: maxwell
}
