// harness: run
//! A thruster that misses the center of mass, with screws and with two equations.
//!
//! Run with: `cargo run --example ch08_thruster`

use bladeworks::algebra::Pga3;
use bladeworks::mechanics::{Inertia, Motion, RigidBody};
use bladeworks::multivector::Multivector;
use bladeworks::screws::{MovingBody, force_at, pure_torque};
use bladeworks::space::{Rotor3, Vector3};
use bladeworks::versor::Versor;

// ANCHOR: probe
const MASS: f64 = 100.0;
/// Where the thruster is mounted, in meters from the center of mass. It should be on
/// the axis e1, but it is a centimeter off.
const NOZZLE: Vector3 = Vector3::new(-0.5, 0.01, 0.0);
/// The force in newtons, in the frame of the probe.
const THRUST: Vector3 = Vector3::new(5.0, 0.0, 0.0);

/// A box, slowly turning around its long axis.
fn probe() -> RigidBody {
    let inertia = Inertia::of_box(MASS, [1.0, 0.8, 0.6]);
    RigidBody {
        inertia,
        attitude: Rotor3::IDENTITY,
        momentum: inertia.momentum(Vector3::E1.plane() * 0.05),
    }
}
// ANCHOR_END: probe

// ANCHOR: screw
/// The position of the center of mass, and where the axis `e1` of the probe points.
fn place(pose: Versor<Pga3>) -> Option<(Vector3, Vector3)> {
    let image = |x: Vector3| {
        let moved = pose.apply(Multivector::<Pga3>::point(x));
        moved.position().map(Vector3::from)
    };
    let center = image(Vector3::default())?;
    Some((center, image(Vector3::E1)? - center))
}

/// One equation for everything. `coast` is the free motion during one step.
fn with_screws(
    time: f64,
    steps: u32,
    coast: impl Fn(MovingBody, f64) -> MovingBody,
) -> Option<(Vector3, Vector3)> {
    let RigidBody {
        inertia, momentum, ..
    } = probe();
    let start = MovingBody {
        mass: MASS,
        inertia,
        pose: Versor::identity(),
        momentum: pure_torque(momentum),
    };
    // The line along which the thruster pushes, seen from the probe and from space.
    let line = force_at(NOZZLE, THRUST);
    let push = |body: MovingBody| body.pose.apply(line);
    let dt = time / f64::from(steps);
    let end = (0..steps).fold(start, |body, _| {
        let moved = coast(body.kick(push(body), dt / 2.0), dt);
        moved.kick(push(moved), dt / 2.0)
    });
    place(end.pose)
}
// ANCHOR_END: screw

// ANCHOR: naive
/// The midpoint method for all six components at once.
fn naive(body: MovingBody, dt: f64) -> MovingBody {
    let follow = |velocity, dt| MovingBody {
        pose: body.pose * Versor::exp(velocity * dt),
        ..body
    };
    let middle = follow(body.velocity(), dt / 2.0);
    follow(middle.velocity(), dt)
}
// ANCHOR_END: naive

// ANCHOR: split
/// Newton's equation for the center of mass, Euler's equation for the attitude.
fn with_two_equations(time: f64, steps: u32) -> (Vector3, Vector3) {
    let dt = time / f64::from(steps);
    let torque = NOZZLE.wedge(THRUST);
    let start = (Motion::<Vector3>::default(), probe());
    let (center, body) = (0..steps).fold(start, |(center, body), _| {
        let push = |body: RigidBody| body.attitude.rotate(THRUST) / MASS;
        let turned = body.step(dt, |_| torque);
        let moved = center.kick(push(body), dt / 2.0).drift(dt);
        (moved.kick(push(turned), dt / 2.0), turned)
    });
    (center.position, body.attitude.rotate(Vector3::E1))
}
// ANCHOR_END: split

fn main() -> Result<(), &'static str> {
    // ANCHOR: report
    println!("  t          position              the thrust points to");
    for time in [0.0, 20.0, 40.0, 60.0, 80.0] {
        let (center, axis) =
            with_screws(time, 8_000, MovingBody::coast).ok_or("no finite position")?;
        // Rounding before adding 0.0 removes the sign of a tiny negative number.
        let [x, y, z] = <[f64; 3]>::from(center).map(|x| (x * 1e2).round() / 1e2 + 0.0);
        let [a, b, c] = <[f64; 3]>::from(axis).map(|x| (x * 1e3).round() / 1e3 + 0.0);
        println!("{time:3}   {x:7.2} {y:7.2} {z:7.2}   {a:7.3} {b:7.3} {c:7.3}");
    }
    // ANCHOR_END: report

    // ANCHOR: errors
    println!("\nerror of the position after 80 s, in meters");
    println!("steps    two equations    screws    screws, naive");
    let (reference, _) = with_two_equations(80.0, 40_000);
    for steps in [500, 1_000, 2_000] {
        let (two, _) = with_two_equations(80.0, steps);
        let (one, _) =
            with_screws(80.0, steps, MovingBody::coast).ok_or("no finite position")?;
        let (other, _) = with_screws(80.0, steps, naive).ok_or("no finite position")?;
        let [a, b, c] = [two, one, other].map(|x| (x - reference).length());
        println!("{steps:5}    {a:13.4}    {b:6.4}    {c:13.4}");
    }
    // ANCHOR_END: errors
    Ok(())
}
