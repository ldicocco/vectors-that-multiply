// harness: run
//! Is the surface closed? A leak test for models made of triangles.
//!
//! Run with: `cargo run --example ch02_leak`

use bladeworks::space::Vector3;
use std::f64::consts::TAU;

type Triangle = [Vector3; 3];

// ANCHOR: angle
/// The part of the sky that a triangle covers, seen from a point. The whole sky is
/// `4π`.
///
/// It is positive if the corners turn counterclockwise when seen from outside.
fn solid_angle(triangle: Triangle, from: Vector3) -> f64 {
    let [a, b, c] = triangle.map(|corner| corner - from);
    let volume = a.wedge(b).wedge(c).xyz;
    let number = a.length() * b.length() * c.length()
        + a.dot(b) * c.length()
        + b.dot(c) * a.length()
        + c.dot(a) * b.length();
    2.0 * volume.atan2(number)
}

/// How often a surface goes around a point.
fn windings(surface: &[Triangle], point: Vector3) -> f64 {
    let angles = surface.iter().map(|&triangle| solid_angle(triangle, point));
    angles.sum::<f64>() / (2.0 * TAU)
}
// ANCHOR_END: angle

// ANCHOR: ring
/// A ring with a round cross section, such as a life buoy, made of triangles.
fn ring() -> Vec<Triangle> {
    let (long, short) = (24, 12);
    let corner = |i: u32, j: u32| {
        let [a, b] = [(i, long), (j, short)]
            .map(|(i, count)| TAU * f64::from(i % count) / f64::from(count));
        let r = 3.0 + b.cos();
        Vector3::new(r * a.cos(), r * a.sin(), b.sin())
    };
    (0..long)
        .flat_map(|i| (0..short).map(move |j| (i, j)))
        .flat_map(|(i, j)| {
            let [p, q] = [corner(i, j), corner(i + 1, j)];
            let [r, s] = [corner(i, j + 1), corner(i + 1, j + 1)];
            [[p, q, s], [p, s, r]]
        })
        .collect()
}
// ANCHOR_END: ring

fn main() {
    // ANCHOR: main
    let whole = ring();
    let mut leaking = whole.clone();
    leaking.remove(100);
    let mut flipped = whole.clone();
    flipped[100].swap(0, 1);
    let points = [
        ("in the tube", Vector3::new(0.0, 3.0, 0.2)),
        ("in the hole", Vector3::new(0.0, 0.5, 0.0)),
        ("far away", Vector3::new(9.0, 2.0, 5.0)),
    ];
    println!("               whole   one missing   one flipped");
    for (name, point) in points {
        let [a, b, c] = [&whole, &leaking, &flipped].map(|s| {
            // `+ 0.0` turns a rounded -0 into 0.
            (windings(s, point) * 1e4).round() / 1e4 + 0.0
        });
        println!("{name:<12} {a:7.4}   {b:11.4}   {c:11.4}");
    }
    // ANCHOR_END: main
}
