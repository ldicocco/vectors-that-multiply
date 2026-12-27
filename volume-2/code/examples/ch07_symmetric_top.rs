// harness: run
//! The free motion of a body with an axis of symmetry is a product of two rotations.
//!
//! Run with: `cargo run --example ch07_symmetric_top`

use bladeworks::mechanics::{Inertia, RigidBody};
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use std::f64::consts::TAU;

// ANCHOR: formula
/// The attitude after a time, if the moments `yz` and `zx` are equal.
fn exact(start: RigidBody, time: f64) -> Rotor3 {
    let Inertia { yz: a, xy: c, .. } = start.inertia;
    let precession = start.space_momentum() / a;
    let in_body = Bivector3::E12 * (start.rate().xy * (1.0 - c / a));
    Rotor3::exp(precession * time) * start.attitude * Rotor3::exp(in_body * time)
}
// ANCHOR_END: formula

fn main() {
    // ANCHOR: compare
    let start = RigidBody {
        inertia: Inertia {
            yz: 1.0,
            zx: 1.0,
            xy: 1.6,
        },
        attitude: Rotor3::exp(Bivector3::E23 * 0.4),
        momentum: Bivector3::new(0.5, 0.3, 2.0),
    };
    println!("after 10 units of time");
    for steps in [100, 1_000, 10_000] {
        let dt = 10.0 / f64::from(steps);
        let stepped = (0..steps).fold(start, |body, _| body.free_step(dt));
        let rest = stepped.attitude * exact(start, 10.0).inverse();
        println!(
            "{steps:6} steps: angle between both {:.0e}",
            rest.log().area()
        );
    }
    // ANCHOR_END: compare

    // ANCHOR: plate
    // A thin plate: turning in its own plane has twice the inertia of tumbling.
    let inertia = Inertia {
        yz: 1.0,
        zx: 1.0,
        xy: 2.0,
    };
    // One turn per second in its plane, and a slight wobble.
    let plate = RigidBody {
        inertia,
        attitude: Rotor3::IDENTITY,
        momentum: inertia.momentum(Bivector3::new(0.1, 0.0, TAU)),
    };
    println!("\ntime   mark on the rim   tilt of the plate against the plane of L");
    let level = plate
        .space_momentum()
        .dual()
        .normalized()
        .unwrap_or(Vector3::E3);
    for eighth in 0..=8 {
        let time = f64::from(eighth) / 8.0;
        let attitude = exact(plate, time);
        let mark = attitude.rotate(Vector3::E1);
        let angle = mark.y.atan2(mark.x).to_degrees().rem_euclid(360.0);
        // Where the normal of the plate leans to.
        let lean = attitude.rotate(Vector3::E3) - level;
        let toward = lean.y.atan2(lean.x).to_degrees().rem_euclid(360.0);
        println!("{time:.3}       {angle:5.1}°           leans to {toward:5.1}°");
    }
    // ANCHOR_END: plate
}
