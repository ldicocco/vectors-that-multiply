// harness: run
//! Eight photos of a part: where were the cameras, and where are the points?
//!
//! Run with: `cargo run --example ch12_bundle`

use std::f64::consts::TAU;

use bladeworks::adjust::{Guess, image_velocity, minimize, simple_motions};
use bladeworks::camera::Camera;
use bladeworks::least_squares::LeastSquares;
use bladeworks::plane::Vector2;
use bladeworks::random::Random;
use bladeworks::rigid::{Line, Motor};
use bladeworks::space::{Bivector3, Rotor3, Vector3};

/// The error of a pixel, and of the ruler in millimeters.
const PIXEL: f64 = 0.2;
const RULER: f64 = 0.02;

// ANCHOR: bundle
/// The unknowns: the poses of all cameras, and the places of all points in millimeters.
#[derive(Clone)]
struct Bundle<'a> {
    /// Which camera has seen which point at which pixel.
    seen: &'a [(usize, usize, Vector2)],
    /// Points whose places were measured with a ruler.
    known: &'a [(usize, Vector3)],
    cameras: Vec<Camera>,
    points: Vec<Vector3>,
}

impl Guess for Bundle<'_> {
    fn equations(&self) -> Option<LeastSquares> {
        let after_cameras = 6 * self.cameras.len();
        let mut equations = LeastSquares::new(after_cameras + 3 * self.points.len());
        for &(c, p, pixel) in self.seen {
            let (camera, point) = (&self.cameras[c], self.points[p]);
            let rest = (pixel - camera.project(point.into())?) / PIXEL;
            // If the camera moves, the point seems to move the opposite way.
            let of_camera = simple_motions().map(|motion| -motion.velocity_of(point));
            let of_point = [Vector3::E1, Vector3::E2, Vector3::E3];
            let velocities = (6 * c..).zip(of_camera);
            let velocities = velocities.chain((after_cameras + 3 * p..).zip(of_point));
            let slopes: Vec<(usize, [f64; 2])> = velocities
                .map(|(i, velocity)| (i, image_velocity(camera, point, velocity)))
                .collect();
            for (axis, value) in [rest.x, rest.y].into_iter().enumerate() {
                let row = slopes.iter().map(|(i, slope)| (*i, slope[axis] / PIXEL));
                equations.add(&row.collect::<Vec<_>>(), value);
            }
        }
        for &(p, place) in self.known {
            let rest: [f64; 3] = ((place - self.points[p]) / RULER).into();
            for (axis, value) in rest.into_iter().enumerate() {
                equations.add(&[(after_cameras + 3 * p + axis, 1.0 / RULER)], value);
            }
        }
        Some(equations)
    }

    fn after(&self, step: &[f64]) -> Self {
        let (of_cameras, of_points) = step.split_at(6 * self.cameras.len());
        let cameras = self.cameras.iter().zip(of_cameras.as_chunks::<6>().0);
        let cameras = cameras.map(|(camera, step)| {
            let parts = simple_motions().into_iter().zip(step);
            let motion = parts.fold(Line::default(), |sum, (m, &x)| sum + m * x);
            let pose = Motor::exp(motion) * camera.pose;
            Camera { pose, ..*camera }
        });
        let points = self.points.iter().zip(of_points.as_chunks::<3>().0);
        Self {
            cameras: cameras.collect(),
            points: points.map(|(&p, &step)| p + Vector3::from(step)).collect(),
            ..*self
        }
    }
}
// ANCHOR_END: bundle

fn main() -> Result<(), &'static str> {
    let mut random = Random::new(12);
    // ANCHOR: scene
    // Points on a part of 200 mm, and eight cameras around it that look at its center.
    let points: Vec<Vector3> = (0..60)
        .map(|_| {
            let (x, y) = (random.between(-100.0, 100.0), random.between(-70.0, 70.0));
            Vector3::new(x, y, random.between(0.0, 60.0))
        })
        .collect();
    let cameras: Vec<Camera> = (0..8_u8)
        .map(|i| {
            let around = Rotor3::exp(Bivector3::E12 * (TAU * f64::from(i) / 8.0));
            let above = if i % 2 == 0 { 2.3 } else { 2.7 };
            let look = around * Rotor3::exp(Bivector3::E23 * above);
            Camera {
                pose: Motor::from_parts(look, look.rotate(Vector3::E3) * -600.0),
                focal: 3000.0,
                middle: Vector2::new(1000.0, 750.0),
            }
        })
        .collect();
    let mut seen = Vec::new();
    for (c, camera) in cameras.iter().enumerate() {
        for (p, &point) in points.iter().enumerate() {
            let exact = camera.project(point.into()).ok_or("behind the camera")?;
            let error = Vector2::new(random.normal(), random.normal()) * PIXEL;
            // Each camera sees only two thirds of the points.
            if random.between(0.0, 1.0) < 0.67 {
                seen.push((c, p, exact + error));
            }
        }
    }
    // Four of the points were measured before.
    let known: Vec<(usize, Vector3)> = (0..4)
        .map(|p| (p, points[p] + random.normal3() * RULER))
        .collect();
    // ANCHOR_END: scene

    // ANCHOR: solve
    // The first guess: poses wrong by about 3° and 20 mm, points wrong by about 10 mm.
    let start = Bundle {
        seen: &seen,
        known: &known,
        cameras: cameras
            .iter()
            .map(|camera| {
                let turn = Rotor3::exp(random.normal3().plane() * 0.03);
                let wrong = Motor::from_parts(turn, random.normal3() * 12.0);
                Camera {
                    pose: camera.pose * wrong,
                    ..*camera
                }
            })
            .collect(),
        points: points.iter().map(|&p| p + random.normal3() * 6.0).collect(),
    };
    let values = 2 * seen.len() + 3 * known.len();
    let unknowns = 6 * cameras.len() + 3 * points.len();
    println!("{values} measured numbers, {unknowns} unknowns");
    let (found, sums) = minimize(start).ok_or("a point behind a camera")?;
    println!("\nstep   typical error, in units of the expected one");
    for (step, sum) in sums.iter().enumerate() {
        println!(
            "{step:4} {:12.4}",
            (sum / (values - unknowns) as f64).sqrt()
        );
    }
    // ANCHOR_END: solve

    // ANCHOR: report
    let variances = found
        .equations()
        .and_then(|equations| equations.variances())
        .ok_or("something is left open")?;
    let (of_cameras, of_points) = variances.split_at(6 * cameras.len());
    let mean = |sum: f64, count: usize| (sum / count as f64).sqrt();
    let errors = found.points.iter().zip(&points);
    let errors: f64 = errors.map(|(p, q)| (*p - *q).length_squared()).sum();
    println!(
        "\npoints:  error {:.4} mm, expected {:.4} mm",
        mean(errors, points.len()),
        mean(of_points.iter().sum(), points.len())
    );
    let turns = found.cameras.iter().zip(&cameras).map(|(a, b)| {
        let rest = (a.pose * b.pose.inverse()).log();
        rest.direction.length_squared()
    });
    let expected = of_cameras.as_chunks::<6>().0.iter();
    let expected: f64 = expected.map(|v| v[..3].iter().sum::<f64>()).sum();
    println!(
        "cameras: error {:.4}°, expected {:.4}°",
        mean(turns.sum(), cameras.len()).to_degrees(),
        mean(expected, cameras.len()).to_degrees()
    );
    // ANCHOR_END: report
    Ok(())
}
