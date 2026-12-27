// harness: run
//! Leapfrog conserves the energy of a slightly different problem.
//!
//! Run with: `cargo run --example ch17_shadow`

use bladeworks::mechanics::Motion;

// ANCHOR: energies
/// The state of a pendulum: its angle and the rate of the angle.
type State = Motion<f64>;

fn acceleration(angle: f64) -> f64 {
    -angle.sin()
}

fn energy(state: State) -> f64 {
    state.velocity.powi(2) / 2.0 - state.position.cos()
}

/// The energy that a leapfrog step of the length `h` conserves, up to terms with `h⁴`.
fn shadow(state: State, h: f64) -> f64 {
    let (sin, cos) = state.position.sin_cos();
    let correction = state.velocity.powi(2) * cos / 12.0 - sin * sin / 24.0;
    energy(state) + h * h * correction
}
// ANCHOR_END: energies

// ANCHOR: error
/// The largest change of a quantity during 100 units of time.
fn largest_change(h: f64, quantity: impl Fn(State) -> f64) -> f64 {
    let steps = (100.0 / h).round() as usize;
    let next = |state: &State| Some(state.leapfrog(h, acceleration));
    std::iter::successors(Some(START), next)
        .take(steps)
        .map(|state| (quantity(state) - quantity(START)).abs())
        .fold(0.0, f64::max)
}

const START: State = Motion {
    position: 2.0,
    velocity: 0.0,
};
// ANCHOR_END: error

// ANCHOR: variable
/// Follows the pendulum with steps whose length depends on the state.
fn after(time: f64, length: impl Fn(State) -> f64) -> State {
    let (mut state, mut now) = (START, 0.0);
    while now < time {
        let h = length(state);
        state = state.leapfrog(h, acceleration);
        now += h;
    }
    state
}
// ANCHOR_END: variable

// ANCHOR: compensated
/// A sum that remembers what rounding has cut off.
#[derive(Clone, Copy, Debug, Default)]
struct Compensated {
    sum: f64,
    lost: f64,
}

impl Compensated {
    fn add(self, x: f64) -> Self {
        let x = x + self.lost;
        let sum = self.sum + x;
        // What of `x` has arrived in the sum? The rest is kept for the next time.
        Self {
            sum,
            lost: x - (sum - self.sum),
        }
    }
}
// ANCHOR_END: compensated

fn main() {
    // ANCHOR: report
    println!("step    change of the energy    change of the shadow energy");
    for h in [0.4, 0.2, 0.1, 0.05] {
        let plain = largest_change(h, energy);
        let shadow = largest_change(h, |state| shadow(state, h));
        println!("{h:<4}    {plain:20.1e}    {shadow:27.1e}");
    }
    // ANCHOR_END: report

    // ANCHOR: compare
    println!("\nerror of the energy   equal steps   steps that depend on the state");
    for time in [100.0, 1_000.0, 10_000.0] {
        let equal = after(time, |_| 0.2);
        // Short steps where the pendulum is fast.
        let variable = after(time, |state| 0.4 / (1.0 + state.velocity.abs()));
        let [a, b] = [equal, variable].map(|end| (energy(end) - energy(START)).abs());
        println!("after {time:6}          {a:11.0e}   {b:11.0e}");
    }
    // ANCHOR_END: compare

    // ANCHOR: sum
    let plain = (0..10_000_000).fold(0.0, |sum, _| sum + 0.1);
    let careful = (0..10_000_000).fold(Compensated::default(), |sum, _| sum.add(0.1));
    println!(
        "\nten million times 0.1: {plain:.6}, compensated {:.6}",
        careful.sum
    );
    // ANCHOR_END: sum
}
