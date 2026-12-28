// harness: run
//! Two qubits in one algebra, and how far their answers can agree.
//!
//! Run with: `cargo run --example ch14_two_qubits`

use bladeworks::plane::Even2;
use bladeworks::qubit::{Gate, Register};
use bladeworks::random::Random;
use bladeworks::space::{Bivector3, Vector3};
use bladeworks::spinor::from_column;
use bladeworks::{Blade, Multivector, algebra};

// ANCHOR: algebra
algebra! {
    /// A copy of space for each of two qubits.
    Two: [a1 = 1, a2 = 1, a3 = 1, b1 = 1, b2 = 1, b3 = 1]
}

type M = Multivector<Two>;

/// The even element of one qubit, in the copy that belongs to it.
fn copy(state: [Even2; 2], qubit: u32) -> M {
    let even = from_column(state);
    let Bivector3 { yz, zx, xy } = even.bivector;
    let blade = |bits: u32| Blade::from_bits(bits << (3 * qubit));
    [(0b000, even.scalar), (0b110, yz), (0b101, -zx), (0b011, xy)]
        .map(|(bits, x)| (blade(bits), x))
        .into_iter()
        .collect()
}

/// The projector `½ (1 - a12 b12)`: with it, both planes act in the same way.
fn one_phase() -> M {
    let planes = [0b011, 0b011 << 3].map(|bits| M::term(Blade::from_bits(bits), 1.0));
    (M::from(1.0) - planes[0] * planes[1]) * 0.5
}
// ANCHOR_END: algebra

// ANCHOR: state
/// The state of two qubits: a sum of products, one for each row of bits.
fn state(register: &Register) -> M {
    let basis = [
        [Even2::ONE, Even2::from(0.0)],
        [Even2::from(0.0), Even2::ONE],
    ];
    let sum = (0..4).fold(M::zero(), |sum, bits: usize| {
        // The amplitude can go to either of the two. It is the same phase.
        let [zero, one] = basis[bits & 1];
        let amplitude = register.amplitude(bits);
        let first = copy([zero * amplitude, one * amplitude], 0);
        sum + first * copy(basis[bits >> 1], 1)
    });
    sum * one_phase()
}
// ANCHOR_END: state

/// The mean value of a product of two answers, counted as 1 and -1.
fn correlation(register: &Register, along: [Vector3; 2]) -> f64 {
    // Turn both directions to `e3`, and look at the probabilities.
    let mut turned = register.clone();
    for (qubit, n) in (0..).zip(along) {
        let axis = n.cross(Vector3::E3);
        let angle = axis.length().atan2(n.z);
        let axis = axis.normalized().unwrap_or(Vector3::E1);
        turned.apply(Gate::turn(axis * angle), &[], qubit);
    }
    let sign = |bits: usize| {
        if bits.count_ones() % 2 == 0 {
            1.0
        } else {
            -1.0
        }
    };
    (0..4)
        .map(|bits| sign(bits) * turned.amplitude(bits).length_squared())
        .sum()
}

fn main() {
    // ANCHOR: compare
    // A random state, first as four complex numbers, and then as a multivector.
    let mut random = Random::new(2);
    let mut register = Register::new(2);
    for _ in 0..6 {
        for qubit in 0..2 {
            register.apply(Gate::turn(random.normal3()), &[], qubit);
        }
        register.apply(Gate::x(), &[0], 1);
    }
    let psi = state(&register);
    let picture = psi * psi.reverse();
    let count = |x: M| x.terms().filter(|(_, x)| x.abs() > 1e-12).count();
    println!("coefficients of the algebra: {}", M::zero().terms().count());
    println!("coefficients of the state:   {}", count(psi));
    println!("coefficients of ψ ψ̃:         {}", count(picture));
    let mut largest = 0.0_f64;
    for i in 0..3 {
        for j in 0..3 {
            // The coefficient of the plane `I a_i` times the plane `I b_j`.
            let planes = [i, j].map(|k| Blade::from_bits(0b111 ^ 1 << k));
            let both = Blade::from_bits(planes[0].bits() | planes[1].bits() << 3);
            let sign = |k: u32| if k == 1 { -1.0 } else { 1.0 };
            let found = -2.0 * sign(i) * sign(j) * picture[both];
            let axis = |k| [Vector3::E1, Vector3::E2, Vector3::E3][k as usize];
            let expected = correlation(&register, [axis(i), axis(j)]);
            largest = largest.max((found - expected).abs());
        }
    }
    println!("all nine correlations agree: {}", largest < 1e-12);
    // ANCHOR_END: compare

    // ANCHOR: bell
    // Entangle two qubits more and more.
    println!("\nangle   arrows           largest value of S");
    for degrees in [0.0, 30.0, 60.0, 90.0_f64] {
        let mut pair = Register::new(2);
        pair.apply(Gate::turn(Vector3::E2 * degrees.to_radians()), &[], 0);
        pair.apply(Gate::x(), &[0], 1);
        let arrows = [0, 1].map(|qubit| pair.arrow(qubit).length());
        // Two directions for each qubit, in all combinations that make sense.
        let along = |angle: f64| {
            let (sin, cos) = angle.to_radians().sin_cos();
            Vector3::new(sin, 0.0, cos)
        };
        let sum = |b: f64| {
            let c = |a: f64, b: f64| correlation(&pair, [along(a), along(b)]);
            c(0.0, b) + c(0.0, -b) + c(90.0, b) - c(90.0, -b)
        };
        let best = (0..=90).map(|b| sum(f64::from(b))).fold(0.0, f64::max);
        println!(
            "{degrees:4.0}°   {:.3}   {:.3}   {best:.3}",
            arrows[0], arrows[1]
        );
    }
    // ANCHOR_END: bell
}
