// harness: run
//! Two laser scans of the same part, from two sides, are laid on top of each other.
//!
//! Run with: `cargo run --example ch10_two_scans`

use bladeworks::fit::{Pair, Sample, closest_pairs, toward_planes, toward_points};
use bladeworks::mesh::{Mesh, area};
use bladeworks::random::Random;
use bladeworks::rigid::Motor;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

type Step = fn(&[Pair]) -> Option<Motor>;

// ANCHOR: scan
/// A steel bracket in millimeters: a base with a wall, a pin and a beveled edge. Negative
/// inside.
fn depth(p: Vector3) -> f64 {
    let block = |low: [f64; 3], high: [f64; 3]| {
        let p: [f64; 3] = p.into();
        let outside = (0..3).map(|i| (low[i] - p[i]).max(p[i] - high[i]));
        outside.fold(f64::MIN, f64::max)
    };
    let wall = block([0.0, 0.0, 0.0], [12.0, 50.0, 40.0]);
    let base = block([0.0, 0.0, 0.0], [80.0, 50.0, 12.0]);
    let bevel = (p.x + p.y + p.z - 124.0) / 3.0_f64.sqrt();
    let pin = (p.x - 45.0).hypot(p.y - 25.0) - 11.0;
    wall.min(base.max(bevel)).min(pin.max(p.z - 30.0).max(-p.z))
}

/// What a scanner sees from a direction: points on the triangles that face it.
fn scan(random: &mut Random, part: &Mesh, from: Vector3, count: usize) -> Vec<Sample> {
    let visible: Vec<_> = part
        .faces()
        .filter_map(|face| Some((face, area(face).dual().normalized()?)))
        .filter(|(_, normal)| normal.dot(from) > 0.0)
        .collect();
    (0..count)
        .map(|_| {
            let index = random.between(0.0, visible.len() as f64) as usize;
            let ([a, b, c], normal) = visible[index];
            let (s, t) = (random.between(0.0, 1.0), random.between(0.0, 1.0));
            let place = a + (b - a) * (s * (1.0 - t)) + (c - a) * (s * t);
            Sample {
                place: place + random.normal3() * 0.05,
                normal,
            }
        })
        .collect()
}
// ANCHOR_END: scan

/// How far the corners of the base are from their right places, at most.
fn error(motion: Motor) -> f64 {
    let corners = [(0.0, 0.0), (80.0, 0.0), (0.0, 50.0), (80.0, 50.0)];
    corners
        .map(|(x, y)| Vector3::new(x, y, 0.0))
        .map(|corner| (motion.place(corner) - corner).length())
        .into_iter()
        .fold(0.0, f64::max)
}

fn main() -> Result<(), &'static str> {
    let part = Mesh::of_solid(
        depth,
        [
            Vector3::new(-5.0, -5.0, -5.0),
            Vector3::new(85.0, 55.0, 45.0),
        ],
        [45, 30, 25],
    );
    // ANCHOR: runs
    let mut random = Random::new(3);
    let model = scan(&mut random, &part, Vector3::new(1.0, 1.0, 1.0), 1500);
    let other: Vec<Vector3> =
        scan(&mut random, &part, Vector3::new(1.0, -0.4, 1.0), 300)
            .iter()
            .map(|sample| sample.place)
            .collect();
    println!("error in mm                         after 5 rounds       20       80");
    for degrees in [5.0, 20.0, 40.0, 80.0_f64] {
        // The second scanner stands somewhere else, and nobody knows exactly where.
        let turn = Bivector3::new(0.48, 0.64, 0.6) * degrees.to_radians();
        let start = Motor::from_parts(Rotor3::exp(turn), Vector3::new(4.0, -3.0, 2.0));
        let steps: [(&str, Step); 2] =
            [("points", toward_points), ("planes", toward_planes)];
        for (name, step) in steps {
            for share in [1.0, 0.7] {
                let percent = share * 100.0;
                print!("start {degrees:2.0}° wrong, {name}, {percent:3.0}% of pairs");
                let mut motion = start;
                for round in 1..=80 {
                    let pairs = closest_pairs(&other, &model, motion, share);
                    motion = step(&pairs).ok_or("the pairs leave it open")? * motion;
                    if [5, 20, 80].contains(&round) {
                        print!(" {:8.2}", error(motion));
                    }
                }
                println!();
            }
        }
    }
    // ANCHOR_END: runs
    Ok(())
}
