// harness: run
//! The force between two charges, read off from the field halfway between them.
//!
//! Run with: `cargo run --example ch17_force`

use bladeworks::fields::{Field, Source, static_field};
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, event, time_and_place};
use std::f64::consts::{PI, TAU};

// ANCHOR: flow
/// The momentum that crosses a unit area in the direction `n` in a unit of time.
fn momentum_flow(field: Field, n: Vector3) -> Vector3 {
    let field = Spacetime::from(field);
    // The map `T(a) = ½ F a F̃`.
    let flow = field * event(0.0, n) * field.reverse() * 0.5;
    -time_and_place(flow).1
}
// ANCHOR_END: flow

// ANCHOR: surfaces
/// All momentum that leaves a ball through its surface.
fn out_of_ball(sources: &[Source], center: Vector3, radius: f64) -> Vector3 {
    let (rows, columns) = (90, 180);
    let mut total = Vector3::default();
    for row in 0..rows {
        let (sin, cos) = (PI * (f64::from(row) + 0.5) / f64::from(rows)).sin_cos();
        let area =
            PI / f64::from(rows) * TAU / f64::from(columns) * sin * radius * radius;
        for column in 0..columns {
            let (s, c) = (TAU * f64::from(column) / f64::from(columns)).sin_cos();
            let n = Vector3::new(sin * c, sin * s, cos);
            let field = static_field(sources, center + n * radius);
            total += momentum_flow(field, n) * area;
        }
    }
    total
}

/// The momentum that crosses the plane `x = 0`, by rings around the axis.
fn through_plane(sources: &[Source]) -> Vector3 {
    let rings = (0..20_000).map(|k| (f64::from(k) + 0.5) * 0.02);
    rings.fold(Vector3::default(), |total, r| {
        let field = static_field(sources, Vector3::E2 * r);
        // Around the ring, only the component along the axis does not cancel.
        let along = momentum_flow(field, Vector3::E1).dot(Vector3::E1);
        total + Vector3::E1 * (along * TAU * r * 0.02)
    })
}
// ANCHOR_END: surfaces

fn main() {
    // ANCHOR: charges
    // Two charges at the distance 2. The right one is 1, the left one -1 or 1.
    let (right, middle, above) = (Vector3::E1, Vector3::default(), Vector3::E2 * 2.0);
    let pairs =
        [-1.0, 1.0].map(|q| [Source::charge(1.0, right), Source::charge(q, -right)]);
    let show = |name: &str, force: &dyn Fn(&[Source]) -> f64| {
        let [a, b] = [0, 1].map(|k| (force(&pairs[k]) * 1e4).round() / 1e4 + 0.0);
        println!("{name:27} {a:7.4} {b:7.4}");
    };
    println!("                             unlike    like");
    show("law of Coulomb", &|pair| {
        pair[1].strength.scalar() / (4.0 * PI * 4.0)
    });
    show("through the plane between", &|pair| through_plane(pair).x);
    show("into a ball around it", &|pair| {
        -out_of_ball(pair, right, 0.5).x
    });
    show("into a larger ball", &|pair| {
        -out_of_ball(pair, right, 0.9).x
    });
    show("into a ball around both", &|pair| {
        -out_of_ball(pair, middle, 3.0).x
    });
    show("into an empty ball", &|pair| {
        -out_of_ball(pair, above, 1.0).x
    });
    // ANCHOR_END: charges
}
