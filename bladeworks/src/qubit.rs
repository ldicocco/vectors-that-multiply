//! Qubits, their gates, and registers of several of them (Volume 4, Chapter 14).
//!
//! The state of one qubit is an [`Even3`], as in Volume 3, Chapter 13. "Up along `e3`"
//! is 0.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI};
use std::ops::Mul;

use crate::plane::Even2;
use crate::random::Random;
use crate::space::{Even3, Rotor3, Vector3};
use crate::spinor::{column, from_column, spin};

// ANCHOR: gate
/// A gate for one qubit: a rotation of the sphere, and a phase.
///
/// The phase of a single qubit cannot be observed. It becomes important if the gate
/// depends on another qubit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    /// The rotation.
    pub turn: Rotor3,
    /// The angle `α` of the factor `e^(iα)`.
    pub phase: f64,
}

impl Gate {
    /// The turn about an axis whose length is the angle, without a phase.
    pub fn turn(axis: Vector3) -> Self {
        let turn = Rotor3::exp(axis.plane());
        Self { turn, phase: 0.0 }
    }

    /// The same gate with an additional phase.
    pub fn with_phase(self, phase: f64) -> Self {
        let phase = self.phase + phase;
        Self { phase, ..self }
    }

    /// The gate X, which exchanges 0 and 1.
    pub fn x() -> Self {
        Self::turn(Vector3::E1 * PI).with_phase(FRAC_PI_2)
    }

    /// The gate Z, which changes the sign of 1.
    pub fn z() -> Self {
        Self::turn(Vector3::E3 * PI).with_phase(FRAC_PI_2)
    }

    /// The gate of Hadamard, which exchanges the axes `e1` and `e3`.
    pub fn h() -> Self {
        let axis = (Vector3::E1 + Vector3::E3) / 2.0_f64.sqrt();
        Self::turn(axis * PI).with_phase(FRAC_PI_2)
    }

    /// The gate S, a quarter turn about `e3`.
    pub fn s() -> Self {
        Self::turn(Vector3::E3 * FRAC_PI_2).with_phase(FRAC_PI_4)
    }

    /// The gate T, an eighth of a turn about `e3`.
    pub fn t() -> Self {
        Self::turn(Vector3::E3 * FRAC_PI_4).with_phase(FRAC_PI_8)
    }

    /// The gate that undoes this one.
    pub fn inverse(self) -> Self {
        Self {
            turn: self.turn.inverse(),
            phase: -self.phase,
        }
    }

    /// The state after the gate: the rotation from the left, the phase from the right.
    pub fn apply(self, state: Even3) -> Even3 {
        let (sin, cos) = self.phase.sin_cos();
        let phase = Even3 {
            scalar: cos,
            bivector: Vector3::E3.plane() * sin,
        };
        Even3::from(self.turn) * state * phase
    }
}

/// Composition: `second * first`, as for rotors.
impl Mul for Gate {
    type Output = Self;

    fn mul(self, first: Self) -> Self {
        Self {
            turn: self.turn * first.turn,
            phase: self.phase + first.phase,
        }
    }
}
// ANCHOR_END: gate

// ANCHOR: angles
impl Gate {
    /// The angles `a`, `b`, `c` for which the gate is a turn by `a` about `e3`, then a
    /// quarter turn about `e1`, then `b`, then another quarter turn, and then `c`, up
    /// to the phase.
    pub fn angles(self) -> [f64; 3] {
        let [up, down] = column(self.turn.into());
        // Where the north pole goes says how much has to be done in the middle.
        let middle = 2.0 * up.length().atan2(down.length());
        // Turns before and after it change the phases of the two numbers.
        let (first, last) = (-up.angle() - down.angle(), down.angle() - up.angle());
        [first - PI, middle, last]
    }
}
// ANCHOR_END: angles

// ANCHOR: register
/// The state of several qubits: a complex number for each row of bits.
#[derive(Clone, Debug, PartialEq)]
pub struct Register {
    /// Bit `k` of the index is the value of qubit `k`.
    amplitudes: Vec<Even2>,
}

impl Register {
    /// All qubits are 0.
    pub fn new(qubits: u32) -> Self {
        let mut amplitudes = vec![Even2::from(0.0); 1 << qubits];
        amplitudes[0] = Even2::ONE;
        Self { amplitudes }
    }

    /// The amplitude for a row of bits.
    pub fn amplitude(&self, bits: usize) -> Even2 {
        self.amplitudes[bits]
    }

    /// The states of one qubit, one for each setting of the others, and the setting.
    fn states(&self, qubit: u32) -> impl Iterator<Item = (usize, Even3)> {
        let bit = 1 << qubit;
        let others = (0..self.amplitudes.len()).filter(move |i| i & bit == 0);
        others.map(move |i| {
            let pair = [self.amplitudes[i], self.amplitudes[i | bit]];
            (i, from_column(pair))
        })
    }

    /// Applies a gate to one qubit, wherever all the qubits in `controls` are 1.
    ///
    /// # Panics
    ///
    /// If one of the qubits does not exist, or if the gate controls itself.
    pub fn apply(&mut self, gate: Gate, controls: &[u32], qubit: u32) {
        let exists = |&qubit: &u32| qubit < self.amplitudes.len().ilog2();
        assert!(
            exists(&qubit) && controls.iter().all(exists),
            "no such qubit"
        );
        assert!(!controls.contains(&qubit), "a qubit cannot control itself");
        let mask = controls
            .iter()
            .fold(0, |mask, &control| mask | 1 << control);
        let bit = 1 << qubit;
        for i in (0..self.amplitudes.len()).filter(|i| i & (mask | bit) == mask) {
            let pair = [self.amplitudes[i], self.amplitudes[i | bit]];
            let [up, down] = column(gate.apply(from_column(pair)));
            self.amplitudes[i] = up;
            self.amplitudes[i | bit] = down;
        }
    }
}
// ANCHOR_END: register

// ANCHOR: arrow
impl Register {
    /// The arrow of one qubit. It has the length 1 only if the qubit has a state of its
    /// own.
    pub fn arrow(&self, qubit: u32) -> Vector3 {
        self.states(qubit).map(|(_, state)| spin(state)).sum()
    }

    /// Asks one qubit whether it is 0 or 1. Afterward, it is what it has answered.
    pub fn measure(&mut self, qubit: u32, random: &mut Random) -> bool {
        let chance = 0.5 * (1.0 - self.arrow(qubit).z);
        let answer = random.between(0.0, 1.0) < chance;
        let share = if answer { chance } else { 1.0 - chance };
        for (i, amplitude) in self.amplitudes.iter_mut().enumerate() {
            *amplitude = if (i >> qubit & 1 == 1) == answer {
                *amplitude / share.sqrt()
            } else {
                Even2::from(0.0)
            };
        }
        answer
    }
}
// ANCHOR_END: arrow

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approx::Approx;

    /// Matrices as in every textbook, with the rows of `[[a, b], [c, d]]`.
    fn textbook() -> [(Gate, [[Even2; 2]; 2]); 5] {
        let number = Even2::from;
        let turn = |angle| Even2::from_polar(1.0, angle);
        let (zero, one, r) = (number(0.0), number(1.0), number(0.5_f64.sqrt()));
        [
            (Gate::x(), [[zero, one], [one, zero]]),
            (Gate::z(), [[one, zero], [zero, -one]]),
            (Gate::h(), [[r, r], [r, -r]]),
            (Gate::s(), [[one, zero], [zero, turn(FRAC_PI_2)]]),
            (Gate::t(), [[one, zero], [zero, turn(FRAC_PI_4)]]),
        ]
    }

    fn state(random: &mut Random) -> Even3 {
        Even3 {
            scalar: random.normal(),
            bivector: random.normal3().plane(),
        }
    }

    // ANCHOR: test
    #[test]
    fn gates_are_the_matrices_of_the_textbooks() {
        let mut random = Random::new(140);
        for (gate, [[a, b], [c, d]]) in textbook() {
            let state = state(&mut random);
            let [up, down] = column(state);
            let expected = from_column([a * up + b * down, c * up + d * down]);
            assert!(gate.apply(state).deviation(&expected) < 1e-12);
        }
    }
    // ANCHOR_END: test

    #[test]
    fn a_product_of_gates_is_one_after_the_other() {
        let mut random = Random::new(141);
        for _ in 0..50 {
            let [a, b] = [0, 1].map(|_| {
                Gate::turn(random.normal3() * 2.0).with_phase(random.normal())
            });
            let state = state(&mut random);
            let both = (b * a).apply(state);
            assert!(both.deviation(&b.apply(a.apply(state))) < 1e-12);
            assert!((a.inverse() * a).apply(state).deviation(&state) < 1e-12);
        }
    }

    #[test]
    fn three_angles_are_enough() {
        let mut random = Random::new(142);
        let quarter = Gate::turn(Vector3::E1 * FRAC_PI_2);
        let about = |angle| Gate::turn(Vector3::E3 * angle);
        let some = (0..200).map(|_| Gate::turn(random.normal3() * 2.0));
        let special = [
            Gate::x(),
            Gate::z(),
            Gate::h(),
            Gate::t(),
            Gate::turn(Vector3::E2),
        ];
        for gate in some.chain(special) {
            let [a, b, c] = gate.angles();
            let built = about(c) * quarter * about(b) * quarter * about(a);
            let rest = built.turn * gate.turn.inverse();
            assert!(rest.log().area() < 1e-7, "{gate:?}");
        }
    }

    #[test]
    fn two_qubits_become_entangled() {
        let mut register = Register::new(2);
        register.apply(Gate::h(), &[], 0);
        assert!(register.arrow(0).deviation(&Vector3::E1) < 1e-12);
        register.apply(Gate::x(), &[0], 1);
        for bits in 0..4 {
            let expected = if bits == 0 || bits == 3 {
                0.5_f64.sqrt()
            } else {
                0.0
            };
            let amplitude = register.amplitude(bits);
            assert!(amplitude.deviation(&Even2::from(expected)) < 1e-12);
        }
        assert!(register.arrow(0).length() < 1e-12);
        // Both always give the same answer.
        let mut random = Random::new(143);
        let mut ones = 0;
        for _ in 0..1000 {
            let mut copy = register.clone();
            let first = copy.measure(0, &mut random);
            assert_eq!(copy.measure(1, &mut random), first);
            ones += u32::from(first);
        }
        assert!((450..550).contains(&ones));
    }

    #[test]
    #[should_panic(expected = "cannot control itself")]
    fn a_gate_needs_other_qubits_as_controls() {
        Register::new(2).apply(Gate::x(), &[0, 1], 1);
    }

    #[test]
    #[should_panic(expected = "no such qubit")]
    fn a_gate_needs_an_existing_qubit() {
        Register::new(2).apply(Gate::x(), &[], 2);
    }
}
