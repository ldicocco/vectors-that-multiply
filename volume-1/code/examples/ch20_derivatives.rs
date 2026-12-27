// harness: run
//! Derivatives without paper: values and slopes in one number.
//!
//! Run with: `cargo run --example ch20_derivatives`

use std::f64::consts::TAU;

use bladeworks::algebra::G3;
use bladeworks::dual::{derivative, find_root};
use bladeworks::{Dual, Multivector, Real};

// ANCHOR: formula
/// One formula for every kind of number: `f(2) = 0.2`, and the slope there is `-0.16`.
fn f<T: Real>(x: T) -> T {
    T::ONE / (T::ONE + x * x)
}
// ANCHOR_END: formula

// ANCHOR: energy
/// The energy of two argon atoms at a distance in nanometers, in units of 10⁻²¹ J.
fn energy<T: Real>(distance: T) -> T {
    let (depth, size) = (T::from(1.654), T::from(0.3405));
    let ratio = size / distance;
    let cube = ratio * ratio * ratio;
    let sixth = cube * cube;
    T::from(4.0) * depth * (sixth * sixth - sixth)
}
// ANCHOR_END: energy

fn main() -> Result<(), &'static str> {
    // ANCHOR: first
    println!("f(2)     = {}", f(2.0));
    println!("f(2 + ε) = {:.2}", f(Dual::variable(2.0)));
    // ANCHOR_END: first

    // ANCHOR: differences
    let exact = derivative(f, 2.0);
    println!("\nstep     one-sided   two-sided");
    for exponent in (1..=13).step_by(2) {
        let h = 10_f64.powi(-exponent);
        let one_sided = (f(2.0 + h) - f(2.0)) / h;
        let two_sided = (f(2.0 + h) - f(2.0 - h)) / (2.0 * h);
        let error = |slope: f64| (slope - exact).abs();
        println!(
            "{h:<8.0e} {:<11.0e} {:.0e}",
            error(one_sided),
            error(two_sided)
        );
    }
    // ANCHOR_END: differences

    // ANCHOR: root
    // A ball of wood, 0.6 times as dense as water, floats in it. How deep does it sink,
    // in units of its radius?
    let depth = find_root(|h| h * h * (Dual::from(3.0) - h) - Dual::from(2.4), 1.0);
    println!("\ndepth {:.6}", depth.ok_or("no root")?);
    // ANCHOR_END: root

    // ANCHOR: second
    // At rest, the slope of the energy is zero. The second derivative is the stiffness
    // of the bond, and the stiffness gives the frequency.
    let rest = find_root(|r| derivative(energy, r), 0.35).ok_or("no rest position")?;
    let stiffness = 1e-3 * derivative(|r| derivative(energy, r), rest);
    let reduced_mass = 0.5 * 39.948 * 1.660_54e-27;
    let frequency = (stiffness / reduced_mass).sqrt() / TAU;
    println!(
        "\nargon: {rest:.4} nm apart, energy {:.3}e-21 J",
        energy(rest)
    );
    println!(
        "stiffness {stiffness:.3} N/m, frequency {:.2} THz",
        1e-12 * frequency
    );
    // ANCHOR_END: second

    // ANCHOR: rotor
    // A wheel that makes 0.5 radians per second, at the time 2 s + ε.
    let time = Dual::variable(2.0);
    let half = Dual::from(0.5 * 0.5) * time;
    let [e1, e2] = [0, 1].map(Multivector::<G3, Dual>::basis);
    let rotor = Multivector::from(half.cos()) - e1 * e2 * half.sin();
    let point = e1 * Dual::from(3.0);
    println!("\nx = {:.4}", (rotor * point * rotor.reverse()).grade(1));
    // ANCHOR_END: rotor
    Ok(())
}
