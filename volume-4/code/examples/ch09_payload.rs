// harness: run
//! The torques in the joints of a robot arm that lifts a part.
//!
//! Run with: `cargo run --example ch09_payload`

use std::array;

use bladeworks::linkage::Movement;
use bladeworks::rigid::{Join, Line, Point};
use bladeworks::space::Vector3;
use volume_4::workshop::{arm, links};

const GRAVITY: Vector3 = Vector3::new(0.0, 0.0, -9.81);

fn row(torques: [f64; 6]) -> String {
    torques.map(|t| format!("{:8.2}", t + 0.0)).join("")
}

fn main() {
    let (arm, links) = (arm(), links());
    println!("torques in N m         1       2       3       4       5       6");
    // ANCHOR: hold
    let still = |angles: [f64; 6]| Movement {
        angles,
        rates: [0.0; 6],
        accelerations: [0.0; 6],
    };
    let reaching = [0.0, 1.2, -0.6, 0.0, 0.5, 0.0];
    // The weight of a part of 3 kg pulls at the tool.
    let part = |angles: [f64; 6]| {
        let tool = Point::from(arm.pose(angles).origin());
        tool.join(Point::direction(GRAVITY * 3.0))
    };
    let empty = arm.torques(&links, &still(reaching), GRAVITY, Line::default());
    let loaded = arm.torques(&links, &still(reaching), GRAVITY, part(reaching));
    println!("empty          {}", row(empty));
    println!("with 3 kg      {}", row(loaded));
    // ANCHOR_END: hold

    // ANCHOR: potential
    let height = |angles: [f64; 6]| -> f64 {
        let motions = arm.motions(angles).into_iter().zip(&links);
        let weights =
            motions.map(|(motion, link)| link.mass * (motion * link.frame).origin().z);
        weights.sum::<f64>() + 3.0 * arm.pose(angles).origin().z
    };
    let slopes = array::from_fn(|i| {
        let moved = |by: f64| {
            let mut angles = reaching;
            angles[i] += by;
            9.81 * height(angles)
        };
        (moved(1e-4) - moved(-1e-4)) / 2e-4
    });
    println!("from energy    {}", row(slopes));
    // ANCHOR_END: potential

    // ANCHOR: lift
    // From one pose to another in 0.8 s, starting and ending at rest.
    let (from, to) = (reaching, [1.5, 0.1, -0.2, 0.5, 0.9, -1.0]);
    let duration = 0.8;
    let movement = |time: f64| {
        let t = time / duration;
        let way = t * t * t * (10.0 - t * (15.0 - 6.0 * t));
        let rate = 30.0 * (t * (1.0 - t)).powi(2) / duration;
        let acceleration =
            60.0 * t * (1.0 - t) * (1.0 - 2.0 * t) / (duration * duration);
        let times = |x: f64| array::from_fn(|i| (to[i] - from[i]) * x);
        Movement {
            angles: array::from_fn(|i| from[i] + (to[i] - from[i]) * way),
            rates: times(rate),
            accelerations: times(acceleration),
        }
    };
    let (mut work, mut largest) = (0.0, [0.0_f64; 6]);
    let steps = 1000;
    for k in 0..steps {
        let now = movement(duration * (f64::from(k) + 0.5) / f64::from(steps));
        let torques = arm.torques(&links, &now, GRAVITY, Line::default());
        let power: f64 = torques.iter().zip(now.rates).map(|(t, w)| t * w).sum();
        work += power * duration / f64::from(steps);
        for (max, torque) in largest.iter_mut().zip(torques) {
            *max = max.max(torque.abs());
        }
    }
    println!("fast, largest  {}", row(largest));
    // ANCHOR_END: lift
    let empty_height = |angles| height(angles) - 3.0 * arm.pose(angles).origin().z;
    let lifted = 9.81 * (empty_height(to) - empty_height(from));
    println!(
        "\nwork of the joints: {work:.3} J, change of the potential energy: {lifted:.3} J"
    );
}
