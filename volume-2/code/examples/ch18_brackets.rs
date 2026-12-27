// harness: run
//! The bracket of a spinning body, which has no positions and momenta.
//!
//! Run with: `cargo run --example ch18_brackets`

use bladeworks::mechanics::Inertia;
use bladeworks::phase::body_bracket;
use bladeworks::random::Random;
use bladeworks::space::Bivector3;
use bladeworks::{Dual, Real};

// ANCHOR: quantities
/// A function of the angular momentum in the frame of the body.
type Quantity = fn([Dual; 3]) -> Dual;

const INERTIA: Inertia = Inertia {
    yz: 1.0,
    zx: 2.0,
    xy: 3.0,
};

const QUANTITIES: [(&str, Quantity); 5] = [
    ("M23", |[a, _, _]| a),
    ("M31", |[_, b, _]| b),
    ("M12", |[_, _, c]| c),
    ("|M|²", |[a, b, c]| a * a + b * b + c * c),
    ("H", |[a, b, c]| {
        let part = |m: Dual, moment: f64| m * m * Dual::from(0.5 / moment);
        part(a, INERTIA.yz) + part(b, INERTIA.zx) + part(c, INERTIA.xy)
    }),
];
// ANCHOR_END: quantities

fn main() {
    // ANCHOR: table
    // Rounding before adding 0.0 removes the sign of a tiny negative number.
    let round = |x: f64| (x * 1e6).round() / 1e6 + 0.0;
    let m = Bivector3::new(0.5, 2.0, 1.0);
    println!("M = {m:.2}\n");
    println!(
        "{{f, g}}{}",
        QUANTITIES.map(|(name, _)| format!("{name:>7}")).concat()
    );
    for (name, f) in QUANTITIES {
        let row =
            QUANTITIES.map(|(_, g)| format!("{:7.2}", round(body_bracket(f, g, m))));
        println!("{name:<6}{}", row.concat());
    }
    println!("\nΩ × M = {:.2}", INERTIA.rate(m).commutator(m));
    // ANCHOR_END: table

    // ANCHOR: casimir
    let size: Quantity = |[a, b, c]| a * a + b * b + c * c;
    let other: Quantity =
        |[a, b, c]| (a * b).sin() + c.exp() / (b * b + Dual::from(1.0));
    let mut random = Random::new(18);
    let largest = (0..1_000)
        .map(|_| body_bracket(size, other, random.vector3().plane() / 5.0).abs())
        .fold(0.0, f64::max);
    println!(
        "bracket of |M|² with an arbitrary function: {:.6}",
        round(largest)
    );
    // ANCHOR_END: casimir
}
