// harness: run
//! A phase that is different from place to place, and what it does to an electron.
//!
//! Run with: `cargo run --example ch19_local_phase`

use bladeworks::Real;
use bladeworks::algebra::Sta;
use bladeworks::blade::Blade;
use bladeworks::calculus::{constant, value_at, vector_derivative};
use bladeworks::dual::Dual;
use bladeworks::multivector::Multivector;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, event};
use bladeworks::spinor::phase_plane;
use bladeworks::versor::Versor;

type Moving = Multivector<Sta, Dual>;

const MASS: f64 = 1.0;

/// The phase factor `e^(φ Iσ3)`.
fn phase(angle: Dual) -> Moving {
    constant(phase_plane()) * angle.sin() + angle.cos().into()
}

// ANCHOR: angles
/// The same angle everywhere.
fn constant_angle(_: Moving) -> Dual {
    Dual::from(0.8)
}

/// An angle that depends on time and place, chosen without any reason.
fn local_angle(x: Moving) -> Dual {
    let [t, x, y, z] = [0, 1, 2, 3].map(|k| x[Blade::vector(k)]);
    t.sin() * x + (y * z).cos()
}
// ANCHOR_END: angles

// ANCHOR: rest
/// What is left of `∇ψ Iσ3 - eAψ - mψγ0` at an event.
fn rest(state: impl Fn(Moving) -> Moving, potential: Spacetime, at: Spacetime) -> f64 {
    let here = value_at(&state, at);
    let g0 = Spacetime::basis(0);
    let rest = vector_derivative(&state, at) * phase_plane()
        - potential * here
        - here * g0 * MASS;
    rest.terms().map(|(_, x)| x * x).sum::<f64>().sqrt()
}
// ANCHOR_END: rest

fn main() {
    // ANCHOR: test
    let boost = Versor::<Sta>::boost(Vector3::new(0.4, -0.2, 0.7));
    let momentum = boost.velocity() * MASS;
    let wave = |x: Moving| {
        let angle = constant(momentum).scalar_product(x);
        constant(boost.into()) * phase(-angle)
    };
    let at = event(0.6, Vector3::new(1.1, -0.3, 0.9));
    println!("phase        without A   with eA = -∇α");
    for (name, angle) in [
        ("none", (|_| Dual::from(0.0)) as fn(Moving) -> Dual),
        ("constant", constant_angle),
        ("local", local_angle),
    ] {
        let turned = |x| wave(x) * phase(angle(x));
        let slope = vector_derivative(|x| angle(x).into(), at);
        let without = rest(turned, Spacetime::zero(), at);
        let with = rest(turned, -slope, at);
        println!("{name:10} {without:11.4} {with:15.4}");
    }
    // ANCHOR_END: test
}
