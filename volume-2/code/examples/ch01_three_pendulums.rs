// harness: run
//! One pendulum, three methods: forces, an action, an energy.
//!
//! Run with: `cargo run --example ch01_three_pendulums`

use bladeworks::mechanics::{Motion, hamilton_flow, rk4_step};
use bladeworks::plane::{Rotor2, Vector2};
use bladeworks::{Dual, Real};

// ANCHOR: pendulum
/// A weight of 1 kg on a light rod of 1 m, on the Earth.
const MASS: f64 = 1.0;
const LENGTH: f64 = 1.0;
const GRAVITY: f64 = 9.81;

/// It is let go at 60 degrees, and we watch it for 0.8 seconds.
const START: f64 = std::f64::consts::FRAC_PI_3;
const DURATION: f64 = 0.8;
const STEPS: u32 = 80;
const DT: f64 = DURATION / STEPS as f64;
// ANCHOR_END: pendulum

// ANCHOR: newton
/// Forces: the torque of the weight changes the angular momentum. The rod has no
/// torque.
fn newton() -> Vec<f64> {
    let down = Vector2::new(0.0, -1.0);
    let rate = |state: Motion<f64>| {
        let position = Rotor2::new(state.position).rotate(down * LENGTH);
        let torque = position.wedge(down * (MASS * GRAVITY));
        Motion {
            position: state.velocity,
            velocity: torque.xy / (MASS * LENGTH * LENGTH),
        }
    };
    let start = Motion {
        position: START,
        velocity: 0.0,
    };
    std::iter::successors(Some(start), |&state| Some(rk4_step(state, DT, rate)))
        .map(|state| state.position)
        .take(STEPS as usize + 1)
        .collect()
}
// ANCHOR_END: newton

// ANCHOR: lagrange
/// Kinetic minus potential energy, for an angle and its rate.
fn lagrangian(angle: f64, rate: f64) -> f64 {
    MASS * (LENGTH * rate).powi(2) / 2.0 + MASS * GRAVITY * LENGTH * angle.cos()
}

/// The action of a path: the Lagrangian, summed over the time.
fn action(path: &[f64]) -> f64 {
    let part = |pair: &[f64]| lagrangian(pair[0], (pair[1] - pair[0]) / DT) * DT;
    path.windows(2).map(part).sum()
}

/// An action: between two known ends, move the points until the sum stops changing.
fn lagrange(first: f64, last: f64) -> Vec<f64> {
    let along = |i| first + (last - first) * f64::from(i) / f64::from(STEPS);
    let mut path: Vec<f64> = (0..=STEPS).map(along).collect();
    for _ in 0..40_000 {
        for i in 1..path.len() - 1 {
            // The angle at which the sum has no slope, if only this point moves.
            let pull = DT * DT * GRAVITY / LENGTH * path[i].sin();
            path[i] = (path[i - 1] + path[i + 1] + pull) / 2.0;
        }
    }
    path
}
// ANCHOR_END: lagrange

// ANCHOR: hamilton
/// The total energy, for an angle and its momentum.
fn hamiltonian(angle: Dual, momentum: Dual) -> Dual {
    let inertia = Dual::from(MASS * LENGTH * LENGTH);
    let weight = Dual::from(MASS * GRAVITY * LENGTH);
    momentum * momentum / (inertia + inertia) - weight * angle.cos()
}

/// An energy: follow its level line in the plane of angle and momentum.
fn hamilton() -> Vec<f64> {
    let flow = |state| hamilton_flow(hamiltonian, state);
    let start = Vector2::new(START, 0.0);
    std::iter::successors(Some(start), |&state| Some(rk4_step(state, DT, flow)))
        .map(|state| state.x)
        .take(STEPS as usize + 1)
        .collect()
}
// ANCHOR_END: hamilton

fn main() -> Result<(), &'static str> {
    // ANCHOR: compare
    let by_forces = newton();
    let by_energy = hamilton();
    let (Some(&first), Some(&last)) = (by_forces.first(), by_forces.last()) else {
        return Err("no motion");
    };
    let by_action = lagrange(first, last);

    println!("time   forces   action   energy   (degrees)");
    for i in (0..=STEPS as usize).step_by(10) {
        let [a, b, c] = [&by_forces, &by_action, &by_energy].map(|p| p[i].to_degrees());
        println!("{:.1}  {a:7.2}  {b:7.2}  {c:7.2}", DT * i as f64);
    }
    // ANCHOR_END: compare

    // ANCHOR: stationary
    // Disturb the path between its ends: the sum hardly reacts.
    let push = |path: &[f64], size: f64| -> Vec<f64> {
        let bump =
            |i: usize| (std::f64::consts::PI * i as f64 / f64::from(STEPS)).sin();
        let moved = path.iter().enumerate();
        moved.map(|(i, angle)| angle + size * bump(i)).collect()
    };
    println!("\ndisturbance   change of the action");
    for size in [-0.2, -0.1, 0.0, 0.1, 0.2] {
        let change = action(&push(&by_action, size)) - action(&by_action);
        println!("{size:11.1}   {change:.4}");
    }
    // ANCHOR_END: stationary
    Ok(())
}
