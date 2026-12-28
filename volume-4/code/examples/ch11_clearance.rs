// harness: run
//! Does the arm bump into something on its way?
//!
//! Run with: `cargo run --example ch11_clearance`

use std::array;

use bladeworks::mesh::{Cluster, Mesh};
use bladeworks::round::Capsule;
use bladeworks::space::Vector3;
use volume_4::workshop::hull_at;

// ANCHOR: scene
/// What stands around the arm: a post, and a housing on a table.
struct Scene {
    post: Capsule,
    housing: Cluster,
}

impl Scene {
    /// The width of the narrowest gap between the arm and the rest.
    fn clearance(&self, angles: [f64; 6]) -> f64 {
        let hull = hull_at(angles);
        let to_post = hull.map(|part| part.clearance(self.post));
        // The housing has thousands of triangles. Ask it for some balls on the arm.
        let to_housing = hull.map(
            |Capsule {
                 ends: [a, b],
                 radius,
             }| {
                let ball = |t: f64| self.housing.distance(a + (b - a) * t).0;
                // Between two balls, the distance can be smaller by half of their
                // spacing.
                let steps = 16;
                let nearest = (0..=steps)
                    .map(|k| ball(f64::from(k) / f64::from(steps)))
                    .fold(f64::INFINITY, f64::min);
                nearest - radius - (b - a).length() / f64::from(2 * steps)
            },
        );
        to_post
            .into_iter()
            .chain(to_housing)
            .fold(f64::INFINITY, f64::min)
    }
}
// ANCHOR_END: scene

/// A path from a position to another one, drawn toward a third one in the middle.
#[derive(Clone, Copy)]
struct Path([[f64; 6]; 3]);

impl Path {
    /// The angles for a time between 0 and 1: a Bézier curve.
    fn at(self, t: f64) -> [f64; 6] {
        let mix = |a: f64, b: f64| a + (b - a) * t;
        let Self([from, middle, to]) = self;
        array::from_fn(|i| mix(mix(from[i], middle[i]), mix(middle[i], to[i])))
    }
}

// ANCHOR: check
/// Follows a path without missing anything. Returns the number of positions and the
/// narrowest gap among them, or the time at which the arm touches something.
fn check(scene: &Scene, path: Path) -> Result<(u32, f64), f64> {
    // How far can a point of the arm be from the axis of each joint, in meters?
    let reach = [1.4, 1.3, 0.7, 0.2, 0.2, 0.0];
    let Path([from, middle, to]) = path;
    let fastest = |i: usize| {
        // The rates of a Bézier curve lie between those of its two sides.
        2.0 * (middle[i] - from[i]).abs().max((to[i] - middle[i]).abs())
    };
    let speed: f64 = reach.iter().enumerate().map(|(i, r)| fastest(i) * r).sum();
    let (mut time, mut steps, mut narrowest) = (0.0, 0, f64::INFINITY);
    while time < 1.0 {
        let gap = scene.clearance(path.at(time));
        if gap < 1e-3 {
            return Err(time);
        }
        narrowest = narrowest.min(gap);
        steps += 1;
        // Nothing can cross the gap before this moment.
        time += gap / speed;
    }
    Ok((steps, narrowest))
}
// ANCHOR_END: check

fn main() -> Result<(), &'static str> {
    // A round housing with a flange, in meters.
    let depth = |p: Vector3| {
        let (x, y, z) = (p.x - 0.55, p.y + 0.05, p.z);
        let body = (x.hypot(y) - 0.12).max(z - 0.30);
        let flange = (x.hypot(y) - 0.18).max((z - 0.28).abs() - 0.02);
        body.min(flange).max(-z)
    };
    let mesh = Mesh::of_solid(
        depth,
        [Vector3::new(0.3, -0.3, -0.03), Vector3::new(0.8, 0.2, 0.35)],
        [50, 50, 40],
    );
    let scene = Scene {
        post: Capsule {
            ends: [Vector3::new(0.45, 0.45, 0.0), Vector3::new(0.45, 0.45, 1.3)],
            radius: 0.03,
        },
        housing: Cluster::from(&mesh),
    };
    let (_, asked) = scene.housing.distance(Vector3::new(0.3, 0.3, 0.6));
    println!(
        "triangles: {}, asked for one distance: {asked}",
        mesh.triangles().len()
    );

    // ANCHOR: path
    let (from, to) = (
        [-0.6, 0.9, 0.2, 0.0, 0.5, 0.0],
        [1.6, 0.3, 0.2, 0.0, 1.0, 0.0],
    );
    let first = Path([from, [0.7, -0.3, 0.1, 0.0, 1.2, 0.0], to]);
    let second = Path([from, [0.7, -1.2, 0.6, 0.0, 1.2, 0.0], to]);
    println!("\ntime   narrowest gap in mm: first path   second path");
    for k in 0..=8 {
        let t = f64::from(k) / 8.0;
        let [a, b] = [first, second].map(|path| scene.clearance(path.at(t)) * 1000.0);
        println!("{t:5.3} {a:32.0} {b:13.0}");
    }
    // ANCHOR_END: path
    println!();
    for (name, path) in [("first", first), ("second", second)] {
        match check(&scene, path) {
            Ok((steps, gap)) => {
                let gap = gap * 1000.0;
                println!(
                    "{name} path: free, {steps} positions, smallest gap {gap:.0} mm"
                );
            }
            Err(time) => println!("{name} path: contact at {time:.3}"),
        }
    }
    Ok(())
}
