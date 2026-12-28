// harness: run
//! A vector is carried around loops on a sphere, without ever being turned.
//!
//! Run with: `cargo run --example ch19_curvature`

use bladeworks::space::{Rotor3, Vector3};
use std::f64::consts::{PI, TAU};

// ANCHOR: carry
/// The rotor that carries everything along a way on the unit sphere, by the shortest
/// rotation from each point to the next.
fn carry(way: &[Vector3]) -> Option<Rotor3> {
    let mut steps = way.windows(2).map(|ends| Rotor3::between(ends[0], ends[1]));
    steps.try_fold(Rotor3::IDENTITY, |total, step| Some(step? * total))
}
// ANCHOR_END: carry

/// The angle by which a loop turns a vector that lies in the surface. Seen from
/// outside, a turn to the left is positive.
fn turn(way: &[Vector3]) -> Option<f64> {
    let normal = *way.first()?;
    let arrow = normal.cross(Vector3::new(0.3, 0.5, -0.8)).normalized()?;
    let carried = carry(way)?.rotate(arrow);
    Some(normal.cross(arrow).dot(carried).atan2(arrow.dot(carried)))
}

// ANCHOR: loops
/// Points on the shortest ways between corners.
fn polygon(corners: &[Vector3]) -> Vec<Vector3> {
    let sides = corners.windows(2).flat_map(|ends| {
        let parts = (0..100).map(|k| f64::from(k) / 100.0);
        parts.filter_map(|s| (ends[0] * (1.0 - s) + ends[1] * s).normalized())
    });
    sides.chain(corners.last().copied()).collect()
}

/// A circle at some angle from the north pole.
fn circle(from_pole: f64) -> Vec<Vector3> {
    let (sin, cos) = from_pole.sin_cos();
    let angles = (0..=3600).map(|k| (f64::from(k) / 10.0).to_radians());
    angles
        .map(|a| Vector3::new(sin * a.cos(), sin * a.sin(), cos))
        .collect()
}
// ANCHOR_END: loops

fn main() -> Result<(), &'static str> {
    // ANCHOR: table
    let [e1, e2, e3] = [Vector3::E1, Vector3::E2, Vector3::E3];
    let cap = |degrees: f64| TAU * (1.0 - degrees.to_radians().cos());
    let loops = [
        (
            "triangle with three right angles",
            polygon(&[e1, e2, e3, e1]),
            PI / 2.0,
        ),
        ("the same, backward", polygon(&[e1, e3, e2, e1]), -PI / 2.0),
        (
            "circle, 10° from the pole",
            circle(10.0_f64.to_radians()),
            cap(10.0),
        ),
        (
            "circle, 41.15° (Paris)",
            circle(41.15_f64.to_radians()),
            cap(41.15),
        ),
        ("circle, 50°", circle(50.0_f64.to_radians()), cap(50.0)),
    ];
    println!("loop                               turn    area");
    for (name, way, area) in loops {
        let turn = turn(&way).ok_or("the way has a jump")?;
        println!(
            "{name:32} {:6.2}  {:6.2}",
            turn.to_degrees(),
            area.to_degrees()
        );
    }
    // ANCHOR_END: table
    Ok(())
}
