// harness: run
//! Poisson brackets in the phase space of a particle in space.
//!
//! Run with: `cargo run --example ch16_brackets`

use bladeworks::phase::PhaseSpace;
use bladeworks::{Dual, Multivector, Real, algebra};

// ANCHOR: space
algebra! {
    /// Three positions and their momenta, all perpendicular.
    Phase6: [q1 = 1, q2 = 1, q3 = 1, p1 = 1, p2 = 1, p3 = 1]
}

/// A quantity: a function of the state.
type Quantity = fn([Dual; 6]) -> Dual;

const QUANTITIES: [(&str, Quantity); 6] = [
    ("q1", |[q, ..]| q),
    ("p1", |[_, _, _, p, _, _]| p),
    ("L23", |[_, y, z, _, v, w]| y * w - z * v),
    ("L31", |[x, _, z, u, _, w]| z * u - x * w),
    ("L12", |[x, y, _, u, v, _]| x * v - y * u),
    ("H", |[x, y, z, u, v, w]| {
        let half = Dual::from(0.5);
        half * (u * u + v * v + w * w)
            - Dual::from(1.0) / (x * x + y * y + z * z).sqrt()
    }),
];
// ANCHOR_END: space

fn main() -> Result<(), &'static str> {
    // ANCHOR: table
    let axes = std::array::from_fn(|i| Multivector::<Phase6>::basis(i as u32));
    let space = PhaseSpace::<_, 6>::new(axes).ok_or("not a basis")?;
    let state = [2.0, 1.0, 3.0, -0.5, 0.3, 0.7];
    let at = space.state(state);

    let values = QUANTITIES.map(|(name, f)| {
        let value = f(state.map(Dual::from)).value;
        format!("{name} = {value:.2}")
    });
    println!("{}\n", values.join(", "));
    println!(
        "{{f, g}}{}",
        QUANTITIES.map(|(name, _)| format!("{name:>7}")).concat()
    );
    for (name, f) in QUANTITIES {
        let row = QUANTITIES.map(|(_, g)| {
            // Rounding before adding 0.0 removes the sign of a tiny negative number.
            let bracket = (space.bracket(f, g, at) * 1e6).round() / 1e6 + 0.0;
            format!("{bracket:7.2}")
        });
        println!("{name:<6}{}", row.concat());
    }
    // ANCHOR_END: table
    Ok(())
}
