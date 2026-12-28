// harness: run
//! A probe between two poses: along a screw, and with its tip on a straight line.
//!
//! Run with: `cargo run --example ch08_screw_path`, and for the times with
//! `cargo run --release --example ch08_screw_path times`

use std::hint::black_box;

use bladeworks::path::straight;
use bladeworks::random::Random;
use bladeworks::rigid::{Line, Motor};
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use volume_4::timing;

fn main() -> Result<(), &'static str> {
    // ANCHOR: poses
    // The frame of the arm's flange in two reports, in millimeters. The probe is mounted on
    // it, and its tip is 150 mm away.
    let turn = |plane, degrees: f64| Rotor3::exp(plane * f64::to_radians(degrees));
    let start = Motor::from_parts(Rotor3::IDENTITY, Vector3::new(400.0, 0.0, 300.0));
    let end = Motor::from_parts(
        turn(Bivector3::E12, 100.0) * turn(Bivector3::E23, 20.0),
        Vector3::new(250.0, 420.0, 360.0),
    );
    let tip = Vector3::E3 * -150.0;
    // ANCHOR_END: poses

    // ANCHOR: screw
    let screw = (end * start.inverse()).log();
    let (angle, axis) = (screw.direction.length(), screw.foot().ok_or("no axis")?);
    let slide = screw.pitch().ok_or("no axis")? * angle;
    println!("turn by {:.1}°, slide by {slide:.1} mm", angle.to_degrees());
    println!("axis:  {:.3}", screw.direction / angle);
    println!("  through {axis:.1}");
    // ANCHOR_END: screw

    println!("\ntime   tip, on the screw           tip, straight              apart");
    let at = |t: f64| [start.interpolate(end, t), straight([start, end], tip, t)];
    for k in 0..=4 {
        let t = f64::from(k) / 4.0;
        let [a, b] = at(t).map(|pose| pose.place(tip));
        let row = |p: Vector3| format!("{:7.1} {:7.1} {:7.1}", p.x, p.y, p.z);
        println!(
            "{t:4.2}  {}   {}   {:6.1}",
            row(a),
            row(b),
            (a - b).length()
        );
    }

    // ANCHOR: observers
    // Two programs move the same body on "the straight way". One of them knows the flange,
    // the other one the tip.
    let halfway = |point: Vector3| straight([start, end], point, 0.5).place(tip);
    let apart = halfway(Vector3::default()) - halfway(tip);
    println!(
        "\ntip halfway, from two straight ways: {:.1} mm apart",
        apart.length()
    );
    // ANCHOR_END: observers

    // ANCHOR: matrices
    // The mean of the matrices.
    let [a, b] = [start, end].map(Motor::to_matrix);
    let mean = |i: usize, j: usize| (a[i][j] + b[i][j]) / 2.0;
    let column = |j: usize| Vector3::new(mean(0, j), mean(1, j), mean(2, j));
    let lengths = [0, 1, 2].map(|j| column(j).length());
    println!("mean of the matrices: a cube has the edges {lengths:.3?}");
    // ANCHOR_END: matrices

    // ANCHOR: blend
    println!("\nangle   blend at one quarter, compared with the screw");
    for degrees in [5.0, 20.0, 60.0, 120.0, 170.0] {
        let step = Motor::exp(
            Line::through(axis, screw.direction / angle) * f64::to_radians(degrees),
        );
        let end = step * start;
        let blend =
            Motor::blend([(0.75, start), (0.25, end)]).ok_or("opposite poses")?;
        let rest = (blend * start.interpolate(end, 0.25).inverse()).log();
        println!(
            "{degrees:4.0}°   {:6.3}°",
            rest.direction.length().to_degrees()
        );
    }
    // ANCHOR_END: blend

    if timing::wanted() {
        times();
    }
    Ok(())
}

fn times() {
    let mut random = Random::new(12);
    let poses: Vec<Motor> = (0..1000)
        .map(|_| {
            let rotor = Rotor3::exp(random.vector3().plane() * 0.1);
            Motor::from_parts(rotor, random.vector3())
        })
        .collect();
    let pairs = || poses.iter().copied().zip(poses.iter().copied().rev());
    let run = |name: &str, between: fn(Motor, Motor) -> Motor| {
        let time = timing::measure(poses.len(), || {
            pairs().for_each(|(a, b)| {
                black_box(between(a, b));
            });
        });
        eprintln!("{name:20} {time}");
    };
    run("screw", |a, b| a.interpolate(b, 0.3));
    run("straight", |a, b| straight([a, b], Vector3::E1, 0.3));
    run("blend", |a, b| {
        Motor::blend([(0.7, a), (0.3, b)]).unwrap_or(a)
    });
}
