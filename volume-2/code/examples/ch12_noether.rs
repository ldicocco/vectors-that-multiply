// harness: run
//! Three bodies: which conservation laws survive in a simulation?
//!
//! Run with: `cargo run --example ch12_noether`

use bladeworks::mechanics::{Many, Motion, rk4_step};
use bladeworks::space::{Bivector3, Vector3};

// ANCHOR: bodies
type Places = Many<Vector3, 3>;
type State = Motion<Places>;

const MASSES: [f64; 3] = [1.0, 0.8, 0.6];

/// The pairs of the three bodies.
const PAIRS: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];

/// The accelerations by mutual attraction.
fn attraction(Many(x): Places) -> Places {
    let mut acceleration = [Vector3::default(); 3];
    for (i, j) in PAIRS {
        let between = x[j] - x[i];
        let pull = between * between.length().powi(-3);
        acceleration[i] += pull * MASSES[j];
        acceleration[j] += pull * -MASSES[i];
    }
    Many(acceleration)
}

fn rate(state: State) -> State {
    Motion {
        position: state.velocity,
        velocity: attraction(state.position),
    }
}
// ANCHOR_END: bodies

// ANCHOR: conserved
/// Momentum, angular momentum and energy.
fn conserved(state: State) -> (Vector3, Bivector3, f64) {
    let (Many(x), Many(v)) = (state.position, state.velocity);
    let bodies = || MASSES.into_iter().zip(x).zip(v);
    let momentum = bodies().fold(Vector3::default(), |p, ((m, _), v)| p + v * m);
    let turning =
        bodies().fold(Bivector3::default(), |l, ((m, x), v)| l + x.wedge(v * m));
    let kinetic: f64 = bodies()
        .map(|((m, _), v)| m * v.length_squared() / 2.0)
        .sum();
    let potential: f64 = PAIRS
        .into_iter()
        .map(|(i, j)| -MASSES[i] * MASSES[j] / (x[j] - x[i]).length())
        .sum();
    (momentum, turning, kinetic + potential)
}
// ANCHOR_END: conserved

fn main() {
    // ANCHOR: run
    // A close pair, and a third body that goes around both.
    let start = Motion {
        position: Many([
            Vector3::new(0.4, 0.0, 0.0),
            Vector3::new(-0.6, 0.0, 0.0),
            Vector3::new(0.0, 5.0, 0.5),
        ]),
        velocity: Many([
            Vector3::new(0.0, 0.6, 0.1),
            Vector3::new(0.0, -0.75, 0.0),
            Vector3::new(-0.6, 0.0, 0.1),
        ]),
    };
    type Method = (&'static str, fn(State, f64) -> State);
    let methods: [Method; 2] = [
        ("Runge-Kutta 4", |state, dt| rk4_step(state, dt, rate)),
        ("leapfrog", |state, dt| state.leapfrog(dt, attraction)),
    ];
    let (p, l, e) = conserved(start);
    println!("method          time    momentum   ang. momentum   energy");
    for (name, step) in methods {
        let every_hundred =
            |state: &State| Some((0..2_000).fold(*state, |state, _| step(state, 0.05)));
        let states = std::iter::successors(Some(start), every_hundred);
        for (state, time) in states.zip([0, 100, 200, 300, 400]).skip(1) {
            let (p2, l2, e2) = conserved(state);
            let changes = [(p2 - p).length(), (l2 - l).area(), (e2 - e).abs()];
            // Rounding errors are shown as a dash.
            let [dp, dl, de] = changes.map(|x| match x {
                x if x < 1e-11 => String::from("-"),
                x => format!("{x:.0e}"),
            });
            println!("{name:<14}  {time:4}    {dp:>8}    {dl:>12}    {de:>5}");
        }
    }
    // ANCHOR_END: run
}
