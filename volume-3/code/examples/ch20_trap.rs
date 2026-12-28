// harness: run
//! A charge in a trap: three motions, their frequencies, and a rule that survives.
//!
//! Run with: `cargo run --example ch20_trap`

use bladeworks::mechanics::{Motion, fourth_order_step};
use bladeworks::plane::Even2;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use std::f64::consts::TAU;
use std::iter::successors;

// ANCHOR: trap
/// A strong magnetic field and a weak electric one. The charge and the mass are 1, so a
/// magnetic field is given by the frequency of the free circle.
struct Trap {
    magnetic: Vector3,
    axial: f64,
    /// The deviation from a round trap.
    squeeze: f64,
}

impl Trap {
    /// The electric force. Its three factors add up to zero, as they must in empty
    /// space.
    fn pull(&self, at: Vector3) -> Vector3 {
        let half = |sign: f64| (1.0 + sign * self.squeeze) / 2.0;
        Vector3::new(half(1.0) * at.x, half(-1.0) * at.y, -at.z) * self.axial.powi(2)
    }
}
// ANCHOR_END: trap

type State = Motion<Vector3>;

// ANCHOR: step
impl Trap {
    /// Half a drift, half a kick, the turn, and back: the step of Boris for low speeds.
    fn step(&self, state: State, dt: f64) -> State {
        let middle = state.drift(dt / 2.0);
        let pull = self.pull(middle.position);
        let kicked = middle.kick(pull, dt / 2.0);
        let turn = Rotor3::exp(self.magnetic.plane() * -dt);
        let turned = Motion {
            velocity: turn.rotate(kicked.velocity),
            ..kicked
        };
        turned.kick(pull, dt / 2.0).drift(dt / 2.0)
    }
}
// ANCHOR_END: step

// ANCHOR: listen
/// The part of a signal with the time dependence `e^(iωt)`: its mean value, seen from a
/// frame that turns along. The weights are zero at both ends.
fn part(signal: &[Even2], dt: f64, frequency: f64) -> Even2 {
    let count = signal.len() as f64;
    let mut sum = Even2::from(0.0);
    for (k, &z) in signal.iter().enumerate() {
        let weight = 1.0 - (TAU * (k as f64 + 0.5) / count).cos();
        sum += z * Even2::from_polar(weight / count, -frequency * dt * k as f64);
    }
    sum
}

/// Corrects a guess: how far does the phase drift from the first half to the second?
///
/// After a long time, one cannot count the full turns that were missed. So listen for a
/// short time first, and then for longer and longer.
fn frequency(signal: &[Even2], dt: f64, guess: f64) -> f64 {
    let shorter = |n: &usize| (n / 2 > 5000).then_some(n / 2);
    let mut lengths: Vec<_> = successors(Some(signal.len()), shorter).collect();
    lengths.reverse();
    lengths.into_iter().fold(guess, |guess, length| {
        let half = length / 2;
        let pause = dt * half as f64;
        let first = part(&signal[..half], dt, guess);
        let second = part(&signal[half..2 * half], dt, guess);
        // The clock of the second part starts later.
        let second = second * Even2::from_polar(1.0, -guess * pause);
        guess + (second * first.reverse()).angle() / pause
    })
}
// ANCHOR_END: listen

/// What two antennas hear: the place across the axis, and the place along it.
fn listen(
    start: State,
    steps: usize,
    step: impl Fn(State) -> State,
) -> [Vec<Even2>; 2] {
    let states: Vec<_> = std::iter::successors(Some(start), |&s| Some(step(s)))
        .take(steps)
        .map(|s| s.position)
        .collect();
    let across = states.iter().map(|x| Even2::new(x.x, x.y)).collect();
    [across, states.iter().map(|x| x.z.into()).collect()]
}

fn main() {
    // ANCHOR: formulas
    let (free, axial) = (1.0_f64, 0.16_f64);
    let root = (free * free - 2.0 * axial * axial).sqrt();
    let (fast, slow) = ((free + root) / 2.0, (free - root) / 2.0);
    // ANCHOR_END: formulas
    let ideal = Trap {
        magnetic: Vector3::E3 * free,
        axial,
        squeeze: 0.0,
    };
    // One unit of each motion: fast circle, slow circle, oscillation.
    let start = Motion {
        position: Vector3::new(2.0, 0.0, 1.0),
        velocity: Vector3::new(0.0, -fast - slow, 0.0),
    };

    // ANCHOR: budget
    println!("error of the fast frequency, in parts per million");
    println!("step    second order   fourth order");
    for dt in [0.4, 0.2, 0.1] {
        let steps = (8000.0 / dt) as usize;
        let error = |[across, _]: [Vec<Even2>; 2]| {
            (frequency(&across, dt, -fast) / -fast - 1.0) * 1e6
        };
        let second = error(listen(start, steps, |s| ideal.step(s, dt)));
        let fourth = error(listen(start, steps, |s| {
            fourth_order_step(s, dt, |s, dt| ideal.step(s, dt))
        }));
        println!("{dt:4}   {second:13.3}   {fourth:12.3}");
    }
    // ANCHOR_END: budget

    // ANCHOR: rule
    // The same trap, but the magnet is tilted by 3 degrees, and the trap is not round.
    let tilt = Rotor3::exp(Bivector3::E31 * 3.0_f64.to_radians());
    let crooked = Trap {
        magnetic: tilt.rotate(ideal.magnetic),
        squeeze: 0.1,
        ..ideal
    };
    let dt = 0.1;
    let measured = [&ideal, &crooked].map(|trap| {
        let step = |s| fourth_order_step(s, dt, |s, dt| trap.step(s, dt));
        let [across, along] = listen(start, 200_000, step);
        [
            -frequency(&across, dt, -fast),
            frequency(&along, dt, axial),
            -frequency(&across, dt, -slow),
        ]
    });
    println!("\nfrequency    formula   measured   crooked trap");
    let formulas = [
        ("fast circle", fast),
        ("oscillation", axial),
        ("slow circle", slow),
    ];
    for (k, (name, formula)) in formulas.into_iter().enumerate() {
        println!(
            "{name:11}  {formula:.6}   {:.6}       {:.6}",
            measured[0][k], measured[1][k]
        );
    }
    let all = |f: [f64; 3]| f.iter().map(|x| x * x).sum::<f64>().sqrt();
    println!(
        "all three    {free:.6}   {:.6}       {:.6}",
        all(measured[0]),
        all(measured[1])
    );
    // ANCHOR_END: rule

    // ANCHOR: friction
    println!("\nwith friction: sizes of the three motions");
    println!("  time   fast circle   oscillation   slow circle");
    let friction = 0.001_f64;
    let slowed = |s: State| {
        let s = ideal.step(s, dt);
        Motion {
            velocity: s.velocity * (-friction * dt).exp(),
            ..s
        }
    };
    let mut state = start;
    let mut done = 0;
    for time in [0, 1000, 5000, 25_000, 50_000] {
        state = (done..time * 10).fold(state, |s, _| slowed(s));
        done = time * 10;
        let [across, along] = listen(state, 2000, |s| ideal.step(s, dt));
        let sizes = [
            part(&across, dt, -fast).length(),
            2.0 * part(&along, dt, axial).length(),
            part(&across, dt, -slow).length(),
        ];
        println!(
            "{time:6}   {:11.3}   {:11.3}   {:11.3}",
            sizes[0], sizes[1], sizes[2]
        );
    }
    // ANCHOR_END: friction
}
