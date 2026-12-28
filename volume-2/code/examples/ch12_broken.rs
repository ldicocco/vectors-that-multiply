// harness: run
//! A slightly flattened planet: only one component of the angular momentum is
//! conserved.
//!
//! Run with: `cargo run --example ch12_broken`

use bladeworks::mechanics::{Motion, rk4_step};
use bladeworks::orbit::State;
use bladeworks::space::{Bivector3, Vector3};

// ANCHOR: earth
/// The Earth: attraction in km³/s², radius at the equator in km, flatness of its field.
const GRAVITY: f64 = 398_600.4;
const RADIUS: f64 = 6378.1;
const J2: f64 = 1.0826e-3;

/// The potential energy per mass depends on the distance and on the height above the
/// plane of the equator, but not on the direction in that plane.
fn acceleration(x: Vector3) -> Vector3 {
    let r = x.length();
    let bulge = 1.5 * J2 * GRAVITY * RADIUS.powi(2) / r.powi(5);
    let height = x.dot(Vector3::E3) / r;
    x * (-GRAVITY / r.powi(3)) + x * (bulge * (5.0 * height * height - 1.0))
        - Vector3::E3 * (2.0 * bulge * height * r)
}
// ANCHOR_END: earth

// ANCHOR: follow
/// The satellite after a number of days, in steps of ten seconds.
fn after(start: State, days: u32) -> State {
    let start = Motion {
        position: start.position,
        velocity: start.velocity,
    };
    let Motion { position, velocity } = (0..days * 8_640).fold(start, |state, _| {
        rk4_step(state, 10.0, |state| Motion {
            position: state.velocity,
            velocity: acceleration(state.position),
        })
    });
    State { position, velocity }
}
// ANCHOR_END: follow

fn main() {
    // ANCHOR: report
    let (radius, tilt) = (6778.0_f64, 51.6_f64.to_radians());
    let speed = (GRAVITY / radius).sqrt();
    let start = State {
        position: Vector3::E1 * radius,
        velocity: (Vector3::E2 * tilt.cos() + Vector3::E3 * tilt.sin()) * speed,
    };
    println!("day    part of h in e12    rest of h    turned by");
    for day in 0..=4 {
        let h = after(start, day).area_rate();
        // The rest is a vertical plane. Its direction is where the orbit is tilted.
        let rest = h - Bivector3::E12 * h.xy;
        let direction = rest.zx.atan2(rest.yz) + std::f64::consts::FRAC_PI_2;
        println!(
            "{day:3}    {:15.4}    {:9.1}    {:8.3}°",
            h.xy,
            rest.area(),
            direction.to_degrees() + 0.0
        );
    }
    // ANCHOR_END: report

    // ANCHOR: formula
    let per_second =
        -1.5 * J2 * (RADIUS / radius).powi(2) * speed / radius * tilt.cos();
    let per_day = (per_second * 86_400.0).to_degrees();
    println!("\nformula: {per_day:.3}° per day");
    // ANCHOR_END: formula
}
