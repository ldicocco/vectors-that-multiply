// harness: run
//! A camera reports its pose ten times per second. How did it move in between?
//!
//! Run with: `cargo run --example ch08_camera_track`

use std::f64::consts::TAU;

use bladeworks::path::{spline, through};
use bladeworks::random::Random;
use bladeworks::rigid::{Line, Motor};
use bladeworks::space::{Bivector3, Rotor3, Vector3};

// ANCHOR: truth
/// The camera is carried around a machine on a circle of 2 m, and it nods a little. The
/// time is in reports, ten per second.
fn truth(time: f64) -> Motor {
    let axis = Line::through(Vector3::default(), Vector3::E3);
    let nod = Rotor3::exp(Bivector3::E31 * (0.1 * (0.25 * time).sin()));
    let arm = Motor::from_parts(nod, Vector3::new(2.0, 0.0, 1.5));
    Motor::exp(axis * (TAU * time / 60.0)) * arm
}

/// What it reports: the pose, with errors of up to 3 mm and 0.17° along each axis.
fn report(random: &mut Random, time: u32) -> Motor {
    let turn = Rotor3::exp(random.vector3().plane() * 3e-4);
    Motor::from_parts(turn, random.vector3() * 3e-4) * truth(time.into())
}
// ANCHOR_END: truth

/// The three ways to find a pose between the reports.
type Way = fn(&[Motor], f64) -> Option<Motor>;

fn in_pieces(poses: &[Motor], time: f64) -> Option<Motor> {
    let i = time.floor();
    let pair = poses.get(i as usize..)?.get(..2)?;
    Some(pair[0].interpolate(pair[1], time - i))
}

fn main() -> Result<(), &'static str> {
    let mut random = Random::new(13);
    let exact: Vec<Motor> = (0..=60).map(|i| truth(i.into())).collect();
    let noisy: Vec<Motor> = (0..=60).map(|i| report(&mut random, i)).collect();
    let ways: [(&str, Way); 4] = [
        ("the motion itself", |_, time| Some(truth(time))),
        ("screw by screw", in_pieces),
        ("through all poses", through),
        ("spline", |poses, time| Some(spline(poses, time)?.pose)),
    ];
    // ANCHOR: compare
    // A point 3 m in front of the camera, where small angles matter.
    let target = Vector3::E1 * -3.0;
    let h = 0.05;
    for (title, poses) in [("exact reports", exact), ("noisy reports", noisy)] {
        println!("{title:18}  error in mm   largest acceleration in m/s²");
        for (name, way) in ways {
            let at = |time| way(&poses, time).map(|pose| pose.place(target));
            let (mut squares, mut strongest) = (0.0, 0.0_f64);
            let times = (40..1160).map(|k| f64::from(k) * h);
            for time in times.clone() {
                let places = (at(time - h), at(time), at(time + h));
                let (Some(a), Some(b), Some(c)) = places else {
                    return Err("this time is outside of the track");
                };
                let error = b - truth(time).place(target);
                squares += error.length_squared();
                // Two steps of `h` reports, and ten reports are a second.
                let acceleration = (a - b * 2.0 + c) * (100.0 / (h * h));
                strongest = strongest.max(acceleration.length());
            }
            let error = (squares / times.len() as f64).sqrt() * 1000.0;
            println!("{name:18} {error:12.2} {strongest:16.1}");
        }
        println!();
    }
    // ANCHOR_END: compare
    Ok(())
}
