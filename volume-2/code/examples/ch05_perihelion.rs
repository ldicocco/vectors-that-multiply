// harness: run
//! A small extra force turns the ellipse in its plane.
//!
//! Run with: `cargo run --example ch05_perihelion`

use bladeworks::mechanics::{Motion, rk4_step};
use bladeworks::plane::Vector2;
use std::f64::consts::{PI, TAU};

type State = Motion<Vector2>;

// ANCHOR: advance
/// The angle between two passages through the point closest to the center, minus 2π.
///
/// The orbit starts at that point. `pull` is the attraction as a function of the
/// distance.
fn advance(start: State, dt: f64, pull: impl Fn(f64) -> f64) -> Option<f64> {
    let change = |state: State| {
        let r = state.position.length();
        Motion {
            position: state.velocity,
            velocity: state.position * (-pull(r) / r),
        }
    };
    let step = |state: &State| Some(rk4_step(*state, dt, change));
    // Negative on the way in, positive on the way out.
    let outward = |state: &State| state.position.dot(state.velocity);

    let on_the_way_in = |state: &State| outward(state) < 0.0;
    let before = std::iter::successors(Some(start), step)
        .skip_while(|state| !on_the_way_in(state))
        .take_while(on_the_way_in)
        .last()?;
    // The rest of the last step, with three corrections by Newton's method.
    let there = (0..3).fold(before, |state, _| {
        let Motion { position, velocity } = change(state);
        let slope = position.length_squared() + state.position.dot(velocity);
        rk4_step(state, -outward(&state) / slope, change)
    });
    Some((start.position * there.position).angle())
}
// ANCHOR_END: advance

fn main() -> Result<(), &'static str> {
    // ANCHOR: table
    // Closest point 1, eccentricity 0.5, k = 1.
    let (e, k) = (0.5, 1.0);
    let start = Motion {
        position: Vector2::E1,
        velocity: Vector2::E2 * f64::sqrt(k * (1.0 + e)),
    };
    let h = start.position.wedge(start.velocity).xy;
    println!("  β        measured      π k β / h²");
    for beta in [0.1, 0.01, 0.001, 0.0] {
        let pull = |r: f64| k / (r * r) + k * beta / (r * r * r);
        let measured = advance(start, 0.001, pull).ok_or("no closest point")?;
        // Rounding before adding 0.0 removes the sign of a tiny negative number.
        let measured = (measured * 1e8).round() / 1e8 + 0.0;
        println!(
            "{beta:5}   {measured:11.8}   {:11.8}",
            PI * k * beta / (h * h)
        );
    }
    // ANCHOR_END: table

    // ANCHOR: mercury
    // Lengths in millions of kilometers, times in days.
    let day: f64 = 86_400.0;
    let sun = 1.327_124_4e11 * day * day * 1e-18;
    let light = 299_792.458 * day * 1e-6;
    let (half_axis, e) = (57.909, 0.205_63);
    let closest = half_axis * (1.0 - e);
    let start = Motion {
        position: Vector2::E1 * closest,
        velocity: Vector2::E2 * (sun * (1.0 + e) / closest).sqrt(),
    };
    let h = start.position.wedge(start.velocity).xy;
    // What general relativity adds to the attraction.
    let extra = 3.0 * sun * (h / light).powi(2);
    let pull = |r: f64| sun / (r * r) + extra / r.powi(4);
    let turn = advance(start, 0.01, pull).ok_or("no closest point")?;
    let period = TAU * (half_axis.powi(3) / sun).sqrt();
    let per_century = turn * 36_525.0 / period;
    let seconds = per_century.to_degrees() * 3600.0;
    println!(
        "\nMercury: period {period:.2} days, {seconds:.1} seconds of arc per century"
    );
    // ANCHOR_END: mercury
    Ok(())
}
