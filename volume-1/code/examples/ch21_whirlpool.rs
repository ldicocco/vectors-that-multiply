// harness: run
//! Fields that flow in circles, and what a small floating wheel does in them.
//!
//! Run with: `cargo run --example ch21_whirlpool`

use std::f64::consts::TAU;

use bladeworks::algebra::G2;
use bladeworks::calculus::vector_derivative;
use bladeworks::{Blade, Dual, Multivector};

type M = Multivector<G2>;
type D = Multivector<G2, Dual>;
type Field = fn(D) -> D;

// ANCHOR: fields
/// A turning disk: every point moves at the rate of 1 radian per second.
fn disk(x: D) -> D {
    x * D::unit_volume()
}

/// A whirlpool: the same directions, but the speed falls off as `1/r`.
fn whirlpool(x: D) -> D {
    x * D::unit_volume() * (Dual::from(1.0) / x.norm_squared())
}

/// A river that flows straight, faster toward the far bank.
fn river(x: D) -> D {
    D::basis(0) * x[Blade::vector(1)]
}

/// A spring in the middle, from which water runs in all directions.
fn spring(x: D) -> D {
    x * (Dual::from(1.0) / x.norm_squared())
}
// ANCHOR_END: fields

fn main() {
    // ANCHOR: derivative
    let fields: [(&str, Field); 4] = [
        ("disk", disk),
        ("whirlpool", whirlpool),
        ("river", river),
        ("spring", spring),
    ];
    let place = M::basis(0) * 2.0 + M::basis(1);
    println!("∇F at the point {place}");
    for (name, field) in fields {
        println!("{name:<10} {:.3}", vector_derivative(field, place));
    }
    // ANCHOR_END: derivative

    // ANCHOR: circulation
    // How much of the flow goes along a circle, summed over small steps.
    let circulation = |field: Field, center: M| {
        let steps = 1000_u32;
        let point = |i: u32| {
            let angle = TAU * f64::from(i) / f64::from(steps);
            center + M::basis(0) * angle.cos() + M::basis(1) * angle.sin()
        };
        let part = |i| {
            let (from, to) = (point(i), point(i + 1));
            let middle = (from + to) * 0.5;
            let value: D = middle.terms().map(|(b, x)| (b, x.into())).collect();
            let flow: M = field(value).terms().map(|(b, x)| (b, x.value)).collect();
            flow.scalar_product(to - from)
        };
        // In units of 2π, rounded; adding 0 turns a -0 into a 0.
        let sum = (0..steps).map(part).sum::<f64>() / TAU;
        (sum * 1000.0).round() / 1000.0 + 0.0
    };
    println!("\ncirculation / 2π   around the center   beside it");
    for (name, field) in fields {
        let [here, there] =
            [M::zero(), M::basis(0) * 3.0].map(|center| circulation(field, center));
        println!("{name:<10}         {here:6.3}              {there:6.3}");
    }
    // ANCHOR_END: circulation
}
