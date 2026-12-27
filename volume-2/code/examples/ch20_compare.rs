// harness: run
//! One satellite, three programs: Newton, Lagrange and Hamilton side by side.
//!
//! Run with: `cargo run --example ch20_compare`

use bladeworks::algebra::G3;
use bladeworks::lagrange::{Coordinates, Lagrangian, accelerations, energy};
use bladeworks::mechanics::{Inertia, Many, Motion, RigidBody};
use bladeworks::mechanics::{fourth_order_step, rk4_step};
use bladeworks::satellite::Satellite;
use bladeworks::space::{Bivector3, Even3, Rotor3};
use bladeworks::{Blade, Dual, Multivector, Real};
use std::f64::consts::TAU;
use std::ops::{Add, Mul};

/// A long, thin satellite. In the units of this program, the orbit has the rate 1.
const INERTIA: Inertia = Inertia {
    yz: 0.2,
    zx: 1.0,
    xy: 1.1,
};

// ANCHOR: version
/// What the laboratory needs from a version of the satellite.
trait Version: Copy {
    /// How often a step computes the torque, or the forces of the coordinates.
    const EVALUATIONS: u32;

    /// The state after a time `dt`, or `None` if the version cannot go on.
    fn step(self, dt: f64) -> Option<Self>;

    /// The state in the terms that all versions share.
    fn satellite(self) -> Satellite;
}
// ANCHOR_END: version

// ANCHOR: newton
/// The frame in which the angular momentum is written down.
#[derive(Clone, Copy)]
enum Frame {
    Space,
    Body,
}

/// Newton: the attitude, the angular momentum, and the time.
#[derive(Clone, Copy)]
struct Newton {
    frame: Frame,
    attitude: Even3,
    momentum: Bivector3,
    time: f64,
}

impl Newton {
    /// How fast each part of the state changes.
    fn change(self) -> Self {
        let satellite = self.satellite();
        let rate = satellite.body.rate();
        let torque = satellite.torque();
        Self {
            attitude: self.attitude * rate * -0.5,
            momentum: match self.frame {
                Frame::Space => satellite.body.attitude.rotate_plane(torque),
                Frame::Body => rate.commutator(self.momentum) + torque,
            },
            time: 1.0,
            ..self
        }
    }
}
// ANCHOR_END: newton

// ANCHOR: newton_version
impl Version for Newton {
    const EVALUATIONS: u32 = 4;

    fn step(self, dt: f64) -> Option<Self> {
        let end = rk4_step(self, dt, Self::change);
        let attitude = Even3::from(Rotor3::normalize(end.attitude)?);
        Some(Self { attitude, ..end })
    }

    fn satellite(self) -> Satellite {
        // Between two steps, the state is not exactly a rotor.
        let attitude = Rotor3::normalize(self.attitude).unwrap_or(Rotor3::IDENTITY);
        let body = RigidBody {
            inertia: INERTIA,
            attitude,
            momentum: match self.frame {
                Frame::Space => attitude.inverse().rotate_plane(self.momentum),
                Frame::Body => self.momentum,
            },
        };
        Satellite {
            body,
            orbit: 1.0,
            time: self.time,
        }
    }
}
// ANCHOR_END: newton_version

impl Newton {
    fn new(start: Satellite, frame: Frame) -> Self {
        Self {
            frame,
            attitude: start.body.attitude.into(),
            momentum: match frame {
                Frame::Space => start.body.space_momentum(),
                Frame::Body => start.body.momentum,
            },
            time: start.time,
        }
    }
}

impl Add for Newton {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            attitude: self.attitude + rhs.attitude,
            momentum: self.momentum + rhs.momentum,
            time: self.time + rhs.time,
            ..self
        }
    }
}

impl Mul<f64> for Newton {
    type Output = Self;

    fn mul(self, s: f64) -> Self {
        Self {
            attitude: self.attitude * s,
            momentum: self.momentum * s,
            time: self.time * s,
            ..self
        }
    }
}

// ANCHOR: angles
/// The basis blades `e23`, `e13` and `e12`.
const PLANES: [Blade; 3] = [
    Blade::from_bits(0b110),
    Blade::from_bits(0b101),
    Blade::from_bits(0b011),
];

/// The attitude relative to the vertical: pitch in the plane of the orbit, tilt out of
/// this plane, and spin about the long axis.
fn attitude<T: Real>([pitch, tilt, spin]: [T; 3]) -> Multivector<G3, T> {
    let [yz, xz, xy] = PLANES;
    let turn = |plane, angle: T| {
        let half = angle * T::from(0.5);
        Multivector::from(half.cos()) - Multivector::term(plane, half.sin())
    };
    turn(xy, pitch) * turn(xz, tilt) * turn(yz, spin)
}

/// The attitude, and the rate of turning in the frame of the body.
fn turning<T: Real>(q: [T; 3], v: [T; 3]) -> [Multivector<G3, T>; 2] {
    let moving = attitude(std::array::from_fn(|i| Dual {
        value: q[i],
        slope: v[i],
    }));
    let r: Multivector<G3, T> = moving.terms().map(|(b, x)| (b, x.value)).collect();
    let change: Multivector<G3, T> =
        moving.terms().map(|(b, x)| (b, x.slope)).collect();
    // The angles count from the vertical, which goes around the Earth with the rate 1.
    let orbit = Multivector::term(PLANES[2], T::ONE);
    let rate = r.reverse() * (orbit * r - change * T::from(2.0));
    [r, rate]
}
// ANCHOR_END: angles

// ANCHOR: lagrangian
/// The satellite as a function of three angles and their rates.
struct Angles;

impl Lagrangian<3> for Angles {
    fn value<T: Real>(&self, q: [T; 3], v: [T; 3]) -> T {
        let [r, rate] = turning(q, v);
        let horizon = r.reverse() * Multivector::term(PLANES[0], T::ONE) * r;
        // The energy of turning at the rate `turn`.
        let energy = |turn: Multivector<G3, T>| {
            let moments = [INERTIA.yz, INERTIA.zx, INERTIA.xy].map(T::from);
            PLANES
                .into_iter()
                .zip(moments)
                .map(|(plane, moment)| moment * turn[plane] * turn[plane])
                .fold(T::ZERO, |sum, x| sum + x * T::from(0.5))
        };
        energy(rate) - T::from(3.0) * energy(horizon)
    }
}
// ANCHOR_END: lagrangian

// ANCHOR: lagrange
/// Lagrange: three angles and their rates. The time is needed only for the translation.
#[derive(Clone, Copy)]
struct Lagrange {
    angles: Coordinates<3>,
    time: f64,
}

impl Version for Lagrange {
    const EVALUATIONS: u32 = 4;

    fn step(self, dt: f64) -> Option<Self> {
        let angles = rk4_step(self.angles, dt, |at| Motion {
            position: at.velocity,
            // No solution means that two of the three turns share their plane.
            velocity: Many(accelerations(&Angles, at).unwrap_or([f64::NAN; 3])),
        });
        let mut numbers = angles.position.0.into_iter().chain(angles.velocity.0);
        let time = self.time + dt;
        numbers.all(f64::is_finite).then_some(Self { angles, time })
    }

    fn satellite(self) -> Satellite {
        let [r, rate] = turning(self.angles.position.0, self.angles.velocity.0);
        let [yz, xz, xy] = PLANES;
        // `space` stores `e31`, and the general multivectors `e13`.
        let plane = |x: Multivector<G3>| Bivector3::new(x[yz], -x[xz], x[xy]);
        let relative = Even3 {
            scalar: r.scalar(),
            bivector: plane(r),
        };
        let orbit = Rotor3::exp(Bivector3::E12 * self.time);
        let relative = Rotor3::normalize(relative).unwrap_or(Rotor3::IDENTITY);
        Satellite {
            body: RigidBody {
                inertia: INERTIA,
                attitude: orbit * relative,
                momentum: INERTIA.momentum(plane(rate)),
            },
            orbit: 1.0,
            time: self.time,
        }
    }
}
// ANCHOR_END: lagrange

// ANCHOR: hamilton
/// Hamilton: the energy is split into parts that can be solved exactly.
impl Version for Satellite {
    const EVALUATIONS: u32 = 1;

    fn step(self, dt: f64) -> Option<Self> {
        Some(self.step(dt))
    }

    fn satellite(self) -> Satellite {
        self
    }
}

/// The same with the fourth-order pattern of Chapter 17.
#[derive(Clone, Copy)]
struct Fourth(Satellite);

impl Version for Fourth {
    const EVALUATIONS: u32 = 3;

    fn step(self, dt: f64) -> Option<Self> {
        Some(Self(fourth_order_step(self.0, dt, Satellite::step)))
    }

    fn satellite(self) -> Satellite {
        self.0
    }
}
// ANCHOR_END: hamilton

// ANCHOR: run
/// The state at the end of a run, and the largest error of the budget on the way.
struct Outcome {
    end: Satellite,
    drift: f64,
}

/// Lets a version run for some orbits, with a fixed number of evaluations per orbit.
fn run<V: Version>(start: V, orbits: u32, evaluations: u32) -> Option<Outcome> {
    let steps = evaluations / V::EVALUATIONS;
    let dt = TAU / f64::from(steps);
    let budget = start.satellite().budget();
    let (end, drift) =
        (0..orbits * steps).try_fold((start, 0.0), |(at, worst), _| {
            let next = at.step(dt)?;
            let error = (next.satellite().budget() - budget).abs();
            Some((next, f64::max(worst, error)))
        })?;
    let end = end.satellite();
    Some(Outcome { end, drift })
}
// ANCHOR_END: run

// ANCHOR: report
/// The largest drift of the budget during a run, as text.
fn drift<V: Version>(start: V, orbits: u32, evaluations: u32) -> String {
    match run(start, orbits, evaluations) {
        Some(Outcome { drift, .. }) => format!("{drift:.0e}"),
        None => String::from("failed"),
    }
}

/// The error of the attitude after three orbits, in degrees, as text.
fn error<V: Version>(start: V, exact: Satellite, evaluations: u32) -> String {
    match run(start, 3, evaluations) {
        Some(Outcome { end, .. }) => {
            let turn = end.body.attitude.inverse() * exact.body.attitude;
            format!("{:.3}°", turn.log().area().to_degrees())
        }
        None => String::from("failed"),
    }
}

/// One line of the table.
fn report<V: Version>(name: &str, start: V, exact: Satellite) {
    println!(
        "{name:<18} {:>7}  {:>7}    {:>7}",
        error(start, exact, 240),
        error(start, exact, 480),
        drift(start, 10, 240)
    );
}

/// One line about runs of different lengths.
fn long_runs<V: Version>(name: &str, start: V, evaluations: u32, orbits: [u32; 3]) {
    let [a, b, c] = orbits.map(|n| drift(start, n, evaluations));
    println!("{name:<17} {a:>4}   {b:>5}   {c:>5}");
}
// ANCHOR_END: report

/// The state for three angles and their rates.
fn released(position: [f64; 3], velocity: [f64; 3]) -> Lagrange {
    let angles = Coordinates {
        position: Many(position),
        velocity: Many(velocity),
    };
    Lagrange { angles, time: 0.0 }
}

fn main() -> Result<(), &'static str> {
    // ANCHOR: main
    let gentle = released([0.3, 0.2, 0.1], [0.5, 0.2, 0.1]);
    let wild = released([0.0, 0.0, 0.0], [0.1, 2.2, 0.0]);
    for (title, lagrange) in [("a gentle release", gentle), ("over the pole", wild)] {
        let start = lagrange.satellite();
        println!("{title}: budget {:.6}", start.budget());
        println!(
            "from the Lagrangian: {:.6}\n",
            energy(&Angles, lagrange.angles)
        );

        let exact = run(Fourth(start), 3, 30_000).ok_or("no reference")?.end;
        println!("                    error, 3 orbits     drift, 10 orbits");
        println!("evaluations/orbit      240      480        240");
        report("Newton, space", Newton::new(start, Frame::Space), exact);
        report("Newton, body", Newton::new(start, Frame::Body), exact);
        report("Lagrange, angles", lagrange, exact);
        report("Hamilton, split", start, exact);
        report("Hamilton, fourth", Fourth(start), exact);
        println!();
    }
    println!("Lagrange after 20 orbits: {}\n", drift(wild, 20, 240));
    // ANCHOR_END: main

    // ANCHOR: long
    let quiet = released([0.1, 0.05, 0.02], [0.05, 0.02, 0.01]);
    let start = quiet.satellite();
    let [space, body] = [Frame::Space, Frame::Body].map(|f| Newton::new(start, f));
    println!("a quiet release: drift of the budget");
    println!("orbits               1      10     100");
    long_runs("Newton, space", space, 240, [1, 10, 100]);
    long_runs("Newton, body", body, 240, [1, 10, 100]);
    long_runs("Lagrange, angles", quiet, 240, [1, 10, 100]);
    long_runs("Hamilton, split", start, 240, [1, 10, 100]);
    long_runs("Hamilton, fourth", Fourth(start), 240, [1, 10, 100]);
    // ANCHOR_END: long

    // ANCHOR: time
    // An evaluation costs Hamilton's version about seven times as much time.
    println!("\nthe same time: drift of the budget");
    println!("orbits             100    1000   10000");
    long_runs("Newton, body", body, 1680, [100, 1000, 10_000]);
    long_runs("Hamilton, fourth", Fourth(start), 240, [100, 1000, 10_000]);
    // ANCHOR_END: time
    Ok(())
}
