// harness: run
//! How exactly is the camera mounted on the hand of the robot?
//!
//! Run with: `cargo run --example ch10_hand_eye`

use std::f64::consts::TAU;

use bladeworks::fit::hand_from_camera;
use bladeworks::random::Random;
use bladeworks::rigid::Motor;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

/// A motion with typical errors in radians and in millimeters.
fn error(random: &mut Random, angle: f64, shift: f64) -> Motor {
    let turn = Rotor3::exp(random.normal3().plane() * angle);
    Motor::from_parts(turn, random.normal3() * shift)
}

// ANCHOR: views
/// Poses of the hand, as the robot reports them, and of a board, as the camera sees it.
/// The camera looks at the board from half a meter, tilted by up to `tilt` radians.
fn views(
    random: &mut Random,
    mounting: Motor,
    tilt: f64,
    count: u32,
) -> Vec<[Motor; 2]> {
    let base_from_board = Motor::translation(Vector3::new(600.0, 100.0, 0.0));
    (0..count)
        .map(|i| {
            // The tilt goes once around, and the camera also turns about its view.
            let toward = TAU * f64::from(i) / f64::from(count);
            let tilted = Bivector3::E23 * toward.cos() + Bivector3::E31 * toward.sin();
            let look = Rotor3::exp(Bivector3::E12 * random.between(-tilt, tilt))
                * Rotor3::exp(tilted * (tilt * random.between(0.5, 1.0)));
            let board_from_camera =
                Motor::from(look) * Motor::translation(Vector3::E3 * -500.0);
            let hand = base_from_board * board_from_camera * mounting.inverse();
            [
                error(random, 1e-4, 0.05) * hand,
                error(random, 3e-4, 0.1) * board_from_camera.inverse(),
            ]
        })
        .collect()
}
// ANCHOR_END: views

fn main() -> Result<(), &'static str> {
    let mut random = Random::new(7);
    // ANCHOR: runs
    let mounting = Motor::from_parts(
        Rotor3::exp(Bivector3::new(0.2, -0.1, 1.5)),
        Vector3::new(60.0, 5.0, 40.0),
    );
    println!("tilt   poses   error of the mounting: in degrees   in mm");
    for (tilt, count) in [(5.0, 10), (15.0, 10), (40.0, 10), (40.0, 4), (40.0, 40)] {
        let (mut angles, mut shifts) = (0.0, 0.0);
        let runs = 200;
        for _ in 0..runs {
            let views = views(&mut random, mounting, f64::to_radians(tilt), count);
            let found = hand_from_camera(&views).ok_or("all axes are parallel")?;
            let rest = mounting.inverse() * found;
            angles += rest.rotor().log().area().to_degrees().powi(2);
            shifts += rest.origin().length_squared();
        }
        let [angle, shift] = [angles, shifts].map(|sum| (sum / f64::from(runs)).sqrt());
        println!("{tilt:3.0}°   {count:5}   {angle:30.3}   {shift:9.2}");
    }
    // ANCHOR_END: runs
    Ok(())
}
