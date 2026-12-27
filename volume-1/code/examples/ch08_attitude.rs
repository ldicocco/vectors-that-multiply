// harness: run
//! Turning a satellite: composing, comparing and interpolating rotations.
//!
//! Run with: `cargo run --example ch08_attitude`

use std::f64::consts::{FRAC_PI_2, TAU};

use bladeworks::space::{Bivector3, Even3, Rotor3, Vector3};

fn turn(plane: Bivector3, angle: f64) -> Rotor3 {
    Rotor3::new(plane, angle).expect("the plane is not zero")
}

fn main() {
    // ANCHOR: order
    let yaw = turn(Bivector3::E12, FRAC_PI_2);
    let pitch = turn(Bivector3::E31, FRAC_PI_2);
    let antenna = Vector3::E1;
    println!("yaw, then pitch: {:.1}", (pitch * yaw).rotate(antenna));
    println!("pitch, then yaw: {:.1}", (yaw * pitch).rotate(antenna));

    // Any two rotations make one: here is its plane and its angle.
    let both = (pitch * yaw).log();
    println!(
        "one turn of {:.0}° in the plane {:.3}",
        both.area().to_degrees(),
        { both.normalized().expect("a real turn") }
    );
    // ANCHOR_END: order

    // ANCHOR: slew
    // Turn the antenna from its present direction to a ground station, in five steps.
    let station = Vector3::new(-0.3, 0.8, 0.5);
    let slew = Rotor3::between(antenna, station).expect("not opposite");
    println!("slew by {:.2}°", slew.log().area().to_degrees());
    for step in 0..=4 {
        let attitude = Rotor3::IDENTITY.interpolate(slew, f64::from(step) / 4.0);
        println!("  {:.3}", attitude.rotate(antenna));
    }
    // ANCHOR_END: slew

    // ANCHOR: sign
    let full = turn(Bivector3::E12, TAU);
    let twice = turn(Bivector3::E12, 2.0 * TAU);
    println!("one full turn: {full:.3}, two: {twice:.3}");
    // ANCHOR_END: sign

    // ANCHOR: drift
    // A million small turns: rounding errors change the length, and are repaired.
    let target = Vector3::new(1000.0, 1.0, 2.0);
    let small = Rotor3::between(Vector3::E1, target).expect("not opposite");
    let many = (0..1_000_000).fold(Rotor3::IDENTITY, |sum, _| small * sum);
    let length = Even3::from(many).length_squared().sqrt();
    println!("length after a million turns: 1 {:+.0e}", length - 1.0);
    let repaired = Rotor3::normalize(many.into()).expect("nearly 1");
    let length = Even3::from(repaired).length_squared().sqrt();
    println!(
        "after repair: within 1e-15: {}",
        (length - 1.0).abs() < 1e-15
    );
    // ANCHOR_END: drift
}
