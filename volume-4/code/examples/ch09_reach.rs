// harness: run
//! Which angles bring the tool of a robot arm to a given pose?
//!
//! Run with: `cargo run --example ch09_reach`

use std::array;
use std::f64::consts::{PI, TAU};

use bladeworks::least_squares::LeastSquares;
use bladeworks::linkage::Arm;
use bladeworks::random::Random;
use bladeworks::rigid::{Line, Motor};
use bladeworks::space::Vector3;
use volume_4::workshop::arm;

/// Angles in whole degrees.
fn degrees(angles: [f64; 6]) -> String {
    angles.map(|a| format!("{:5.0}", a.to_degrees())).join(" ")
}

// ANCHOR: closed
/// All ways to reach a pose, for the arm of `workshop`, whose last three axes meet.
fn all_ways(arm: &Arm<6>, goal: Motor) -> Vec<[f64; 6]> {
    let (upper, fore) = (0.6, 0.5);
    let motion = goal * arm.tool.inverse();
    // The last three joints do not move the point in which their axes meet.
    let wrist = motion.place(Vector3::new(0.6, 0.0, 1.0));
    let mut ways = Vec::new();
    for (turn, distance) in
        [(0.0, wrist.x.hypot(wrist.y)), (PI, -wrist.x.hypot(wrist.y))]
    {
        let base = wrist.y.atan2(wrist.x) + turn;
        // Now everything is in a vertical plane: a triangle with three known sides.
        let (out, up) = (distance - 0.1, wrist.z - 0.4);
        let sine =
            (upper * upper + fore * fore - out * out - up * up) / (2.0 * upper * fore);
        if sine.abs() > 1.0 {
            continue;
        }
        for elbow in [sine.asin(), PI - sine.asin()] {
            let (sin, cos) = elbow.sin_cos();
            let shoulder = out.atan2(up) - (fore * cos).atan2(upper - fore * sin);
            // What is left to do is a rotation, for three axes along e1, e2 and e1.
            let first = arm.motions([base, shoulder, elbow, 0.0, 0.0, 0.0])[2];
            let rest = (first.inverse() * motion).rotor();
            let forward = rest.rotate(Vector3::E1);
            let roll = forward.y.atan2(-forward.z);
            let bend = forward.y.hypot(forward.z).atan2(forward.x);
            for (roll, bend) in [(roll, bend), (roll + PI, -bend)] {
                let so_far = arm.motions([base, shoulder, elbow, roll, bend, 0.0])[4];
                let last = (so_far.inverse() * motion).log().direction.x;
                let angles = [base, shoulder, elbow, roll, bend, last];
                ways.push(angles.map(|a| a - TAU * (a / TAU).round()));
            }
        }
    }
    ways
}
// ANCHOR_END: closed

fn main() -> Result<(), &'static str> {
    let arm = arm();
    let bent = [0.0, 0.3, 0.3, 0.0, 0.8, 0.0];
    // ANCHOR: axes
    let angles = [0.5, 0.4, 0.2, 0.6, 0.9, -0.3];
    let tool = arm.pose(angles).origin();
    println!("tool at {tool:.3}");
    println!("joint   axis                     velocity of the tool for 1 rad/s");
    for (i, axis) in arm.axes_now(angles).into_iter().enumerate() {
        let row = |v: Vector3| format!("{:6.3} {:6.3} {:6.3}", v.x, v.y, v.z);
        println!(
            "{:5}   {}     {}",
            i + 1,
            row(axis.direction),
            row(axis.velocity_of(tool))
        );
    }
    // ANCHOR_END: axes

    // ANCHOR: search
    let mut random = Random::new(14);
    let goals: Vec<Motor> = (0..1000)
        .map(|_| arm.pose(array::from_fn(|_| random.between(-2.0, 2.0))))
        .collect();
    let found: Vec<u32> = goals
        .iter()
        .filter_map(|&goal| Some(arm.reach(goal, bent)?.1))
        .collect();
    let mean = f64::from(found.iter().sum::<u32>()) / found.len() as f64;
    // Rounded: at the edge of the reach, the last digits of the computer can decide.
    let share = 100.0 * found.len() as f64 / goals.len() as f64;
    println!("\nfound {share:.0}% of 1000 poses, in {mean:.0} steps on average");
    // ANCHOR_END: search

    let goal = arm.pose(angles);
    let (searched, _) = arm.reach(goal, bent).ok_or("the pose can be reached")?;
    println!("\nsearch:  {}", degrees(searched));
    println!("all ways to the same pose:");
    let close = |a: Motor, b: Motor| {
        let rest = (a * b.inverse()).log();
        rest.direction.length().max(rest.moment.length()) < 1e-9
    };
    for way in all_ways(&arm, goal) {
        println!("         {}   {}", degrees(way), close(arm.pose(way), goal));
    }

    // ANCHOR: singular
    println!(
        "\nbend of the wrist   fastest joint, to move the tool sideways with 0.1 m/s"
    );
    for bend in [45.0, 15.0, 5.0, 1.0_f64] {
        let angles = [0.0, 0.4, 0.2, 0.0, bend.to_radians(), 0.0];
        let tool = arm.pose(angles).origin();
        // A translation: a line at infinity.
        let wanted = Line {
            direction: Vector3::default(),
            moment: Vector3::E2 * 0.1,
        };
        let mut equations = LeastSquares::new(6);
        let axes = arm.axes_now(angles);
        for e in [Vector3::E1, Vector3::E2, Vector3::E3] {
            let turn: Vec<_> = (0..6).map(|i| (i, axes[i].direction.dot(e))).collect();
            equations.add(&turn, 0.0);
            let shift = |i: usize| axes[i].velocity_of(tool).dot(e);
            let shift: Vec<_> = (0..6).map(|i| (i, shift(i))).collect();
            equations.add(&shift, wanted.velocity_of(tool).dot(e));
        }
        let rates = equations.solve(0.0).ok_or("two axes coincide")?;
        let fastest = rates.iter().fold(0.0_f64, |max, rate| max.max(rate.abs()));
        println!("{bend:14.0}°   {:8.1}° per second", fastest.to_degrees());
    }
    // ANCHOR_END: singular
    Ok(())
}
