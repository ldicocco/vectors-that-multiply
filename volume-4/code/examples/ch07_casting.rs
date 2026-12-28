// harness: run
//! A cast lever is weighed and balanced before it is poured.
//!
//! Run with: `cargo run --example ch07_casting`. With the name of a file as an
//! argument, it draws the lever, as shown in the book.

use std::f64::consts::TAU;
use std::io;
use std::path::Path;

use bladeworks::camera::Camera;
use bladeworks::mechanics::Inertia;
use bladeworks::mesh::{Mesh, area};
use bladeworks::plane::Vector2;
use bladeworks::rigid::Motor;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use volume_4::png::write_gray;

// ANCHOR: solid
/// How deep inside the lever is a point? Negative inside. All lengths are in
/// centimeters.
fn depth(p: Vector3) -> f64 {
    let flat = Vector2::new(p.x, p.y);
    let small = Vector2::new(12.0, 2.0);
    // A disk with a certain radius and height, around an axis along `e3`.
    let disk = |center: Vector2, radius: f64, half: f64| {
        ((flat - center).length() - radius).max(p.z.abs() - half)
    };
    // The arm: a round bar, thicker at the hub.
    let along = (flat.dot(small) / small.length_squared()).clamp(0.0, 1.0);
    let to_bar = (flat - small * along).length().hypot(p.z);
    let arm = to_bar - (1.5 - 0.5 * along);

    let hub = disk(Vector2::default(), 3.5, 2.0);
    let eye = disk(small, 1.8, 1.2);
    let bores = disk(Vector2::default(), 2.0, 9.0).min(disk(small, 0.8, 9.0));
    // Together, except for the bores.
    hub.min(eye).min(arm).max(-bores)
}
// ANCHOR_END: solid

/// An image of the mesh, lit from the upper left.
fn picture(mesh: &Mesh, file: &Path) -> io::Result<()> {
    let (width, height) = (480_u32, 260_u32);
    let turn = |plane, degrees: f64| Rotor3::exp(plane * f64::to_radians(degrees));
    // The camera looks down on the lever at an angle, from a distance of half a meter.
    let view = turn(Bivector3::E12, 20.0) * turn(Bivector3::E23, 145.0);
    let middle = Vector3::new(5.3, 0.9, 0.0);
    let camera = Camera {
        pose: Motor::from_parts(view, middle - view.rotate(Vector3::E3) * 50.0),
        focal: 1250.0,
        middle: Vector2::new(f64::from(width), f64::from(height)) * 0.5,
    };
    let lamp = view.rotate(Vector3::new(-0.35, -0.45, -0.82));
    // For each of the finer pixels, the nearest thing so far and its shade.
    let fine = |x: u32| 2 * x as usize;
    let mut image = vec![(f64::INFINITY, 1.0); fine(width) * fine(height)];
    let camera_from_world = camera.pose.inverse();
    for face in mesh.faces() {
        let corners = face.map(|p| camera.pixel(camera_from_world.place(p).into()));
        let normal = area(face).dual().normalized().unwrap_or_default();
        let shade = 0.15 + 0.8 * normal.dot(lamp).max(0.0);
        // Only the pixels in a rectangle around the triangle can be hit.
        let range = |axis: usize, size: u32| {
            let places = corners.map(|corner| 2.0 * corner[axis]);
            let low = places.iter().copied().fold(f64::MAX, f64::min).max(0.0);
            let high = places.iter().copied().fold(0.0, f64::max);
            low as usize..(high as usize + 1).min(fine(size))
        };
        for v in range(1, height) {
            for u in range(0, width) {
                let place = Vector2::new(u as f64 + 0.5, v as f64 + 0.5) * 0.5;
                let pixel = &mut image[v * fine(width) + u];
                match camera.ray(place).to_triangle(face) {
                    Some(distance) if distance < pixel.0 => *pixel = (distance, shade),
                    _ => {}
                }
            }
        }
    }
    // The mean of four fine pixels makes the edges smooth.
    let pixels = (0..fine(height)).step_by(2).flat_map(|v| {
        let image = &image;
        (0..fine(width)).step_by(2).map(move |u| {
            let four = [(u, v), (u + 1, v), (u, v + 1), (u + 1, v + 1)];
            let sum: f64 = four.iter().map(|(u, v)| image[v * fine(width) + u].1).sum();
            (sum / 4.0 * 255.0) as u8
        })
    });
    write_gray(file, width as usize, &pixels.collect::<Vec<_>>())
}

fn main() -> Result<(), &'static str> {
    let nothing = "the lever has a volume";
    let mesh = |n: usize| {
        let (low, high) = (
            Vector3::new(-3.61, -3.63, -2.12),
            Vector3::new(14.13, 4.17, 2.11),
        );
        Mesh::of_solid(depth, [low, high], [18 * n, 8 * n, 4 * n])
    };
    if let Some(file) = std::env::args().nth(1) {
        return picture(&mesh(4), Path::new(&file))
            .map_err(|_| "cannot write the file");
    }
    // ANCHOR: weigh
    println!("cells    corners  triangles    mass in g");
    const IRON: f64 = 7.2; // grams per cubic centimeter
    for n in [1, 2, 4, 8] {
        let lever = mesh(n);
        let (corners, triangles) = (lever.corners().len(), lever.triangles().len());
        let mass = IRON * lever.volume();
        println!("{:5} {corners:10} {triangles:10} {mass:12.1}", 18 * n);
    }
    // ANCHOR_END: weigh

    // ANCHOR: check
    let lever = mesh(8);
    println!("\nopen edges:          {}", lever.borders().len());
    println!("the areas cancel:    {}", lever.total_area().area() < 1e-9);
    let turns = lever.missing_angles().iter().sum::<f64>() / TAU;
    // A closed surface with `h` holes through it has `2 - 2h` full turns.
    let holes = 1.0 - turns / 2.0;
    println!("curvature in turns:  {turns:.0}, so {holes:.0} bores");
    // ANCHOR_END: check

    // ANCHOR: balance
    let center = lever.center().ok_or(nothing)?;
    println!("center of mass:      {center:.2} cm");
    // The shaft in the hub turns with 1500 revolutions per minute. The force that keeps
    // the center on its circle, in newtons:
    let rate = 1500.0 / 60.0 * TAU;
    let mass = IRON * lever.volume() / 1000.0;
    let force = mass * rate * rate * center.length() / 100.0;
    println!("force on the shaft:  {force:.0} N");

    let points: Vec<_> = lever
        .mass_points()
        .map(|(volume, x)| (IRON * volume, x - center))
        .collect();
    let (inertia, frame) = Inertia::of_points(&points).ok_or(nothing)?;
    println!("principal moments, in g cm²:");
    for (moment, plane) in [
        (inertia.yz, Bivector3::E23),
        (inertia.zx, Bivector3::E31),
        (inertia.xy, Bivector3::E12),
    ] {
        let axis = frame.rotate(plane.dual());
        println!("{moment:9.0}  around {axis:.3}");
    }
    // ANCHOR_END: balance
    Ok(())
}
