// harness: run
//! The vibrations of carbon dioxide and of water, from models with springs.
//!
//! Run with: `cargo run --example ch14_molecule`

use bladeworks::modes::{Mode, modes};
use bladeworks::{Dual, Real};
use std::f64::consts::TAU;

// ANCHOR: units
/// Masses in atomic units, lengths in 1e-10 m, stiffness in newtons per meter.
const CARBON: f64 = 12.0;
const OXYGEN: f64 = 15.995;
const HYDROGEN: f64 = 1.008;

/// The frequency of a mode in the unit of spectroscopy: waves per centimeter.
fn wave_number(square: f64) -> f64 {
    let kilogram = 1.660_539e-27;
    let light = 2.997_924_58e10;
    // A translation has the frequency zero. Rounding may leave a tiny negative number.
    (square.max(0.0) / kilogram).sqrt() / (TAU * light)
}
// ANCHOR_END: units

// ANCHOR: dioxide
/// Three atoms on a line, joined by two equal springs.
fn dioxide<T: Real>(stiffness: f64, [a, b, c]: [T; 3]) -> T {
    let spring = |distance: T| {
        let stretch = distance - T::from(1.16);
        T::from(0.5 * stiffness) * stretch * stretch
    };
    spring(b - a) + spring(c - b)
}
// ANCHOR_END: dioxide

// ANCHOR: water
/// Three atoms in a plane: springs for the two bonds, and one for the angle between
/// them.
///
/// The coordinates are those of the oxygen atom and of both hydrogen atoms.
fn water<T: Real>([bond, bend]: [f64; 2], x: [T; 6]) -> T {
    let [ox, oy, ax, ay, bx, by] = x;
    let half = T::from(0.5);
    let (a, b) = ([ax - ox, ay - oy], [bx - ox, by - oy]);
    let dot = |a: [T; 2], b: [T; 2]| a[0] * b[0] + a[1] * b[1];
    let [r, s] = [a, b].map(|v| dot(v, v).sqrt());
    let stretches = [r, s].map(|r| r - T::from(LENGTH));
    // Near rest, the cosine changes by the sine times the change of the angle.
    let angle = (dot(a, b) / (r * s) - T::from(ANGLE.cos())) / T::from(ANGLE.sin());
    let bonds = dot(stretches, stretches) * half * T::from(bond);
    bonds + angle * angle * half * T::from(bend * LENGTH * LENGTH)
}

const LENGTH: f64 = 0.9572;
/// 104.5 degrees.
const ANGLE: f64 = 104.5 * std::f64::consts::PI / 180.0;
// ANCHOR_END: water

fn main() {
    // ANCHOR: line
    let rest = [-1.16, 0.0, 1.16];
    let masses = [OXYGEN, CARBON, OXYGEN];
    // The slower vibration fixes the stiffness: 1333 waves per centimeter.
    let soft = modes(masses, |x: [Dual<Dual>; 3]| dioxide(1.0, x), rest);
    let stiffness = (1333.0 / wave_number(soft[1].square)).powi(2);
    println!("carbon dioxide, stiffness {stiffness:.0} N/m");
    for mode in modes(masses, |x| dioxide(stiffness, x), rest) {
        println!("{:6.0}   {}", wave_number(mode.square), pattern(mode));
    }
    // ANCHOR_END: line

    // ANCHOR: plane
    let (across, along) = (ANGLE / 2.0).sin_cos();
    let rest = [
        [0.0, 0.0],
        [-LENGTH * across, -LENGTH * along],
        [LENGTH * across, -LENGTH * along],
    ];
    let rest: [f64; 6] = std::array::from_fn(|i| rest[i / 2][i % 2]);
    let masses = [OXYGEN, OXYGEN, HYDROGEN, HYDROGEN, HYDROGEN, HYDROGEN];
    println!("\nwater");
    for mode in modes(masses, |x| water([776.0, 69.0], x), rest) {
        println!("{:6.0}   {}", wave_number(mode.square), pattern(mode));
    }
    // ANCHOR_END: plane
}

/// The shape of a mode, with the largest component 1.
fn pattern<const N: usize>(mode: Mode<N>) -> String {
    if wave_number(mode.square) < 1.0 {
        return String::from("moves or turns as a whole");
    }
    let size = mode.shape.iter().fold(0.0_f64, |size, x| size.max(x.abs()));
    // The sign of a shape is arbitrary: let the first large component be positive.
    let first = mode.shape.iter().find(|x| x.abs() > size / 2.0);
    let factor = first.map_or(1.0, |x| x.signum() / size);
    let numbers = mode.shape.map(|x| {
        // Rounding before adding 0.0 removes the sign of a tiny negative number.
        format!("{:5.2}", (x * factor * 100.0).round() / 100.0 + 0.0)
    });
    numbers.join(" ")
}
