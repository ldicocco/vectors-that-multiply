// harness: run
//! A top with gravity: a splitting step against Runge-Kutta, and the sleeping top.
//!
//! Run with: `cargo run --example ch18_heavy_top`

use bladeworks::mechanics::{Inertia, RigidBody, rk4_step};
use bladeworks::space::{Bivector3, Even3, Rotor3, Vector3};
use std::ops::{Add, Mul};

// ANCHOR: top
/// The moments for turning about the tip, and mass times gravity times distance.
const INERTIA: Inertia = Inertia {
    yz: 1.0,
    zx: 1.0,
    xy: 0.5,
};
const PULL: f64 = 1.0;

/// The torque of the weight, seen from the top. Its axis is `e3` in its own frame.
fn torque(attitude: Rotor3) -> Bivector3 {
    let up = attitude.inverse().rotate(Vector3::E3);
    up.wedge(Vector3::E3) * PULL
}

/// The energy, and the part of the angular momentum in the horizontal plane.
fn conserved(top: RigidBody) -> [f64; 2] {
    let height = top.attitude.rotate(Vector3::E3).z;
    [top.energy() + PULL * height, top.space_momentum().xy]
}
// ANCHOR_END: top

// ANCHOR: general
/// The same state as plain numbers that can be added and scaled.
#[derive(Clone, Copy)]
struct Numbers {
    attitude: Even3,
    momentum: Bivector3,
}

impl Add for Numbers {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            attitude: self.attitude + rhs.attitude,
            momentum: self.momentum + rhs.momentum,
        }
    }
}

impl Mul<f64> for Numbers {
    type Output = Self;

    fn mul(self, s: f64) -> Self {
        Self {
            attitude: self.attitude * s,
            momentum: self.momentum * s,
        }
    }
}

/// One step of Runge-Kutta, normalized afterwards.
fn general_step(top: RigidBody, dt: f64) -> Option<RigidBody> {
    let start = Numbers {
        attitude: Even3::from(top.attitude),
        momentum: top.momentum,
    };
    let end = rk4_step(start, dt, |Numbers { attitude, momentum }| {
        let rate = INERTIA.rate(momentum);
        // The state between two steps is not exactly a rotor.
        let turned = Rotor3::normalize(attitude).unwrap_or(top.attitude);
        Numbers {
            attitude: attitude * rate * -0.5,
            momentum: rate.commutator(momentum) + torque(turned),
        }
    });
    Some(RigidBody {
        attitude: Rotor3::normalize(end.attitude)?,
        momentum: end.momentum,
        ..top
    })
}
// ANCHOR_END: general

/// A top with this tilt that spins with this rate around its own axis.
fn spinning(tilt: f64, spin: f64) -> RigidBody {
    RigidBody {
        inertia: INERTIA,
        attitude: Rotor3::exp(Bivector3::E23 * tilt),
        momentum: INERTIA.momentum(Bivector3::E12 * spin),
    }
}

fn main() -> Result<(), &'static str> {
    // ANCHOR: compare
    let start = spinning(1.0, 6.0);
    let [energy, vertical] = conserved(start);
    println!("largest errors      splitting              Runge-Kutta 4");
    println!("     time       energy  momentum        energy  momentum");
    let (mut split, mut general) = (start, start);
    let mut largest = [0.0_f64; 4];
    let mut done = 0;
    for time in [10_u32, 100, 1_000, 10_000] {
        // Two torques for a splitting step, four for Runge-Kutta.
        for _ in 10 * done..10 * time {
            split = split.step(0.05, torque);
            split = split.step(0.05, torque);
            general = general_step(general, 0.1).ok_or("the attitude vanished")?;
            // Both have advanced by 0.1, with four torques each.
            let [a, b, c, d] = largest;
            let [e1, m1] = conserved(split);
            let [e2, m2] = conserved(general);
            largest = [
                a.max((e1 - energy).abs()),
                b.max((m1 - vertical).abs()),
                c.max((e2 - energy).abs()),
                d.max((m2 - vertical).abs()),
            ];
        }
        done = time;
        let text = largest.map(|x| match x {
            x if x < 1e-9 => String::from("ok"),
            x => format!("{x:.0e}"),
        });
        let [a, b, c, d] = text;
        println!("{time:9}       {a:>6}  {b:>8}        {c:>6}  {d:>8}");
    }
    // ANCHOR_END: compare

    // ANCHOR: sleeping
    let critical = (4.0 * PULL * INERTIA.yz).sqrt() / INERTIA.xy;
    println!("\ncritical spin: {critical:.2}");
    println!("spin    largest tilt, from a tilt of 1°");
    for spin in [3.0, 3.8, 4.2, 5.0] {
        let start = spinning(1_f64.to_radians(), spin);
        let steps =
            std::iter::successors(Some(start), |top| Some(top.step(0.01, torque)));
        let lowest = steps
            .take(10_000)
            .map(|top| top.attitude.rotate(Vector3::E3).z)
            .fold(1.0, f64::min);
        println!("{spin:4}    {:6.1}°", lowest.acos().to_degrees());
    }
    // ANCHOR_END: sleeping
    Ok(())
}
