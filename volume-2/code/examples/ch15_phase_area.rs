// harness: run
//! Liouville's theorem: which integrators keep the area of a patch of phase space?
//!
//! Run with: `cargo run --example ch15_phase_area`

use std::f64::consts::TAU;

use bladeworks::mechanics::{leapfrog_step, rk4_step};
use bladeworks::plane::{Vector2, polygon_area};

// ANCHOR: flow
/// One step of an integrator: from a state, over a time, to the next state.
type Step = fn(Vector2, f64) -> Vector2;

/// The pendulum's flow in the phase plane: `(p, -sin q)`.
fn flow(state: Vector2) -> Vector2 {
    Vector2::new(state.y, -state.x.sin())
}

fn euler(state: Vector2, dt: f64) -> Vector2 {
    state + flow(state) * dt
}

fn runge_kutta(state: Vector2, dt: f64) -> Vector2 {
    rk4_step(state, dt, flow)
}

fn leapfrog(state: Vector2, dt: f64) -> Vector2 {
    leapfrog_step(state, dt, |p| p, |q| -q.sin())
}
// ANCHOR_END: flow

// ANCHOR: patch
/// The outline of a round patch of starting states.
fn patch() -> Vec<Vector2> {
    let corners = 2000;
    (0..corners)
        .map(|i| TAU * f64::from(i) / f64::from(corners))
        .map(|angle| Vector2::new(1.0 + 0.4 * angle.cos(), 0.4 * angle.sin()))
        .collect()
}
// ANCHOR_END: patch

fn main() {
    // ANCHOR: compare
    let steps: [(&str, Step); 3] = [
        ("Euler", euler),
        ("Runge-Kutta 4", runge_kutta),
        ("leapfrog", leapfrog),
    ];
    let dt = 0.4;
    println!("area of the patch     t = 0    t = 20    t = 40    t = 80");
    for (name, step) in steps {
        let mut outline = patch();
        let mut areas = vec![polygon_area(&outline).xy];
        for count in 1..=200 {
            for state in &mut outline {
                *state = step(*state, dt);
            }
            if [50, 100, 200].contains(&count) {
                areas.push(polygon_area(&outline).xy);
            }
        }
        let cells: String = areas.iter().map(|area| format!("{area:10.5}")).collect();
        println!("{name:<18}{cells}");
    }
    // ANCHOR_END: compare
}
