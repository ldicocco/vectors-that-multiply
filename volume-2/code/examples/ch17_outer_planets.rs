// harness: run
//! The Sun and the outer planets over a hundred thousand years.
//!
//! Run with: `cargo run --example ch17_outer_planets`

use bladeworks::mechanics::{Many, Motion, fourth_order_step, rk4_step};
use bladeworks::orbit;
use bladeworks::space::Vector3;

// ANCHOR: data
/// Distances in astronomical units, times in days, masses relative to the Sun.
const GRAVITY: f64 = 2.959_122_082_86e-4;

/// Mass, position and velocity on September 5, 1994, from Hairer, Lubich and Wanner,
/// "Geometric Numerical Integration", Section I.2. The mass of the Sun includes the
/// inner planets.
const BODIES: [(f64, [f64; 3], [f64; 3]); 5] = [
    (1.000_005_976_82, [0.0; 3], [0.0; 3]),
    (
        0.000_954_786_104_043,
        [-3.502_365_3, -3.816_984_7, -1.550_796_3],
        [0.005_654_29, -0.004_124_90, -0.001_905_89],
    ),
    (
        0.000_285_583_733_151,
        [9.075_531_4, -3.045_835_3, -1.648_370_8],
        [0.001_683_18, 0.004_835_25, 0.001_924_62],
    ),
    (
        0.000_043_727_316_454_6,
        [8.310_142_0, -16.290_108_6, -7.252_127_8],
        [0.003_541_78, 0.001_371_02, 0.000_550_29],
    ),
    (
        0.000_051_775_913_844_9,
        [11.470_766_6, -25.729_482_9, -10.816_945_6],
        [0.002_889_30, 0.001_145_27, 0.000_396_77],
    ),
];
const NAMES: [&str; 5] = ["Sun", "Jupiter", "Saturn", "Uranus", "Neptune"];
// ANCHOR_END: data

type Places = Many<Vector3, 5>;
type State = Motion<Places>;

/// All pairs of bodies, each once.
fn pairs() -> impl Iterator<Item = (usize, usize)> {
    (0..5).flat_map(|i| (i + 1..5).map(move |j| (i, j)))
}

fn attraction(Many(x): Places) -> Places {
    let mut acceleration = [Vector3::default(); 5];
    for (i, j) in pairs() {
        let between = x[j] - x[i];
        let r = between.length();
        let pull = between * (GRAVITY / (r * r * r));
        acceleration[i] += pull * BODIES[j].0;
        acceleration[j] += pull * -BODIES[i].0;
    }
    Many(acceleration)
}

fn energy(state: State) -> f64 {
    let (Many(x), Many(v)) = (state.position, state.velocity);
    let masses = BODIES.map(|(mass, ..)| mass);
    let kinetic: f64 = masses
        .iter()
        .zip(v)
        .map(|(m, v)| m * v.length_squared())
        .sum();
    let potential: f64 = pairs()
        .map(|(i, j)| masses[i] * masses[j] / (x[j] - x[i]).length())
        .sum();
    kinetic / 2.0 - GRAVITY * potential
}

/// Half the length of the ellipse on which a planet moves around the Sun right now.
fn half_axis(state: State, planet: usize) -> f64 {
    let (Many(x), Many(v)) = (state.position, state.velocity);
    let relative = orbit::State {
        position: x[planet] - x[0],
        velocity: v[planet] - v[0],
    };
    let gravity = GRAVITY * (BODIES[0].0 + BODIES[planet].0);
    -gravity / (2.0 * relative.energy(gravity))
}

// ANCHOR: methods
fn leapfrog(state: State, dt: f64) -> State {
    state.leapfrog(dt, attraction)
}

fn rate(state: State) -> State {
    Motion {
        position: state.velocity,
        velocity: attraction(state.position),
    }
}

/// A method with its name, and a function that calculates the next 2000 days.
type Method = (&'static str, fn(State) -> State);

/// Each needs 96 forces for this, if the last one of a leapfrog step is used again.
const METHODS: [Method; 3] = [
    ("leapfrog", |state| {
        (0..96).fold(state, |s, _| leapfrog(s, 2_000.0 / 96.0))
    }),
    ("fourth order", |state| {
        (0..32).fold(state, |s, _| fourth_order_step(s, 2_000.0 / 32.0, leapfrog))
    }),
    ("Runge-Kutta 4", |state| {
        (0..24).fold(state, |s, _| rk4_step(s, 2_000.0 / 24.0, rate))
    }),
];
// ANCHOR_END: methods

fn main() {
    let start = Motion {
        position: Many(BODIES.map(|(_, x, _)| Vector3::from(x))),
        velocity: Many(BODIES.map(|(.., v)| Vector3::from(v))),
    };
    // ANCHOR: check
    println!("half axes at the start");
    for (planet, name) in NAMES.iter().enumerate().skip(1) {
        println!("{name:<8} {:6.2}", half_axis(start, planet));
    }
    // ANCHOR_END: check

    // ANCHOR: report
    let years = [100, 1_000, 10_000, 100_000];
    println!("\nlargest relative error of the energy within a number of years");
    println!("method           100    1000   10000   100000    half axis of Jupiter");
    for (method, two_thousand_days) in METHODS {
        let (mut state, mut largest, mut done) = (start, 0.0_f64, 0);
        let errors = years.map(|years| {
            let blocks = years * 365 / 2_000;
            for _ in done..blocks {
                state = two_thousand_days(state);
                largest = largest.max((energy(state) / energy(start) - 1.0).abs());
            }
            done = blocks;
            format!("{largest:.0e}")
        });
        println!(
            "{method:<14}  {}     {:.2}",
            errors.join("    "),
            half_axis(state, 1)
        );
    }
    // ANCHOR_END: report
}
