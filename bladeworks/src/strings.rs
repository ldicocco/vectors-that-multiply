//! Rows of bits that multiply: Pauli strings (Volume 4, Chapter 15).

use std::error::Error;
use std::fmt;
use std::ops::{Mul, Neg};
use std::str::FromStr;

use crate::blade::Blade;
use crate::plane::Even2;
use crate::random::Random;

// ANCHOR: string
/// One of I, X, Y, Z for each of up to 128 qubits, with a factor 1, i, -1 or -i.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PauliString {
    /// Where there is an X or a Y.
    x: u128,
    /// Where there is a Z or a Y.
    z: u128,
    /// The power of `i` in front of the X's, which are followed by the Z's.
    power: u8,
}

impl Mul for PauliString {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        // Each Z of the left factor that has to pass an X of the right one changes the
        // sign.
        Self {
            x: self.x ^ rhs.x,
            z: self.z ^ rhs.z,
            power: (self.power + rhs.power + 2 * parity(self.z & rhs.x)) % 4,
        }
    }
}

impl PauliString {
    /// Is `self * other` the same as `other * self`? Otherwise the sign is different.
    pub fn commutes_with(self, other: Self) -> bool {
        parity(self.x & other.z) == parity(self.z & other.x)
    }
}

/// 1 for an odd number of ones, and 0 for an even one.
fn parity(row: u128) -> u8 {
    u8::from(row.count_ones() % 2 == 1)
}
// ANCHOR_END: string

impl PauliString {
    /// X for one qubit, and nothing for the others.
    pub fn x(qubit: u32) -> Self {
        Self {
            x: 1 << qubit,
            ..Self::default()
        }
    }

    /// Z for one qubit, and nothing for the others.
    pub fn z(qubit: u32) -> Self {
        Self {
            z: 1 << qubit,
            ..Self::default()
        }
    }

    /// Y for one qubit, which is `i X Z`.
    pub fn y(qubit: u32) -> Self {
        Self {
            x: 1 << qubit,
            z: 1 << qubit,
            power: 1,
        }
    }

    /// For how many qubits is there something else than I?
    pub fn weight(self) -> u32 {
        (self.x | self.z).count_ones()
    }

    /// Is it I for all qubits, whatever the factor in front?
    pub fn is_identity(self) -> bool {
        self.x | self.z == 0
    }

    /// The power of `i` in front of the letters.
    fn factor(self) -> u8 {
        // Every Y has used one of them.
        let letters = (self.x & self.z).count_ones() as u8;
        (self.power + 3 * (letters % 4)) % 4
    }

    // ANCHOR: apply
    /// What the string does to a list of amplitudes, one for each row of bits.
    ///
    /// # Panics
    ///
    /// If the string has letters for qubits that the list does not have.
    pub fn apply(self, amplitudes: &[Even2]) -> Vec<Even2> {
        let qubits = amplitudes.len().checked_ilog2().unwrap_or(0);
        assert!((self.x | self.z) >> qubits == 0, "more letters than qubits");
        let factors = [0.0, 0.5, 1.0, 1.5].map(|half_turns| {
            Even2::from_polar(1.0, half_turns * std::f64::consts::PI)
        });
        (0..amplitudes.len())
            .map(|to| {
                let from = to ^ self.x as usize;
                let power = (self.power + 2 * parity(self.z & from as u128)) % 4;
                factors[usize::from(power)] * amplitudes[from]
            })
            .collect()
    }
    // ANCHOR_END: apply
}

/// The same string with the opposite sign.
impl Neg for PauliString {
    type Output = Self;

    fn neg(self) -> Self {
        let power = (self.power + 2) % 4;
        Self { power, ..self }
    }
}

/// Why a text is not a [`PauliString`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseStringError {
    /// It contains something else than I, X, Y and Z.
    UnknownLetter(char),
    /// It has more than 128 letters.
    TooLong,
}

impl fmt::Display for ParseStringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownLetter(letter) => write!(f, "{letter:?} is not I, X, Y or Z"),
            Self::TooLong => f.write_str("more than 128 letters"),
        }
    }
}

impl Error for ParseStringError {}

/// A string such as `XZZXI`, with the letter of qubit 0 first, and perhaps with `-`,
/// `i` or `-i` in front.
impl FromStr for PauliString {
    type Err = ParseStringError;

    fn from_str(text: &str) -> Result<Self, ParseStringError> {
        let (sign, rest) = match text.strip_prefix('-') {
            Some(rest) => (2, rest),
            None => (0, text),
        };
        let (power, letters) = match rest.strip_prefix('i') {
            Some(letters) => (sign + 1, letters),
            None => (sign, rest),
        };
        let start = Self {
            power,
            ..Self::default()
        };
        (0..)
            .zip(letters.chars())
            .try_fold(start, |string, (qubit, letter)| {
                if qubit >= u128::BITS {
                    return Err(ParseStringError::TooLong);
                }
                Ok(string
                    * match letter {
                        'I' => Self::default(),
                        'X' => Self::x(qubit),
                        'Y' => Self::y(qubit),
                        'Z' => Self::z(qubit),
                        other => return Err(ParseStringError::UnknownLetter(other)),
                    })
            })
    }
}

/// The letters up to the last one that is not I, or more if the width of the format
/// says so.
impl fmt::Display for PauliString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(["", "i", "-", "-i"][usize::from(self.factor())])?;
        let last = (u128::BITS - (self.x | self.z).leading_zeros()).max(1);
        let width = f.width().and_then(|width| u32::try_from(width).ok());
        let count = width.unwrap_or(last).clamp(last, u128::BITS);
        (0..count).try_for_each(|qubit| {
            let bit = |row: u128| (row >> qubit) as usize & 1;
            f.write_str(["I", "X", "Z", "Y"][bit(self.x) + 2 * bit(self.z)])
        })
    }
}

// ANCHOR: electrons
/// A basis blade, as a string on half as many qubits: the transformation of Jordan and
/// Wigner.
impl From<Blade> for PauliString {
    fn from(blade: Blade) -> Self {
        // The vectors 2j and 2j + 1 become X and Y for the qubit j, after a row of Z's.
        let vector = |index: u32| {
            let qubit = index / 2;
            let before = Self {
                z: (1 << qubit) - 1,
                ..Self::default()
            };
            before
                * if index % 2 == 0 {
                    Self::x(qubit)
                } else {
                    Self::y(qubit)
                }
        };
        blade.factors().map(vector).fold(Self::default(), Self::mul)
    }
}
// ANCHOR_END: electrons

// ANCHOR: gates
impl PauliString {
    /// What becomes of the string if H acts on a qubit: X and Z are exchanged.
    pub fn after_h(self, qubit: u32) -> Self {
        let swap = (self.x ^ self.z) & 1 << qubit;
        // Y becomes Z X = -X Z.
        let is_y = (self.x & self.z) >> qubit & 1 == 1;
        Self {
            x: self.x ^ swap,
            z: self.z ^ swap,
            power: (self.power + 2 * u8::from(is_y)) % 4,
        }
    }

    /// What becomes of the string if a controlled X acts on two qubits.
    pub fn after_cx(self, control: u32, target: u32) -> Self {
        // An X of the control spreads to the target, and a Z of the target to the
        // control.
        Self {
            x: self.x ^ (self.x >> control & 1) << target,
            z: self.z ^ (self.z >> target & 1) << control,
            ..self
        }
    }
}
// ANCHOR_END: gates

// ANCHOR: stabilizer
/// A state of several qubits, given by strings that do not change it.
#[derive(Clone, Debug)]
pub struct Stabilized {
    /// One string for each qubit. They commute, and none is a product of the others.
    pub strings: Vec<PauliString>,
}

impl Stabilized {
    /// All qubits are 0: every Z leaves the state as it is.
    pub fn zeros(qubits: u32) -> Self {
        let strings = (0..qubits).map(PauliString::z).collect();
        Self { strings }
    }

    /// Applies H to a qubit.
    pub fn h(&mut self, qubit: u32) {
        for string in &mut self.strings {
            *string = string.after_h(qubit);
        }
    }

    /// Applies a controlled X.
    pub fn cx(&mut self, control: u32, target: u32) {
        for string in &mut self.strings {
            *string = string.after_cx(control, target);
        }
    }

    /// Asks whether a string has the value 1 (`false`) or -1 (`true`).
    pub fn measure(&mut self, question: PauliString, random: &mut Random) -> bool {
        let differs = |string: &PauliString| !string.commutes_with(question);
        let Some(place) = self.strings.iter().position(differs) else {
            // Nothing is open. The answer is in the product of some of the strings.
            return self.sign_of(question);
        };
        // The answer is random, and it replaces a string that does not fit with it.
        let answer = random.between(0.0, 1.0) < 0.5;
        let old = self.strings[place];
        for string in &mut self.strings {
            if !string.commutes_with(question) {
                *string = *string * old;
            }
        }
        self.strings[place] = if answer { -question } else { question };
        answer
    }
}
// ANCHOR_END: stabilizer

impl Stabilized {
    /// The sign of a string that commutes with all the others: they contain it as a
    /// product.
    fn sign_of(&self, question: PauliString) -> bool {
        let mut rest = question;
        let mut strings = self.strings.clone();
        // Remove one letter after the other, with a string that begins with it.
        while let Some(next) = strings.pop() {
            if next.is_identity() {
                continue;
            }
            let lead = |string: PauliString| {
                if next.x != 0 {
                    string.x >> next.x.trailing_zeros() & 1 == 1
                } else {
                    string.z >> next.z.trailing_zeros() & 1 == 1
                }
            };
            for string in strings.iter_mut().chain([&mut rest]) {
                if lead(*string) {
                    *string = *string * next;
                }
            }
        }
        rest.factor() == 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approx::Approx;
    use crate::qubit::{Gate, Register};
    use crate::spinor::{column, from_column};

    fn any(random: &mut Random, qubits: u32) -> PauliString {
        let letters = [PauliString::x, PauliString::y, PauliString::z];
        (0..qubits).fold(PauliString::default(), |string, qubit| {
            match letters.get(random.between(0.0, 4.0) as usize) {
                Some(letter) => string * letter(qubit),
                None => string,
            }
        })
    }

    #[test]
    fn letters_multiply_as_in_the_books() {
        let parse = |text: &str| text.parse::<PauliString>().expect("only I, X, Y, Z");
        let (x, y, z) = (parse("X"), parse("Y"), parse("Z"));
        assert_eq!((x * y).to_string(), "iZ");
        assert_eq!((y * z).to_string(), "iX");
        assert_eq!((z * x).to_string(), "iY");
        assert_eq!((x * z).to_string(), "-iY");
        for square in [x * x, y * y, z * z] {
            assert_eq!(square, PauliString::default());
        }
        assert_eq!((-parse("XZZXI")).to_string(), "-XZZX");
        assert_eq!(format!("{:5}", parse("XZZXI")), "XZZXI");
        assert_eq!(format!("{:2}", parse("XZZXI")), "XZZX");
        for text in ["XZ", "-XZ", "iXYZ", "-iIY"] {
            assert_eq!(parse(text).to_string(), text);
        }
        let error = |text: &str| text.parse::<PauliString>().err();
        assert_eq!(error("XQ"), Some(ParseStringError::UnknownLetter('Q')));
        assert_eq!(error(&"X".repeat(128)), None);
        assert_eq!(error(&"X".repeat(129)), Some(ParseStringError::TooLong));
    }

    #[test]
    #[should_panic(expected = "more letters than qubits")]
    fn a_string_does_not_act_on_missing_qubits() {
        PauliString::z(2).apply(&[Even2::ONE; 4]);
    }

    #[test]
    fn strings_multiply_like_what_they_do() {
        let mut random = Random::new(150);
        for _ in 0..50 {
            let (a, b) = (any(&mut random, 4), any(&mut random, 4));
            let state: Vec<Even2> = (0..16)
                .map(|_| Even2::new(random.normal(), random.normal()))
                .collect();
            let product = (a * b).apply(&state);
            let one_by_one = a.apply(&b.apply(&state));
            for (p, q) in product.iter().zip(one_by_one) {
                assert!(p.deviation(&q) < 1e-12);
            }
            let sign = if a.commutes_with(b) { b * a } else { -(b * a) };
            assert_eq!(a * b, sign);
        }
        // The letters are the gates of Chapter 14.
        let state = [Even2::new(0.3, -0.2), Even2::new(0.5, 0.7)];
        for (letter, gate) in [("X", Gate::x()), ("Z", Gate::z())] {
            let string: PauliString = letter.parse().expect("a letter");
            let found = from_column([string.apply(&state)[0], string.apply(&state)[1]]);
            assert!(found.deviation(&gate.apply(from_column(state))) < 1e-12);
        }
        assert_eq!(column(from_column(state)), state);
    }

    // ANCHOR: test
    #[test]
    fn blades_and_strings_have_the_same_products() {
        // Twelve vectors that square to 1, or six qubits: all signs must be the same.
        let mut random = Random::new(151);
        for _ in 0..1000 {
            let mut blade = || Blade::from_bits(random.between(0.0, 4096.0) as u32);
            let (a, b) = (blade(), blade());
            let product = PauliString::from(a) * PauliString::from(b);
            let expected = PauliString::from(a.symmetric_difference(b));
            let sign = a.order_sign(b);
            assert_eq!(product, if sign == 1 { expected } else { -expected });
        }
    }
    // ANCHOR_END: test

    #[test]
    fn strings_follow_the_gates() {
        let mut random = Random::new(152);
        let qubits = 4;
        for _ in 0..50 {
            // The same random circuit, with amplitudes and with strings.
            let mut register = Register::new(qubits);
            let mut stabilized = Stabilized::zeros(qubits);
            for _ in 0..20 {
                let mut pick = |n: u32| random.between(0.0, f64::from(n)) as u32;
                let (a, b) = (pick(qubits), pick(qubits));
                if a == b {
                    register.apply(Gate::h(), &[], a);
                    stabilized.h(a);
                } else {
                    register.apply(Gate::x(), &[a], b);
                    stabilized.cx(a, b);
                }
            }
            let state: Vec<Even2> = (0..1 << qubits)
                .map(|bits| register.amplitude(bits))
                .collect();
            for string in &stabilized.strings {
                for (p, q) in string.apply(&state).iter().zip(&state) {
                    assert!(p.deviation(q) < 1e-9, "{string}");
                }
            }
            // A product of some strings has the value 1, and its opposite the value -1.
            let product = stabilized.strings.iter().step_by(2);
            let product = product.fold(PauliString::default(), |a, &b| a * b);
            assert!(!stabilized.measure(product, &mut random));
            assert!(stabilized.measure(-product, &mut random));
        }
    }

    #[test]
    fn an_answer_is_repeated() {
        let mut random = Random::new(153);
        let mut state = Stabilized::zeros(5);
        for _ in 0..200 {
            let question = any(&mut random, 5);
            if !question.is_identity() {
                let answer = state.measure(question, &mut random);
                assert_eq!(state.measure(question, &mut random), answer);
                assert_eq!(state.measure(-question, &mut random), !answer);
            }
        }
    }
}
