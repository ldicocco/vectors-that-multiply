// harness: run
//! A surveying instrument on its tripod, once with types and once with the engine.
//!
//! Run with: `cargo run --example ch02_typed_motions`

use bladeworks::algebra::Pga3;
use bladeworks::random::Random;
use bladeworks::rigid::{Join, Line, Meet, Motor, Plane, Point};
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use bladeworks::{Approx, Multivector, Versor};

type M = Multivector<Pga3>;

fn main() -> Result<(), &'static str> {
    let turn = |plane, degrees: f64| {
        Rotor3::new(plane, degrees.to_radians()).ok_or("this plane is not zero")
    };
    // ANCHOR: survey
    // The tripod stands at (12, 5), and its head is not quite level.
    let tilt = turn(Bivector3::E31, 1.5)?;
    let tripod = Motor::from_parts(tilt, Vector3::new(12.0, 5.0, 0.0));
    // The instrument sits 1.6 m above the foot. It is turned by 30°, then aimed up by
    // 4°.
    let bearing = Motor::from(turn(Bivector3::E12, 30.0)?);
    let elevation = Motor::from(turn(Bivector3::E31, -4.0)?);
    let instrument =
        tripod * Motor::translation(Vector3::E3 * 1.6) * bearing * elevation;

    // It looks along its first axis. Where does the line of sight hit the wall?
    let sight = instrument.apply(Line::through(Vector3::default(), Vector3::E1));
    let wall = Plane::through(Vector3::E1 * 20.0, Vector3::E1);
    let mark = wall.meet(sight);
    // How far is the corner of the building from the line of sight?
    let corner = Point::new(20.0, 10.0, 3.0);
    let miss = sight.join(corner).normal.length();
    // ANCHOR_END: survey
    let place = mark.position().ok_or("the line of sight misses the wall")?;
    println!("mark on the wall     {place:.4}");
    println!("corner, off by       {miss:.4}");

    // ANCHOR: engine
    let tripod = Versor::<Pga3>::translation([12.0, 5.0, 0.0]) * Versor::from(tilt);
    let head = Versor::<Pga3>::translation([0.0, 0.0, 1.6]);
    let [bearing, elevation] = [bearing, elevation].map(Versor::from);
    let instrument = tripod * head * bearing * elevation;
    // The axis `e1` is the line in which the planes `e2` and `e3` meet.
    let sight = instrument.apply(M::basis(2) * M::basis(3));
    let wall = M::plane(1.0, 0.0, 0.0, -20.0);
    let again = wall.wedge(sight);
    // ANCHOR_END: engine
    println!("the engine agrees    {}", again.is_close(&mark.into()));

    // ANCHOR: random
    let mut random = Random::new(3);
    let mut worst = 0.0_f64;
    for _ in 0..10_000 {
        let rotor = Rotor3::exp(random.vector3().plane() * 0.3);
        let motor = Motor::from_parts(rotor, random.vector3());
        let line = Line::through(random.vector3(), random.vector3());
        let slow = Versor::from(motor).apply(line.into());
        worst = worst.max(slow.deviation(&motor.apply(line).into()));
    }
    println!(
        "largest difference   {}",
        if worst < 1e-12 {
            "below 1e-12"
        } else {
            "large"
        }
    );
    // ANCHOR_END: random

    println!("\nbytes      typed   engine");
    let engine = size_of::<M>();
    for (name, typed) in [
        ("plane", size_of::<Plane>()),
        ("line", size_of::<Line>()),
        ("point", size_of::<Point>()),
        ("motor", size_of::<Motor>()),
    ] {
        println!("{name:9} {typed:6} {engine:8}");
    }
    Ok(())
}
