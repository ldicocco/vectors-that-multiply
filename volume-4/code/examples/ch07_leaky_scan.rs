// harness: run
//! Which points are inside a scanned part, if the scan has holes?
//!
//! Run with: `cargo run --example ch07_leaky_scan`

use bladeworks::camera::Ray;
use bladeworks::mesh::{Cluster, Mesh};
use bladeworks::random::Random;
use bladeworks::space::Vector3;

/// A ring with the radii 2 and 0.7: negative inside.
fn depth(p: Vector3) -> f64 {
    (p.x.hypot(p.y) - 2.0).hypot(p.z) - 0.7
}

// ANCHOR: scan
/// The ring as a scanner sees it: a part of the triangles is missing.
fn scan(random: &mut Random, missing: f64) -> Option<Mesh> {
    let size = Vector3::new(2.83, 2.81, 0.82);
    let ring = Mesh::of_solid(depth, [-size, size], [48, 48, 14]);
    let mut seen = ring.triangles().to_vec();
    seen.retain(|_| random.between(0.0, 1.0) >= missing);
    Mesh::new(ring.corners().to_vec(), seen)
}
// ANCHOR_END: scan

// ANCHOR: rays
/// The usual test: count how often a ray to the outside crosses the surface.
fn crossings_say_inside(mesh: &Mesh, at: Vector3) -> bool {
    let ray = Ray {
        origin: at,
        direction: Vector3::new(0.62, 0.35, 0.71),
    };
    let hits = mesh.faces().filter_map(|face| ray.to_triangle(face));
    hits.filter(|&distance| distance > 0.0).count() % 2 == 1
}
// ANCHOR_END: rays

fn main() -> Result<(), &'static str> {
    let mut random = Random::new(9);
    // ANCHOR: compare
    let mut place = || {
        let [x, y] = [(); 2].map(|()| random.between(-2.8, 2.8));
        Vector3::new(x, y, random.between(-0.8, 0.8))
    };
    let points: Vec<Vector3> = (0..2000).map(|_| place()).collect();
    println!(
        "missing   wrong by counting   wrong by winding   triangles or groups asked"
    );
    for missing in [0.0, 0.01, 0.05, 0.2] {
        let mesh = scan(&mut random, missing).ok_or("all corners exist")?;
        let clusters = Cluster::from(&mesh);
        let mut wrong = [0; 2];
        let mut asked = 0;
        for &at in &points {
            let truth = depth(at) < 0.0;
            let (winding, count) = clusters.winding(at);
            asked += count;
            // What is missing makes all numbers smaller by its share.
            let threshold = 0.5 * (1.0 - missing);
            wrong[0] += usize::from(crossings_say_inside(&mesh, at) != truth);
            wrong[1] += usize::from((winding > threshold) != truth);
        }
        println!(
            "{:5.0} % {:15} {:18} {:14} of {}",
            100.0 * missing,
            wrong[0],
            wrong[1],
            asked / points.len(),
            mesh.triangles().len()
        );
    }
    // ANCHOR_END: compare
    Ok(())
}
