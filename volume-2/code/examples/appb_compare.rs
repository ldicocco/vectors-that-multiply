// harness: run
//! All integrators of the volume on one pendulum, with the same amount of work.
//!
//! Run with: `cargo run --example appb_compare`

use bladeworks::mechanics::{euler_step, fourth_order_step, leapfrog_step};
use bladeworks::mechanics::{midpoint_step, rk4_step};
use bladeworks::plane::Vector2;

// ANCHOR: methods
/// How fast angle and momentum of a pendulum change.
fn rate(at: Vector2) -> Vector2 {
    Vector2::new(at.y, force(at.x))
}

fn force(angle: f64) -> f64 {
    -angle.sin()
}

/// A kick with the present force, then a drift with the new momentum.
fn kick_drift(at: Vector2, h: f64) -> Vector2 {
    let momentum = at.y + force(at.x) * h;
    Vector2::new(at.x + momentum * h, momentum)
}

fn leapfrog(at: Vector2, h: f64) -> Vector2 {
    leapfrog_step(at, h, |momentum| momentum, force)
}

type Step = fn(Vector2, f64) -> Vector2;

/// Each method with the number of rates, or forces, that a step needs.
const METHODS: [(&str, u32, Step); 6] = [
    ("Euler", 1, |at, h| euler_step(at, h, rate)),
    ("midpoint", 2, |at, h| midpoint_step(at, h, rate)),
    ("Runge-Kutta 4", 4, |at, h| rk4_step(at, h, rate)),
    ("kick, drift", 1, kick_drift),
    ("leapfrog", 1, leapfrog),
    ("Yoshida 4", 3, |at, h| fourth_order_step(at, h, leapfrog)),
];
// ANCHOR_END: methods

// ANCHOR: measure
/// The pendulum starts at rest, almost a quarter turn away from the vertical.
const START: Vector2 = Vector2::new(1.5, 0.0);

/// The state after this time, with so many steps per unit of time.
fn run(step: Step, time: u32, steps: u32) -> Vector2 {
    let h = 1.0 / f64::from(steps);
    (0..time * steps).fold(START, |at, _| step(at, h))
}

/// The order, measured: how many halvings of the error come with one of the step.
fn order(step: Step, exact: Vector2) -> f64 {
    let error = |steps| (run(step, 10, steps) - exact).length();
    (error(50) / error(100)).log2()
}

/// The largest error of the energy up to this time, as text.
fn drift(step: Step, time: u32, steps: u32) -> String {
    let energy = |at: Vector2| at.y * at.y / 2.0 - at.x.cos();
    let h = 1.0 / f64::from(steps);
    let mut at = START;
    let mut worst = 0.0_f64;
    for _ in 0..time * steps {
        at = step(at, h);
        worst = worst.max((energy(at) - energy(START)).abs());
        // With this error, the pendulum could turn over instead of swinging.
        if worst > 1.0 {
            return String::from("lost");
        }
    }
    format!("{worst:.0e}")
}
// ANCHOR_END: measure

// ANCHOR: oscillator
/// The factor by which a step multiplies `q² + p²` of an oscillator.
fn growth(step: impl Fn(Vector2, f64) -> Vector2, h: f64) -> f64 {
    let start = Vector2::new(0.6, 0.8);
    step(start, h).length_squared() / start.length_squared()
}
// ANCHOR_END: oscillator

fn main() {
    // ANCHOR: table
    let exact = run(|at, h| fourth_order_step(at, h, leapfrog), 10, 2_000);
    println!("                      error at    largest energy error until");
    println!("method         order   time 10    time 100      time 10000");
    for (name, rates, step) in METHODS {
        // Twenty-four rates per unit of time for everyone.
        let steps = 24 / rates;
        let error = (run(step, 10, steps) - exact).length();
        println!(
            "{name:<14} {:>5.1}   {error:>7.0e}    {:>8}      {:>10}",
            order(step, exact),
            drift(step, 100, steps),
            drift(step, 10_000, steps)
        );
    }
    // ANCHOR_END: table

    // ANCHOR: factors
    let h = 0.5_f64;
    let flow = |at: Vector2| Vector2::new(at.y, -at.x);
    println!("\noscillator, h = {h}: factor of the energy per step");
    println!("method          measured     by hand");
    for (name, measured, by_hand) in [
        (
            "Euler",
            growth(|at, h| euler_step(at, h, flow), h),
            1.0 + h.powi(2),
        ),
        (
            "midpoint",
            growth(|at, h| midpoint_step(at, h, flow), h),
            1.0 + h.powi(4) / 4.0,
        ),
        (
            "Runge-Kutta 4",
            growth(|at, h| rk4_step(at, h, flow), h),
            1.0 - h.powi(6) / 72.0 + h.powi(8) / 576.0,
        ),
    ] {
        println!("{name:<14} {measured:.7}   {by_hand:.7}");
    }
    // ANCHOR_END: factors
}
