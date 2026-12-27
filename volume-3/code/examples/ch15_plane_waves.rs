// harness: run
//! Which plane waves solve the equation of Dirac?
//!
//! Run with: `cargo run --example ch15_plane_waves`

use bladeworks::Real;
use bladeworks::algebra::Sta;
use bladeworks::blade::Blade;
use bladeworks::calculus::{constant, value_at, vector_derivative};
use bladeworks::dual::Dual;
use bladeworks::multivector::Multivector;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use bladeworks::spacetime::{Spacetime, event};
use bladeworks::spinor::{flow, phase_plane};
use bladeworks::versor::Versor;
use std::f64::consts::FRAC_PI_2;

const MASS: f64 = 1.0;

// ANCHOR: rest
/// The size of `∇ψ Iσ3 - m ψ γ0` at a point, for the wave `ψ = ψ0 e^(±Iσ3 p·x)`.
fn rest(amplitude: Spacetime, momentum: Spacetime, sign: f64, at: Spacetime) -> f64 {
    let (plane, g0) = (phase_plane(), Spacetime::basis(0));
    let wave = |x: Multivector<Sta, Dual>| {
        let angle = constant(momentum * sign).scalar_product(x);
        constant(amplitude) * (constant(plane) * angle.sin() + angle.cos().into())
    };
    let rest = vector_derivative(wave, at) * plane - value_at(wave, at) * g0 * MASS;
    rest.terms().map(|(_, x)| x * x).sum::<f64>().sqrt()
}
// ANCHOR_END: rest

fn main() {
    // ANCHOR: electron
    // An electron with 0.6 of the speed of light along e1. At rest, its spin was turned
    // from e3 to e1.
    let boost = Versor::<Sta>::boost(Vector3::E1 * 0.6_f64.atanh());
    let turn = Rotor3::exp(Bivector3::E31 * FRAC_PI_2);
    let electron = Spacetime::from(boost * turn.into());
    let momentum = boost.velocity() * MASS;
    // ANCHOR_END: electron
    let show = |name: &str, x: Spacetime| {
        let [t, x, y, z] =
            [0, 1, 2, 3].map(|k| (x[Blade::vector(k)] * 100.0).round() / 100.0 + 0.0);
        println!("{name}  {t:5.2} {x:5.2} {y:5.2} {z:5.2}");
    };
    show("momentum    ", momentum);
    show("flow ψ γ0 ψ̃ ", flow(electron));
    let spin = electron * Spacetime::basis(3) * electron.reverse();
    show("spin ψ γ3 ψ̃ ", spin);

    // ANCHOR: signs
    let volume: Spacetime = (0..4).map(Spacetime::basis).product();
    let at = event(0.3, Vector3::new(1.2, -0.5, 0.8));
    println!("\namplitude   phase -p·x   phase +p·x");
    for (name, amplitude) in [("L", electron), ("L I", electron * volume)] {
        let [minus, plus] = [-1.0, 1.0].map(|sign| rest(amplitude, momentum, sign, at));
        println!("{name:9} {minus:12.3} {plus:12.3}");
    }
    // ANCHOR_END: signs
}
