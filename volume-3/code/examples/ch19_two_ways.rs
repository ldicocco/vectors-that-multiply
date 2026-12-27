// harness: run
//! Electrons that pass a magnet on both sides, and never enter its field.
//!
//! Run with: `cargo run --example ch19_two_ways`

use bladeworks::plane::{Bivector2, Vector2};

// ANCHOR: potential
/// The potential around a thin coil at the origin, multiplied by the charge `e`.
///
/// The flux is counted in units of `2π/e`. Outside of the coil, the field is zero.
fn potential(flux: f64, at: Vector2) -> Vector2 {
    at * Bivector2::I * (flux / at.length_squared())
}
// ANCHOR_END: potential

// ANCHOR: way
/// The phase that an electron collects on its way from the left to the right.
fn collected(
    potential: impl Fn(Vector2) -> Vector2,
    way: impl Fn(f64) -> Vector2,
) -> f64 {
    let steps = 4000;
    let points: Vec<_> = (0..=steps)
        .map(|k| way(f64::from(k) / f64::from(steps)))
        .collect();
    let parts = points.windows(2).map(|ends| {
        let middle = (ends[0] + ends[1]) / 2.0;
        potential(middle).dot(ends[1] - ends[0])
    });
    parts.sum()
}

/// A way from `-4 e1` to `4 e1` that passes the coil at some height.
fn arc(height: f64) -> impl Fn(f64) -> Vector2 {
    move |s| Vector2::new(8.0 * s - 4.0, 4.0 * height * s * (1.0 - s))
}
// ANCHOR_END: way

fn main() {
    let degrees = |angle: f64| (angle.to_degrees() * 10.0).round() / 10.0 + 0.0;
    // ANCHOR: flux
    println!("flux   above   below   difference   brightness");
    for quarters in 0..=4 {
        let flux = f64::from(quarters) / 4.0;
        let [above, below] =
            [1.0, -1.0].map(|h| collected(|x| potential(flux, x), arc(h)));
        let brightness = ((above - below) / 2.0).cos().powi(2);
        println!(
            "{flux:4}  {:6.1}  {:6.1}   {:10.1}   {brightness:10.2}",
            degrees(above),
            degrees(below),
            degrees(above - below)
        );
    }
    // ANCHOR_END: flux

    // ANCHOR: ways
    println!("\nways, flux ¼             first  second   difference");
    let usual = |x: Vector2| potential(0.25, x);
    // Plus the gradient of `xy/5 + x/10`, which changes the potential and no field.
    let other = |x: Vector2| usual(x) + Vector2::new(x.y / 5.0 + 0.1, x.x / 5.0);
    let show = |name: &str, [a, b]: [f64; 2]| {
        let [first, second, difference] = [a, b, a - b].map(degrees);
        println!("{name:23} {first:6.1}  {second:6.1}   {difference:10.1}");
    };
    show(
        "on both sides",
        [1.0, -1.0].map(|h| collected(usual, arc(h))),
    );
    show(
        "far away on both sides",
        [3.0, -2.0].map(|h| collected(usual, arc(h))),
    );
    show("both above", [3.0, 1.0].map(|h| collected(usual, arc(h))));
    show(
        "another potential",
        [1.0, -1.0].map(|h| collected(other, arc(h))),
    );
    // ANCHOR_END: ways
}
