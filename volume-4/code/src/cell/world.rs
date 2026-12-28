//! The simulated truth. The inspecting program sees only the photos.

use std::array;
use std::f64::consts::TAU;

use bladeworks::camera::Camera;
use bladeworks::plane::Vector2;
use bladeworks::random::Random;
use bladeworks::rigid::Motor;
use bladeworks::round::{Capsule, closest_points};
use bladeworks::space::{Rotor3, Vector3};

use super::plan::{View, angles_for, look_at};
use super::{ANGLE, Hole, PIXEL, Part, Photo, camera};
use crate::workshop::arm;

/// A tenth of a millimeter is 0.1 `MM`.
pub const MM: f64 = 1e-3;

// ANCHOR: drawing
/// The holes as the drawing wants them: the place and the radius, in millimeters.
const DRAWING: [[f64; 3]; 6] = [
    [0.0, 0.0, 5.0],
    [120.0, 0.0, 5.0],
    [120.0, 70.0, 4.0],
    [0.0, 70.0, 4.0],
    [30.0, 35.0, 8.0],
    [90.0, 35.0, 8.0],
];

/// What the machine has done to them. Nobody but the simulation knows it.
const DEVIATIONS: [[f64; 3]; 6] = [
    [0.0, 0.0, 0.004],
    [0.02, 0.0, -0.006],
    [0.03, -0.02, 0.04],
    [0.13, 0.09, 0.005],
    [-0.02, 0.03, 0.012],
    [0.06, -0.07, -0.003],
];
// ANCHOR_END: drawing

fn hole([x, y, radius]: [f64; 3]) -> Hole {
    Hole {
        x: x * MM,
        y: y * MM,
        radius: radius * MM,
    }
}

/// The holes of the drawing.
pub fn drawing() -> Vec<Hole> {
    DRAWING.map(hole).to_vec()
}

/// The part as the drawing wants it, where the worker should put it.
pub fn expected_part() -> Part {
    Part {
        table_from_part: Motor::translation(Vector3::new(0.5, 0.05, 0.03)),
        holes: drawing(),
    }
}

/// Where the camera should be, if the bracket on the hand had no errors.
pub fn expected_mounting() -> Motor {
    Motor::translation(Vector3::new(0.06, 0.0, 0.02))
}

/// Where the board should be.
pub fn expected_board() -> Motor {
    Motor::translation(Vector3::new(0.5, -0.25, 0.0))
}

/// The bolt that holds the part. It hides some holes from some directions.
pub fn bolt() -> Capsule {
    let foot = expected_part()
        .table_from_part
        .place(Vector3::new(0.06, 0.035, 0.0));
    Capsule {
        ends: [foot, foot + Vector3::E3 * 0.06],
        radius: 0.012,
    }
}

/// The marks of the board: 7 by 5, with 25 millimeters between them.
fn marks() -> impl Iterator<Item = Vector3> {
    let place =
        |i: u32| Vector3::new(f64::from(i % 7) - 3.0, f64::from(i / 7) - 2.0, 0.0);
    (0..35).map(move |i| place(i) * 0.025)
}

// ANCHOR: world
/// How things really are.
pub struct World {
    pub hand_from_camera: Motor,
    pub table_from_board: Motor,
    pub part: Part,
    /// The errors of a pixel and of an angle.
    pub errors: [f64; 2],
}

impl World {
    /// Bracket, board and part are a few millimeters and degrees away from where they
    /// should be.
    pub fn new(random: &mut Random) -> Self {
        let mut near = |pose: Motor| {
            let turn = Rotor3::exp(random.normal3().plane() * 0.02);
            pose * Motor::from_parts(turn, random.normal3() * 2.0 * MM)
        };
        let holes = DRAWING.iter().zip(DEVIATIONS);
        let holes = holes.map(|(drawn, d)| hole(array::from_fn(|i| drawn[i] + d[i])));
        Self {
            hand_from_camera: near(expected_mounting()),
            table_from_board: near(expected_board()),
            part: Part {
                table_from_part: near(expected_part().table_from_part),
                holes: holes.collect(),
            },
            errors: [PIXEL, ANGLE],
        }
    }

    /// Moves the arm to these angles and takes a photo of the board or of the part.
    pub fn photo(&self, angles: [f64; 6], of_part: bool, random: &mut Random) -> Photo {
        let [pixel, angle] = self.errors;
        let camera = camera(arm().pose(angles) * self.hand_from_camera);
        let mut photo = Photo {
            reported: angles.map(|x| x + angle * random.normal()),
            marks: vec![],
            rims: vec![],
        };
        let mut see = |place: Vector3| {
            let blur = Vector2::new(random.normal(), random.normal()) * pixel;
            seen(&camera, place).map(|exact| exact + blur)
        };
        if of_part {
            for (index, hole) in self.part.holes.iter().enumerate() {
                let rim = rim(self.part.table_from_part, *hole);
                let found = rim.filter_map(&mut see).map(|pixel| (index, pixel));
                photo.rims.extend(found);
            }
        } else {
            let places = marks().map(|mark| (mark, self.table_from_board.place(mark)));
            let found = places.filter_map(|(mark, place)| Some((mark, see(place)?)));
            photo.marks.extend(found);
        }
        photo
    }
}
// ANCHOR_END: world

/// Points on the rim of a hole.
pub fn rim(table_from_part: Motor, hole: Hole) -> impl Iterator<Item = Vector3> {
    (0..40).map(move |k| {
        let (sin, cos) = (TAU * f64::from(k) / 40.0).sin_cos();
        let (x, y) = (hole.x + hole.radius * cos, hole.y + hole.radius * sin);
        table_from_part.place(Vector3::new(x, y, 0.0))
    })
}

/// The pixel of a place, if it is in the image and not behind the bolt.
pub fn seen(camera: &Camera, place: Vector3) -> Option<Vector2> {
    let Capsule { ends, radius } = bolt();
    let [a, b] = closest_points([camera.pose.origin(), place], ends);
    let pixel = camera.project(place.into())?;
    let is_inside =
        (0.0..2000.0).contains(&pixel.x) && (0.0..1500.0).contains(&pixel.y);
    (is_inside && (a - b).length() > radius).then_some(pixel)
}

impl World {
    /// Photos of the board from twelve directions, beginning with the angle `start`, and
    /// tilted by up to `tilt`.
    pub fn of_board(&self, tilt: f64, start: f64, random: &mut Random) -> Vec<Photo> {
        let target = expected_board().origin();
        (0..12_u8)
            .filter_map(|i| {
                let share = if i % 2 == 0 { 1.0 } else { 0.6 };
                let around = start + TAU * f64::from(i) / 12.0;
                angles_for(look_at(target, tilt * share, around))
            })
            .map(|angles| self.photo(angles, false, random))
            .collect()
    }

    /// Photos of the board, and then photos of the part from the planned places.
    pub fn photos(&self, views: &[View], random: &mut Random) -> Vec<Photo> {
        let mut photos = self.of_board(0.6, 0.0, random);
        photos.extend(
            views
                .iter()
                .map(|view| self.photo(view.angles, true, random)),
        );
        photos
    }
}
