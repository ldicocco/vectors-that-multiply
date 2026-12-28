//! The same equations as in [`Cell`], written with matrices and cross products, as in
//! most textbooks. The program `ch16_two_versions` compares the two.

use std::array;
use std::ops::Mul;

use bladeworks::adjust::Guess;
use bladeworks::least_squares::LeastSquares;
use bladeworks::plane::Vector2;
use bladeworks::rigid::Motor;
use bladeworks::space::Vector3;

use super::{ANGLES, BOARD, Cell, Hole, PIXEL, Photo};
use crate::workshop::arm;

// ANCHOR: tools
/// A matrix, column by column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix([Vector3; 3]);

impl Mul<Vector3> for Matrix {
    type Output = Vector3;

    fn mul(self, v: Vector3) -> Vector3 {
        let Self([a, b, c]) = self;
        a * v.x + b * v.y + c * v.z
    }
}

impl Mul for Matrix {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self(rhs.0.map(|column| self * column))
    }
}

impl Matrix {
    /// The turn about an axis by its length, after Rodrigues.
    pub fn turn(axis: Vector3) -> Self {
        let angle = axis.length();
        let Some(k) = axis.normalized() else {
            return Self([Vector3::E1, Vector3::E2, Vector3::E3]);
        };
        let (sin, cos) = angle.sin_cos();
        let turned =
            |v: Vector3| v * cos + k.cross(v) * sin + k * (k.dot(v) * (1.0 - cos));
        Self([Vector3::E1, Vector3::E2, Vector3::E3].map(turned))
    }

    /// The product of the transposed matrix, which is the inverse of a turn, and a
    /// vector.
    pub fn back(self, v: Vector3) -> Vector3 {
        let [x, y, z] = self.0.map(|column| column.dot(v));
        Vector3::new(x, y, z)
    }
}

/// A turn, and then a shift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub turn: Matrix,
    pub shift: Vector3,
}

impl Mul for Pose {
    type Output = Self;

    fn mul(self, first: Self) -> Self {
        Self {
            turn: self.turn * first.turn,
            shift: self.place(first.shift),
        }
    }
}

impl Pose {
    /// Where a point of the body is.
    pub fn place(self, point: Vector3) -> Vector3 {
        self.turn * point + self.shift
    }

    /// The point of the body that is at this place.
    pub fn find(self, place: Vector3) -> Vector3 {
        self.turn.back(place - self.shift)
    }

    /// The pose after a small turn about the origin of the body, and a small shift.
    pub fn after(self, turn: Vector3, shift: Vector3) -> Self {
        Self {
            turn: Matrix::turn(turn) * self.turn,
            shift: self.shift + shift,
        }
    }
}

/// The velocity of a body that turns about an axis through a point, and is shifted.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Velocity {
    turn: Vector3,
    through: Vector3,
    shift: Vector3,
}

impl Velocity {
    fn of(self, point: Vector3) -> Vector3 {
        self.turn.cross(point - self.through) + self.shift
    }
}

/// The six simple motions of a body with this origin, along these axes.
fn simple_motions(axes: Matrix, origin: Vector3) -> [Velocity; 6] {
    let none = Velocity::default();
    let turns = axes.0.map(|turn| Velocity {
        turn,
        through: origin,
        ..none
    });
    let shifts = axes.0.map(|shift| Velocity { shift, ..none });
    array::from_fn(|i| if i < 3 { turns[i] } else { shifts[i - 3] })
}
// ANCHOR_END: tools

impl From<Motor> for Pose {
    fn from(motor: Motor) -> Self {
        let axes = [Vector3::E1, Vector3::E2, Vector3::E3];
        Self {
            turn: Matrix(axes.map(|axis| motor.rotate(axis))),
            shift: motor.origin(),
        }
    }
}

// ANCHOR: arm
/// The arm: where the hand is, and how each joint moves it.
fn arm_now(angles: [f64; 6]) -> (Pose, [Velocity; 6]) {
    let arm = arm();
    let mut pose = Pose {
        turn: Matrix::turn(Vector3::default()),
        shift: Vector3::default(),
    };
    let joints = array::from_fn(|i| {
        let (axis, point) = (
            arm.axes[i].direction,
            arm.axes[i].foot().unwrap_or_default(),
        );
        let joint = Velocity {
            turn: pose.turn * axis,
            through: pose.place(point),
            shift: Vector3::default(),
        };
        let turn = Matrix::turn(axis * angles[i]);
        let shift = point - turn * point;
        pose = pose * Pose { turn, shift };
        joint
    });
    (pose * Pose::from(arm.tool), joints)
}
// ANCHOR_END: arm

/// The same unknowns as in [`Cell`].
#[derive(Clone, Debug)]
pub struct MatrixCell<'a> {
    pub photos: &'a [Photo],
    pub hand_from_camera: Pose,
    pub table_from_board: Pose,
    pub angles: Vec<[f64; 6]>,
    pub angle_error: f64,
    pub table_from_part: Pose,
    pub holes: Vec<Hole>,
}

impl<'a> MatrixCell<'a> {
    /// The same guess, in the other language. `None` if there is no part.
    pub fn new(cell: Cell<'a>) -> Option<Self> {
        let part = cell.part?;
        Some(Self {
            photos: cell.photos,
            hand_from_camera: cell.hand_from_camera.into(),
            table_from_board: cell.table_from_board.into(),
            angles: cell.angles,
            angle_error: cell.angle_error,
            table_from_part: part.table_from_part.into(),
            holes: part.holes,
        })
    }

    fn first_of_part(&self) -> usize {
        ANGLES + 6 * self.photos.len()
    }
}

// ANCHOR: equations
impl Guess for MatrixCell<'_> {
    fn equations(&self) -> Option<LeastSquares> {
        let unknowns = self.first_of_part() + 6 + 3 * self.holes.len();
        let mut equations = LeastSquares::new(unknowns);
        for (k, (photo, &angles)) in self.photos.iter().zip(&self.angles).enumerate() {
            let (hand, joints) = arm_now(angles);
            let camera = hand * self.hand_from_camera;
            let mounting = (0..).zip(simple_motions(hand.turn, camera.shift));
            let joints = (ANGLES + 6 * k..).zip(joints);
            let of_camera: Vec<(usize, Velocity)> = mounting.chain(joints).collect();
            for &mark in &photo.marks {
                self.add_mark(&mut equations, camera, &of_camera, mark)?;
            }
            for &rim in &photo.rims {
                self.add_rim(&mut equations, camera, &of_camera, rim)?;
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
        let vector = |i: usize| Vector3::new(step[i], step[i + 1], step[i + 2]);
        let first = self.first_of_part();
        let angles = self.angles.iter().zip(step[ANGLES..].as_chunks().0);
        let holes = self.holes.iter().zip(step[first + 6..].as_chunks().0);
        Self {
            // The camera moves along the axes of the hand, and the others along the
            // table's.
            hand_from_camera: self.hand_from_camera.after(vector(0), vector(3)),
            table_from_board: self
                .table_from_board
                .after(vector(BOARD), vector(BOARD + 3)),
            angles: angles
                .map(|(angles, step): (_, &[f64; 6])| {
                    array::from_fn(|i| angles[i] + step[i])
                })
                .collect(),
            table_from_part: self
                .table_from_part
                .after(vector(first), vector(first + 3)),
            holes: holes
                .map(|(hole, [x, y, radius])| Hole {
                    x: hole.x + x,
                    y: hole.y + y,
                    radius: hole.radius + radius,
                })
                .collect(),
            ..*self
        }
    }
    // ANCHOR_END: after
}

impl MatrixCell<'_> {
    // ANCHOR: mark
    fn add_mark(
        &self,
        equations: &mut LeastSquares,
        camera: Pose,
        of_camera: &[(usize, Velocity)],
        (mark, pixel): (Vector3, Vector2),
    ) -> Option<()> {
        let board = self.table_from_board;
        let point = board.place(mark);
        let Vector3 { x, y, z } = camera.find(point);
        if z <= 0.0 {
            return None;
        }
        let expected = Vector2::new(1000.0 + 3000.0 * x / z, 750.0 + 3000.0 * y / z);
        let rest = (pixel - expected) / PIXEL;
        let table = Matrix::turn(Vector3::default());
        let of_board = (BOARD..).zip(simple_motions(table, board.shift));
        let of_board = of_board.map(|(i, velocity)| (i, velocity.of(point)));
        let of_camera = of_camera
            .iter()
            .map(|&(i, velocity)| (i, -velocity.of(point)));
        let slopes: Vec<(usize, [f64; 2])> = of_camera
            .chain(of_board)
            .map(|(i, velocity)| {
                let v = camera.turn.back(velocity);
                let along =
                    |x: f64, slope: f64| 3000.0 * (slope * z - x * v.z) / (z * z);
                (i, [along(x, v.x), along(y, v.y)])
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
    fn add_rim(
        &self,
        equations: &mut LeastSquares,
        camera: Pose,
        of_camera: &[(usize, Velocity)],
        (index, pixel): (usize, Vector2),
    ) -> Option<()> {
        let (pose, hole) = (self.table_from_part, self.holes.get(index)?);
        let normal = pose.turn * Vector3::E3;
        let (x, y) = ((pixel.x - 1000.0) / 3000.0, (pixel.y - 750.0) / 3000.0);
        let ray = (camera.turn * Vector3::new(x, y, 1.0)).normalized()?;
        let distance = (pose.shift - camera.shift).dot(normal) / ray.dot(normal);
        let hit = camera.shift + ray * distance;
        let center = pose.place(Vector3::new(hole.x, hole.y, 0.0));
        let outward = (hit - center).normalized()?;
        let rim = center + outward * hole.radius;
        let across = ray.cross(normal.cross(outward)).normalized()?;
        let miss = (hit - rim).dot(across);
        let error = PIXEL * distance / 3000.0;

        let first = self.first_of_part();
        let table = Matrix::turn(Vector3::default());
        let of_part = (first..).zip(simple_motions(table, pose.shift));
        let of_part = of_part.map(|(i, velocity)| (i, velocity.of(rim)));
        let of_camera = of_camera
            .iter()
            .map(|&(i, velocity)| (i, -velocity.of(rim)));
        let slopes = of_camera.chain(of_part);
        let [right, up] = [Vector3::E1, Vector3::E2].map(|axis| pose.turn * axis);
        let of_hole = (first + 6 + 3 * index..).zip([right, up, outward]);
        let terms = slopes
            .chain(of_hole)
            .map(|(i, v)| (i, v.dot(across) / error));
        equations.add(&terms.collect::<Vec<_>>(), miss / error);
        Some(())
    }
    // ANCHOR_END: rim

    fn add_datum(&self, equations: &mut LeastSquares) {
        if let [first, second, ..] = &self.holes[..] {
            let error = 1e-7;
            let start = self.first_of_part() + 6;
            for (i, value) in [(0, first.x), (1, first.y), (4, second.y)] {
                equations.add(&[(start + i, 1.0 / error)], -value / error);
            }
        }
    }
}
