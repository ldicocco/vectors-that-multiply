//! The inspection cell of Chapter 16: an arm with a camera measures the holes of a part.
//!
//! All lengths are in meters. The frames are called table, hand, camera, board and part. The
//! motor `hand_from_camera` turns places in the camera's frame into places in the hand's.

pub mod matrices;
pub mod plan;
pub mod world;

use std::array;

use bladeworks::adjust::{Guess, image_velocity, simple_motions};
use bladeworks::camera::Camera;
use bladeworks::least_squares::LeastSquares;
use bladeworks::plane::Vector2;
use bladeworks::rigid::{Line, Motor, Plane};
use bladeworks::space::Vector3;

use crate::workshop::arm;

/// The typical error of a place in an image, in pixels.
pub const PIXEL: f64 = 0.2;
/// The typical error of an angle that the arm reports, in radians.
pub const ANGLE: f64 = 3e-5;

/// The camera on the hand. It has 2000 × 1500 pixels.
pub fn camera(pose: Motor) -> Camera {
    Camera {
        pose,
        focal: 3000.0,
        middle: Vector2::new(1000.0, 750.0),
    }
}

// ANCHOR: photo
/// What the program gets from one photo.
#[derive(Clone, Debug)]
pub struct Photo {
    /// The angles of the joints, as the arm reports them.
    pub reported: [f64; 6],
    /// Marks of the board: the place in the frame of the board, and the pixel.
    pub marks: Vec<(Vector3, Vector2)>,
    /// Points on the rims of holes: the number of the hole, and the pixel.
    pub rims: Vec<(usize, Vector2)>,
}
// ANCHOR_END: photo

// ANCHOR: unknowns
/// A round hole in the upper face of the part, in the frame of the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}

/// Where the part lies, and what its holes are like.
#[derive(Clone, Debug)]
pub struct Part {
    pub table_from_part: Motor,
    pub holes: Vec<Hole>,
}

/// Everything that is not known exactly.
#[derive(Clone, Debug)]
pub struct Cell<'a> {
    pub photos: &'a [Photo],
    pub hand_from_camera: Motor,
    pub table_from_board: Motor,
    /// The true angles of the arm, for each photo.
    pub angles: Vec<[f64; 6]>,
    /// How far they may be from the reported ones.
    pub angle_error: f64,
    /// `None` as long as only the board has been seen.
    pub part: Option<Part>,
}
// ANCHOR_END: unknowns

impl<'a> Cell<'a> {
    /// The first guess: everything is where it should be.
    pub fn expected(photos: &'a [Photo], part: Option<Part>) -> Self {
        Self {
            photos,
            hand_from_camera: world::expected_mounting(),
            table_from_board: world::expected_board(),
            angles: photos.iter().map(|photo| photo.reported).collect(),
            angle_error: ANGLE,
            part,
        }
    }
}

/// Where the unknowns of the board begin, after those of the mounting.
const BOARD: usize = 6;
/// Where the angles begin.
const ANGLES: usize = 12;

impl Cell<'_> {
    /// Where the unknowns of the part begin: six for its pose, and three for each hole.
    pub fn first_of_part(&self) -> usize {
        ANGLES + 6 * self.photos.len()
    }

    /// The number of unknowns.
    pub fn unknowns(&self) -> usize {
        let of_part = self
            .part
            .as_ref()
            .map_or(0, |part| 6 + 3 * part.holes.len());
        self.first_of_part() + of_part
    }
}

// ANCHOR: equations
impl Guess for Cell<'_> {
    fn equations(&self) -> Option<LeastSquares> {
        let arm = arm();
        let mut equations = LeastSquares::new(self.unknowns());
        for (k, (photo, &angles)) in self.photos.iter().zip(&self.angles).enumerate() {
            let hand = arm.pose(angles);
            let camera = camera(hand * self.hand_from_camera);
            // If the camera moves, everything seems to move the opposite way.
            let mounting =
                (0..).zip(simple_motions().map(|motion| -hand.apply(motion)));
            let joints = (ANGLES + 6 * k..).zip(arm.axes_now(angles).map(|axis| -axis));
            let of_camera: Vec<(usize, Line)> = mounting.chain(joints).collect();
            for &mark in &photo.marks {
                self.add_mark(&mut equations, &camera, &of_camera, mark)?;
            }
            for &rim in &photo.rims {
                self.add_rim(&mut equations, &camera, &of_camera, rim)?;
            }
            for (i, (reported, angle)) in photo.reported.iter().zip(angles).enumerate()
            {
                let term = (ANGLES + 6 * k + i, 1.0 / self.angle_error);
                equations.add(&[term], (reported - angle) / self.angle_error);
            }
        }
        self.add_datum(&mut equations);
        Some(equations)
    }
    // ANCHOR_END: equations

    // ANCHOR: after
    fn after(&self, step: &[f64]) -> Self {
        let moved = |pose: Motor, first: usize| {
            let parts = simple_motions().into_iter().zip(&step[first..]);
            Motor::exp(parts.fold(Line::default(), |sum, (m, &x)| sum + m * x)) * pose
        };
        let angles = self.angles.iter().zip(step[ANGLES..].as_chunks().0);
        let part = self.part.as_ref().map(|part| {
            let first = self.first_of_part();
            let holes = part.holes.iter().zip(step[first + 6..].as_chunks().0);
            Part {
                table_from_part: moved(part.table_from_part, first),
                holes: holes
                    .map(|(hole, [x, y, radius])| Hole {
                        x: hole.x + x,
                        y: hole.y + y,
                        radius: hole.radius + radius,
                    })
                    .collect(),
            }
        });
        Self {
            hand_from_camera: moved(self.hand_from_camera, 0),
            table_from_board: moved(self.table_from_board, BOARD),
            angles: angles
                .map(|(angles, step): (_, &[f64; 6])| {
                    array::from_fn(|i| angles[i] + step[i])
                })
                .collect(),
            part,
            ..*self
        }
    }
    // ANCHOR_END: after
}

impl Cell<'_> {
    // ANCHOR: mark
    /// Two equations: a mark of the board must appear where it was seen.
    fn add_mark(
        &self,
        equations: &mut LeastSquares,
        camera: &Camera,
        of_camera: &[(usize, Line)],
        (mark, pixel): (Vector3, Vector2),
    ) -> Option<()> {
        let point = self.table_from_board.place(mark);
        let rest = (pixel - camera.project(point.into())?) / PIXEL;
        let of_board = (BOARD..).zip(simple_motions());
        let slopes: Vec<(usize, [f64; 2])> = of_camera
            .iter()
            .copied()
            .chain(of_board)
            .map(|(i, motion)| {
                (i, image_velocity(camera, point, motion.velocity_of(point)))
            })
            .collect();
        for (axis, value) in [rest.x, rest.y].into_iter().enumerate() {
            let terms = slopes.iter().map(|(i, slope)| (*i, slope[axis] / PIXEL));
            equations.add(&terms.collect::<Vec<_>>(), value);
        }
        Some(())
    }
    // ANCHOR_END: mark

    // ANCHOR: rim
    /// One equation: the ray of the pixel must touch the rim of the hole.
    fn add_rim(
        &self,
        equations: &mut LeastSquares,
        camera: &Camera,
        of_camera: &[(usize, Line)],
        (index, pixel): (usize, Vector2),
    ) -> Option<()> {
        let part = self.part.as_ref()?;
        let (pose, hole) = (part.table_from_part, part.holes.get(index)?);
        let face = pose.apply(Plane::new(Vector3::E3, 0.0));
        let ray = camera.ray(pixel);
        let distance = ray.to_plane(face)?;
        let center = pose.place(Vector3::new(hole.x, hole.y, 0.0));
        let outward = (ray.at(distance) - center).normalized()?;
        // The rim, close to the ray, and the direction in which the two miss each other: it
        // is perpendicular to both.
        let rim = center + outward * hole.radius;
        let tangent = face.normal.cross(outward);
        let across = ray.direction.cross(tangent).normalized()?;
        let miss = (ray.at(distance) - rim).dot(across);
        // One pixel, at this distance.
        let error = PIXEL * distance / camera.focal;

        let first = self.first_of_part();
        let of_part = (first..).zip(simple_motions());
        let motions = of_camera.iter().copied().chain(of_part);
        let slopes = motions.map(|(i, motion)| (i, motion.velocity_of(rim)));
        let [right, up] = [Vector3::E1, Vector3::E2].map(|axis| pose.rotate(axis));
        let of_hole = (first + 6 + 3 * index..).zip([right, up, outward]);
        let terms = slopes
            .chain(of_hole)
            .map(|(i, v)| (i, v.dot(across) / error));
        equations.add(&terms.collect::<Vec<_>>(), miss / error);
        Some(())
    }
    // ANCHOR_END: rim

    // ANCHOR: datum
    /// Three equations that say what the drawing measures from: the first hole is at the
    /// origin, and the second one on the x-axis.
    fn add_datum(&self, equations: &mut LeastSquares) {
        if let Some([first, second, ..]) =
            self.part.as_ref().map(|part| &part.holes[..])
        {
            // As good as exact: a tenth of a micrometer.
            let error = 1e-7;
            let start = self.first_of_part() + 6;
            for (i, value) in [(0, first.x), (1, first.y), (4, second.y)] {
                equations.add(&[(start + i, 1.0 / error)], -value / error);
            }
        }
    }
    // ANCHOR_END: datum
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::world::World;
    use bladeworks::random::Random;

    // ANCHOR: test
    #[test]
    fn small_steps_change_the_errors_as_predicted() {
        let mut random = Random::new(160);
        let world = World::new(&mut random);
        let photos = world.photos(&plan::plan(), &mut random);
        // Close to the truth, but not exactly there.
        let truth = Cell {
            hand_from_camera: world.hand_from_camera,
            table_from_board: world.table_from_board,
            ..Cell::expected(&photos, Some(world.part.clone()))
        };
        let wrong: Vec<f64> = (0..truth.unknowns())
            .map(|_| 1e-5 * random.normal())
            .collect();
        let cell = truth.after(&wrong);
        let sum = |step: &[f64]| {
            let equations = cell.after(step).equations();
            equations.map_or(f64::NAN, |equations| equations.squares())
        };
        let slopes = cell
            .equations()
            .map_or(vec![], |equations| equations.slopes());
        assert_eq!(slopes.len(), cell.unknowns());
        let largest = slopes.iter().fold(0.0_f64, |max, x| max.max(x.abs()));
        for (i, slope) in slopes.iter().enumerate() {
            // The sum of the squares, a bit to the left and to the right.
            let [right, left] = [1e-7, -1e-7].map(|size| {
                let mut step = vec![0.0; slopes.len()];
                step[i] = size;
                sum(&step)
            });
            let measured = (right - left) / 2e-7;
            assert!((measured - slope).abs() < 1e-3 * largest, "{i}");
        }
    }
    // ANCHOR_END: test
}
