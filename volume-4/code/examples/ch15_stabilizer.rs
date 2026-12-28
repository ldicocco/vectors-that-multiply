// harness: run
//! Five qubits protect one, and a hundred qubits fit into a few kilobytes.
//!
//! Run with: `cargo run --example ch15_stabilizer`

use std::collections::HashMap;

use bladeworks::random::Random;
use bladeworks::strings::{PauliString, Stabilized};

/// Which of the four questions have changed their answer? One bit for each.
type Pattern = [bool; 4];

// ANCHOR: code
/// The strings that leave the protected states alone.
const CODE: [&str; 4] = ["XZZXI", "IXZZX", "XIXZZ", "ZXIXZ"];

/// What an error does to the answers of the four questions.
fn pattern(code: &[PauliString; 4], error: PauliString) -> Pattern {
    code.map(|string| !string.commutes_with(error))
}

/// All errors that hit a single qubit.
fn single_errors() -> impl Iterator<Item = PauliString> {
    let letters = [PauliString::x, PauliString::y, PauliString::z];
    (0..5).flat_map(move |qubit| letters.map(|letter| letter(qubit)))
}
// ANCHOR_END: code

fn main() -> Result<(), &'static str> {
    let parsed = CODE.map(|text| text.parse::<PauliString>());
    let [Ok(a), Ok(b), Ok(c), Ok(d)] = parsed else {
        return Err("only I, X, Y and Z are letters");
    };
    let code = [a, b, c, d];
    // ANCHOR: table
    // For each pattern the error that explains it.
    let mut repairs = HashMap::from([([false; 4], PauliString::default())]);
    println!("error   changed answers");
    for error in single_errors() {
        let pattern = pattern(&code, error);
        println!(
            "{error:5}   {}",
            pattern.map(|bit| if bit { "1" } else { "0" }).concat()
        );
        repairs.insert(pattern, error);
    }
    println!("different patterns: {} of 16", repairs.len());
    // ANCHOR_END: table

    // ANCHOR: noise
    // Every qubit is hit with a certain probability, by one of the three errors.
    let mut random = Random::new(15);
    println!("\nerror of a qubit   error of five, after repair");
    for percent in [20.0, 10.0, 3.0, 1.0] {
        let runs = 400_000;
        let failures = (0..runs)
            .filter(|_| {
                let letters = [PauliString::x, PauliString::y, PauliString::z];
                let error = (0..5).fold(PauliString::default(), |error, qubit| {
                    let is_hit = random.between(0.0, 100.0) < percent;
                    let letter = letters[random.between(0.0, 3.0) as usize];
                    if is_hit { error * letter(qubit) } else { error }
                });
                let rest = error * repairs[&pattern(&code, error)];
                // Harmless is only what the code itself contains.
                !is_product(&code, rest)
            })
            .count();
        println!(
            "{percent:14.0}%   {:21.2}%",
            100.0 * failures as f64 / f64::from(runs)
        );
    }
    // ANCHOR_END: noise

    // ANCHOR: hundred
    // A hundred qubits, all entangled with the first one.
    let mut state = Stabilized::zeros(100);
    state.h(0);
    for qubit in 1..100 {
        state.cx(0, qubit);
    }
    let bytes = state.strings.len() * size_of::<PauliString>();
    println!("\n100 qubits in {bytes} bytes");
    for run in 1..=3 {
        let mut copy = state.clone();
        let mut ask = |qubit| copy.measure(PauliString::z(qubit), &mut random);
        let ones = (0..100).filter(|&qubit| ask(qubit)).count();
        println!("run {run}: {ones} of them say 1");
    }
    // ANCHOR_END: hundred
    Ok(())
}

/// Is the string a product of some of the four, up to the sign?
fn is_product(code: &[PauliString; 4], string: PauliString) -> bool {
    (0..16_u32).any(|choice| {
        let chosen = (0..4).filter(|i| choice >> i & 1 == 1).map(|i| code[i]);
        chosen
            .fold(string, |rest, factor| rest * factor)
            .is_identity()
    })
}
