// harness: run
//! Two double pendulums that start almost alike: how fast does the difference grow?
//!
//! Run with: `cargo run --example ch19_lyapunov`

use bladeworks::Real;
use bladeworks::lagrange::{Coordinates, Lagrangian, accelerations};
use bladeworks::mechanics::{Many, Motion, rk4_step};

/// Two rods of length 1 with masses 1 at their ends, in units in which gravity is 1.
struct DoublePendulum;

impl Lagrangian<2> for DoublePendulum {
    fn value<T: Real>(&self, [a, b]: [T; 2], [u, v]: [T; 2]) -> T {
        let half = T::from(0.5);
        u * u + half * v * v + u * v * (a - b).cos() + a.cos() + a.cos() + b.cos()
    }
}

// ANCHOR: pair
type State = Coordinates<2>;

fn step(state: State) -> State {
    rk4_step(state, 0.01, |at| Motion {
        position: at.velocity,
        velocity: Many(accelerations(&DoublePendulum, at).unwrap_or([f64::NAN; 2])),
    })
}

/// The distance of two states, with angles and rates as four plain numbers.
fn distance(a: State, b: State) -> f64 {
    let Motion { position, velocity } = a + b * -1.0;
    let numbers = position.0.into_iter().chain(velocity.0);
    numbers.map(|x| x * x).sum::<f64>().sqrt()
}

/// The distance after each ten units of time, for two pendulums that start with the
/// same angle for both rods, up to a billionth.
fn growth(angle: f64) -> [f64; 7] {
    let start = |angle| Motion {
        position: Many([angle, angle]),
        velocity: Many([0.0, 0.0]),
    };
    let mut pair = [start(angle), start(angle + 1e-9)];
    std::array::from_fn(|i| {
        if i > 0 {
            pair = (0..1_000).fold(pair, |pair, _| pair.map(step));
        }
        distance(pair[0], pair[1])
    })
}
// ANCHOR_END: pair

fn main() {
    // ANCHOR: report
    let [small, large] = [0.3, 2.5].map(growth);
    println!("time    start at 0.3    start at 2.5");
    for ((time, small), large) in (0..).step_by(10).zip(small).zip(large) {
        println!("{time:4}    {small:12.0e}    {large:12.0e}");
    }
    // The slope of the logarithm, before the distance is as large as the motion.
    let rate = (large[4] / large[1]).ln() / 30.0;
    println!(
        "\ngrowth rate {rate:.1}: ten times larger in {:.0} units",
        10f64.ln() / rate
    );
    // ANCHOR_END: report
}
