// harness: run
//! An electron in the coils of Chapter 4, three methods on a long run, and a spin.
//!
//! Run with: `cargo run --example ch12_pusher`

use bladeworks::Versor;
use bladeworks::fields::{Field, join, ring, split, static_field};
use bladeworks::mechanics::{Motion, rk4_step};
use bladeworks::space::{Rotor3, Vector3};
use bladeworks::spacetime::{Spacetime, Traveler, event, field_parts, time_and_place};
use std::f64::consts::{PI, TAU};

// ANCHOR: tube
/// How wide is the circle of an electron in the coils of Chapter 4?
fn diameter(volts: f64) -> f64 {
    // The electron, in units with meters for time and length, and tesla times c.
    let charge_to_mass = -1.758_820e11 / 299_792_458.0;
    let gamma = 1.0 + volts / 510_999.0;
    let axes = [Vector3::E1 * 0.15, Vector3::E2 * 0.15];
    let coils: Vec<_> = [-0.075, 0.075]
        .into_iter()
        .flat_map(|z| ring(4e-7 * PI * 130.0, Vector3::E3 * z, axes, 90))
        .collect();
    let rate = |x: Spacetime| {
        let (_, place) = time_and_place(x);
        Spacetime::from(static_field(&coils, place)) * charge_to_mass
    };
    let start = Traveler {
        place: event(0.0, Vector3::E2 * -0.06),
        frame: Versor::boost(Vector3::E1 * gamma.acosh()),
    };
    // Follow the beam until it has turned around and crosses the line above the start.
    let place = |electron: Traveler| time_and_place(electron.place).1;
    let mut electron = start.step(0.01, rate);
    while place(electron).x > 0.0 {
        electron = electron.step(0.01, rate);
    }
    (place(electron) - place(start)).length()
}
// ANCHOR_END: tube

/// A uniform magnetic field, and an electric force toward the origin.
fn field(place: Vector3) -> Field {
    join(place * -0.2, Vector3::E3)
}

/// The energy of a charge in this field, from its place and its momentum `γv`.
///
/// The charge and the mass are 1.
fn energy(state: Motion<Vector3>) -> f64 {
    let gamma = (1.0 + state.velocity.length_squared()).sqrt();
    gamma + 0.1 * state.position.length_squared()
}

// ANCHOR: boris
/// The step of Boris, for the place and the momentum `γv`.
fn boris(state: Motion<Vector3>, dt: f64) -> Motion<Vector3> {
    let gamma = |p: Vector3| (1.0 + p.length_squared()).sqrt();
    let drift = |x: Vector3, p: Vector3| x + p * (dt / 2.0 / gamma(p));
    let middle = drift(state.position, state.velocity);
    let [e, b] = split(field(middle));
    let p = state.velocity + e * (dt / 2.0);
    let turn = Rotor3::exp(b.plane() * (-dt / gamma(p)));
    let p = turn.rotate(p) + e * (dt / 2.0);
    Motion {
        position: drift(middle, p),
        velocity: p,
    }
}
// ANCHOR_END: boris

/// The rates for Runge and Kutta.
fn rates(state: Motion<Vector3>) -> Motion<Vector3> {
    let p = state.velocity;
    let velocity = p / (1.0 + p.length_squared()).sqrt();
    let [e, b] = split(field(state.position));
    Motion {
        position: velocity,
        velocity: e + velocity.cross(b),
    }
}

/// Runs a method for 1000 turns. Returns the largest relative error of the energy, in
/// percent, in the first ten turns, in the turns 91 to 100, and in the last ten.
fn long_run<S: Copy>(
    start: S,
    step: impl Fn(S) -> S,
    energy: impl Fn(S) -> f64,
) -> [f64; 3] {
    let before = energy(start);
    let mut state = start;
    [(0, 200), (1800, 200), (17_800, 200)].map(|(skipped, watched)| {
        state = (0..skipped).fold(state, |state, _| step(state));
        (0..watched).fold(0.0, |largest: f64, _| {
            state = step(state);
            largest.max(100.0 * (energy(state) / before - 1.0).abs())
        })
    })
}

/// By how much the factor `g` of a muon is larger than 2, as a fraction of 2.
const ANOMALY: f64 = 0.001_166;

// ANCHOR: anomaly
/// The angle in degrees between the spin and the momentum after one turn in a magnetic
/// field. At the start, they are parallel.
fn spin_ahead(gamma: f64) -> f64 {
    let field = Spacetime::from(join(Vector3::default(), Vector3::E3));
    let steps = 2000;
    let time = TAU / f64::from(steps);
    let half = Versor::exp(field * (-time / 2.0));
    let start = Versor::boost(Vector3::E1 * f64::acosh(gamma));
    let (frame, spin) = (0..steps).fold((start, start), |(frame, spin), _| {
        let frame = half * frame;
        // The magnetic field that the muon feels turns the spin a little more.
        let [_, magnetic] = field_parts(field, frame.velocity());
        let rate = field + magnetic * ANOMALY;
        (half * frame, Versor::exp(rate * -time) * spin)
    });
    let ahead = (frame.inverse() * spin).boost_and_turn();
    ahead.map_or(0.0, |(_, turn)| turn.log().area().to_degrees())
}
// ANCHOR_END: anomaly

fn main() {
    // ANCHOR: lab
    println!("volts   diameter of the beam (cm)");
    for volts in [100.0, 200.0, 300.0] {
        println!("{volts:5}   {:.1}", 100.0 * diameter(volts));
    }
    // ANCHOR_END: lab

    // ANCHOR: long
    let (place, momentum) = (Vector3::E1, Vector3::E2 * 0.5);
    let start = Motion {
        position: place,
        velocity: momentum,
    };
    let traveler = Traveler {
        place: event(0.0, place),
        frame: Versor::boost(Vector3::E2 * 0.5_f64.asinh()),
    };
    // Twenty steps for one turn.
    let dt = TAU / 20.0;
    let methods = [
        long_run(start, |state| rk4_step(state, dt, rates), energy),
        long_run(start, |state| boris(state, dt), energy),
        long_run(
            traveler,
            |state| state.step(dt, |x| field(time_and_place(x).1).into()),
            |state| {
                let (_, position) = time_and_place(state.place);
                let (_, velocity) = time_and_place(state.frame.velocity());
                energy(Motion { position, velocity })
            },
        ),
    ];
    println!("\nlargest error of the energy in ten turns, in percent");
    println!("method        turns 1-10    91-100    991-1000");
    for (name, [a, b, c]) in ["Runge-Kutta", "Boris", "rotor"].into_iter().zip(methods)
    {
        println!("{name:12}  {a:10.3}  {b:8.3}  {c:10.3}");
    }
    // ANCHOR_END: long

    // ANCHOR: spin
    println!("\n    γ    spin ahead of the momentum after one turn   360° a γ");
    for gamma in [1.001, 10.0, 29.3] {
        let formula = 360.0 * ANOMALY * gamma;
        println!(
            "{gamma:6.3}   {:20.4}°   {formula:30.4}°",
            spin_ahead(gamma)
        );
    }
    // ANCHOR_END: spin
}
