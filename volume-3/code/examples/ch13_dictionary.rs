// harness: run
//! Columns of complex numbers and even elements: the same calculations twice.
//!
//! Run with: `cargo run --example ch13_dictionary`

use bladeworks::Approx;
use bladeworks::plane::Even2;
use bladeworks::random::Random;
use bladeworks::space::{Bivector3, Even3, Vector3};
use bladeworks::spinor::{amplitude, column, spin};

// ANCHOR: matrices
/// Two complex numbers, as in the books on quantum mechanics.
type Column = [Even2; 2];

/// What the three matrices of Pauli do with a column.
const PAULI: [fn(Column) -> Column; 3] = [
    |[up, down]| [down, up],
    |[up, down]| [down * -I, up * I],
    |[up, down]| [up, -down],
];

/// The unit imaginary.
const I: Even2 = Even2::new(0.0, 1.0);

/// The number `⟨a|b⟩`: rows times columns, with the conjugate of the first.
fn bracket(a: Column, b: Column) -> Even2 {
    a[0].reverse() * b[0] + a[1].reverse() * b[1]
}
// ANCHOR_END: matrices

fn close(a: Column, b: Column) -> bool {
    a[0].is_close(&b[0]) && a[1].is_close(&b[1])
}

fn state(random: &mut Random) -> Even3 {
    Even3 {
        scalar: random.between(-1.0, 1.0),
        bivector: random.vector3().plane() * 0.1,
    }
}

// ANCHOR: compare
/// The lines of the dictionary, each with the question whether it holds for two states.
fn dictionary(psi: Even3, phi: Even3) -> [(&'static str, bool); 7] {
    let (e1, e2, e3) = (Vector3::E1, Vector3::E2, Vector3::E3);
    let on_columns = PAULI.map(|matrix| matrix(column(psi)));
    let on_states = [e1, e2, e3].map(|e| column(e * psi * e3));
    let [x, y, z] = std::array::from_fn(|k| close(on_columns[k], on_states[k]));
    // The mean values of the three measurements, from columns.
    let means = on_columns.map(|image| bracket(column(psi), image).scalar);
    let density = bracket(column(psi), column(psi)).scalar;
    [
        ("matrix 1 times column    e1 ψ e3", x),
        ("matrix 2 times column    e2 ψ e3", y),
        ("matrix 3 times column    e3 ψ e3", z),
        ("i times column           ψ e12", {
            close(column(psi).map(|z| z * I), column(psi * Bivector3::E12))
        }),
        (
            "⟨ψ|ψ⟩                    ψ ψ̃",
            density.is_close(&(psi * psi.reverse()).scalar),
        ),
        (
            "three mean values        ψ e3 ψ̃",
            Vector3::from(means).is_close(&spin(psi)),
        ),
        (
            "⟨φ|ψ⟩                    numbers and e12 in φ̃ ψ",
            { bracket(column(phi), column(psi)).is_close(&amplitude(phi, psi)) },
        ),
    ]
}
// ANCHOR_END: compare

fn main() {
    let mut random = Random::new(13);
    let mut counts = [("", 0); 7];
    for _ in 0..1000 {
        let lines = dictionary(state(&mut random), state(&mut random));
        for (count, (name, holds)) in counts.iter_mut().zip(lines) {
            *count = (name, count.1 + u32::from(holds));
        }
    }
    println!("of 1000   columns                  even elements");
    for (name, count) in counts {
        println!("{count:7}   {name}");
    }
}
