// harness: run
//! A pendulum as a weight whose distance is prescribed: the force in the rod, and three
//! ways to keep the length.
//!
//! Run with: `cargo run --example ch13_rod`

use bladeworks::mechanics::{Motion, rk4_step};
use bladeworks::plane::Vector2;

// ANCHOR: force
type State = Motion<Vector2>;

/// A weight of 1 kg on a rod of 1 m.
const LENGTH: f64 = 1.0;
const WEIGHT: Vector2 = Vector2::new(0.0, -9.81);

/// The factor `2λ` of the constraint: the rod pulls with `2λ x`.
fn multiplier(state: State) -> f64 {
    let State { position, velocity } = state;
    -(velocity.length_squared() + WEIGHT.dot(position)) / position.length_squared()
}

fn rate(state: State) -> State {
    Motion {
        position: state.velocity,
        velocity: WEIGHT + state.position * multiplier(state),
    }
}
// ANCHOR_END: force

// ANCHOR: project
/// Moves the weight back to the circle, and removes the velocity along the rod.
fn project(state: State) -> State {
    let direction = state.position / state.position.length();
    Motion {
        position: direction * LENGTH,
        velocity: state.velocity - direction * direction.dot(state.velocity),
    }
}
// ANCHOR_END: project

// ANCHOR: shake
/// The next position from the last two. The rod pulls along its present direction, just
/// as strongly as needed for the right length at the end of the step.
fn shake([before, now]: [Vector2; 2], dt: f64) -> [Vector2; 2] {
    let free = now * 2.0 - before + WEIGHT * (dt * dt);
    // |free + s now|² = LENGTH² is a quadratic equation for s.
    let (a, b) = (now.length_squared(), free.dot(now));
    let c = free.length_squared() - LENGTH * LENGTH;
    let s = (-b + (b * b - a * c).sqrt()) / a;
    [now, free + now * s]
}
// ANCHOR_END: shake

// ANCHOR: runs
const DT: f64 = 0.02;
/// Let go from the horizontal.
const START: State = Motion {
    position: Vector2::new(LENGTH, 0.0),
    velocity: Vector2::new(0.0, 0.0),
};

/// The computed force, and a correction after each step.
fn with_force(steps: u32, repair: impl Fn(State) -> State) -> State {
    (0..steps).fold(START, |state, _| repair(rk4_step(state, DT, rate)))
}

/// The multiplier for the end of the step.
fn with_shake(steps: u32) -> State {
    // One step before the start, the weight was a little lower.
    let before = START.position + WEIGHT * (DT * DT / 2.0);
    let pair = [before / before.length() * LENGTH, START.position];
    let [before, now] = (0..steps).fold(pair, |pair, _| shake(pair, DT));
    let [_, next] = shake([before, now], DT);
    Motion {
        position: now,
        velocity: (next - before) / (2.0 * DT),
    }
}
// ANCHOR_END: runs

fn main() {
    // ANCHOR: tension
    println!("angle    force in the rod, in weights");
    let mut state = START;
    for degrees in [90.0_f64, 60.0, 30.0, 0.0] {
        // The angle is measured from the vertical.
        while state.position.x > degrees.to_radians().sin() + 1e-9 {
            state = rk4_step(state, 1e-4, rate);
        }
        let force = -multiplier(state) * state.position.length() / WEIGHT.length();
        println!("{degrees:4}°    {:.3}", force.abs());
    }
    // ANCHOR_END: tension

    // ANCHOR: compare
    println!("\n            force only        projection        end of the step");
    println!("  time    length  energy    length  energy    length  energy");
    for time in [1, 10, 100, 1_000, 10_000] {
        let steps = 50 * time;
        let results = [
            with_force(steps, |state| state),
            with_force(steps, project),
            with_shake(steps),
        ];
        let columns = results.map(|State { position, velocity }| {
            let error = (position.length() - LENGTH).abs();
            let energy = velocity.length_squared() / 2.0 - WEIGHT.dot(position);
            // Rounding before adding 0.0 removes the sign of a tiny negative number.
            let energy = (energy * 1e3).round() / 1e3 + 0.0;
            let length = match error {
                error if error < 1e-12 => String::from("ok"),
                error => format!("{error:.0e}"),
            };
            format!("{length:>6} {energy:7.3}")
        });
        println!("{time:6}    {}", columns.join("    "));
    }
    // ANCHOR_END: compare
}
