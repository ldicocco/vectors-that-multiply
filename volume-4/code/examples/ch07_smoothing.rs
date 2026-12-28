// harness: run
//! Curvature on a surface made of flat pieces, and what one can do with it.
//!
//! Run with: `cargo run --example ch07_smoothing`

use std::f64::consts::TAU;

use bladeworks::mesh::{Mesh, area};
use bladeworks::random::Random;
use bladeworks::space::Vector3;

const RADII: [f64; 2] = [2.0, 0.7];

// ANCHOR: ring
/// A ring as a regular net of triangles.
fn ring([around, across]: [usize; 2]) -> Option<Mesh> {
    let place = |i: usize, j: usize| {
        let turn = |k: usize, n: usize| (TAU * k as f64 / n as f64).sin_cos();
        let ((sin, cos), (up, out)) = (turn(i, around), turn(j, across));
        let radius = RADII[0] + RADII[1] * out;
        Vector3::new(radius * cos, radius * sin, RADII[1] * up)
    };
    let net = || (0..around).flat_map(|i| (0..across).map(move |j| (i, j)));
    let index = |i: usize, j: usize| (i % around) * across + j % across;
    let triangles = net().flat_map(|(i, j)| {
        let [a, b] = [index(i, j), index(i + 1, j)];
        let [c, d] = [index(i + 1, j + 1), index(i, j + 1)];
        [[a, b, c], [a, c, d]]
    });
    let corners = net().map(|(i, j)| place(i, j)).collect();
    Mesh::new(corners, triangles.collect())
}
// ANCHOR_END: ring

/// The distance of the corners from the ideal ring: the root of the mean square.
fn roughness(mesh: &Mesh) -> f64 {
    let distance = |p: &Vector3| (p.x.hypot(p.y) - RADII[0]).hypot(p.z) - RADII[1];
    let squares: f64 = mesh.corners().iter().map(|p| distance(p).powi(2)).sum();
    (squares / mesh.corners().len() as f64).sqrt()
}

fn main() -> Result<(), &'static str> {
    let missing = "all corners exist";
    // ANCHOR: curvature
    let mesh = ring([120, 48]).ok_or(missing)?;
    // A third of the area of all triangles around a corner belongs to it.
    let mut shares = vec![0.0; mesh.corners().len()];
    for (places, face) in mesh.triangles().iter().zip(mesh.faces()) {
        places
            .iter()
            .for_each(|&p| shares[p] += area(face).area() / 3.0);
    }
    let angles = mesh.missing_angles();
    let pull = mesh.laplacian(mesh.corners());
    println!("            missing angle / area       length of the Laplacian");
    println!("corner        mesh     formula           mesh     formula");
    for (name, corner, out) in [
        ("outside", 0, 1.0),
        ("on top", 12, 0.0),
        ("inside", 24, -1.0),
    ] {
        let [large, small] = RADII;
        let radius = large + small * out;
        let gauss = out / (small * radius);
        let sum = 1.0 / small + out / radius;
        println!(
            "{name:9} {:8.3} {gauss:11.3} {:14.3} {sum:11.3}",
            angles[corner] / shares[corner],
            pull[corner].length(),
        );
    }
    let sum: f64 = angles.iter().sum();
    println!("the missing angles cancel: {}", sum.abs() < 1e-9);
    // ANCHOR_END: curvature

    // ANCHOR: smooth
    let mut random = Random::new(10);
    let rough = mesh.corners().iter();
    let rough = rough.map(|&p| p + random.vector3() * 0.002).collect();
    let mut scan = Mesh::new(rough, mesh.triangles().to_vec()).ok_or(missing)?;
    println!("\nstep   error of the corners   surface    volume");
    for step in 0..=20 {
        if step % 5 == 0 {
            let (surface, volume) = (scan.surface(), scan.volume());
            println!(
                "{step:4} {:22.5} {surface:9.3} {volume:9.3}",
                roughness(&scan)
            );
        }
        let pull = scan.laplacian(scan.corners());
        let moved = scan.corners().iter().zip(pull).map(|(&p, l)| p + l * 2e-4);
        scan = Mesh::new(moved.collect(), scan.triangles().to_vec()).ok_or(missing)?;
    }
    // ANCHOR_END: smooth
    Ok(())
}
