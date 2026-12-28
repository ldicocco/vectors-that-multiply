//! The figures of Volume 4, Part II: meshes, motions, arms, measurements.

use std::f64::consts::TAU;

use bladeworks::linkage::Arm;
use bladeworks::path::{spline, straight, through};
use bladeworks::plane::Vector2;
use bladeworks::rigid::{Line, Motor};
use bladeworks::space::{Bivector3, Rotor3, Vector3};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, s};

/// Five triangles around a corner, in space and pressed flat.
pub fn gap() -> Canvas {
    let mut c = Canvas::new(v(-1.25, -1.2), v(5.3, 2.35), 100.0);
    let camera = Camera::new();
    // The corner of an icosahedron with edges of length 1.
    let radius = 0.5 / (TAU / 10.0).sin();
    let top = s(0.0, 0.0, (1.0 - radius * radius).sqrt());
    let ring = |k: i32| {
        let angle = TAU * f64::from(k) / 5.0 + 0.5;
        s(radius * angle.cos(), radius * angle.sin(), 0.0)
    };
    let mut faces: Vec<[Vector3; 3]> =
        (0..5).map(|k| [top, ring(k), ring(k + 1)]).collect();
    // The ones behind come first.
    let nearness = |[_, a, b]: &[Vector3; 3]| camera.see(*a + *b).y;
    faces.sort_by(|a, b| nearness(b).total_cmp(&nearness(a)));
    for face in faces {
        c.area(face.map(|p| camera.see(p) - v(0.0, 0.25)), Color::Bivector);
    }
    c.dot(camera.see(top) - v(0.0, 0.25), Color::Neutral);

    // Flat: five times 60 degrees, and the rest is missing.
    let center = v(2.75, 0.0);
    let flat = |k: i32| {
        let angle = TAU * f64::from(k) / 6.0;
        center + v(angle.cos(), angle.sin())
    };
    for k in 0..5 {
        c.area([center, flat(k), flat(k + 1)], Color::Bivector);
    }
    c.dot(center, Color::Neutral);
    c.turn(center, 0.45, -TAU / 6.0, -0.02, Color::Motion);
    let middle: Vector2 = center + v((TAU / 12.0).cos(), -(TAU / 12.0).sin()) * 0.72;
    c.label(middle, "missing", Anchor::Center, Color::Motion);
    c
}

/// A probe between two poses: along the screw, and with its tip on a straight line.
pub fn paths() -> Canvas {
    let mut c = Canvas::new(v(-1.75, -1.35), v(7.4, 3.3), 80.0);
    let camera = Camera::new();
    let turn = |plane, degrees: f64| Rotor3::exp(plane * f64::to_radians(degrees));
    let start = Motor::from_parts(turn(Bivector3::E31, -15.0), s(1.2, -0.6, 0.6));
    let axis = Line::through(s(0.0, 0.1, 0.0), s(0.05, 0.0, 1.0));
    let turned = Motor::exp(axis * f64::to_radians(120.0));
    let slide = Motor::translation(axis.direction * 0.55);
    let end = slide * turned * start;
    let tip = s(0.0, 0.0, -0.75);
    for (left, is_screw) in [(0.0, true), (3.7, false)] {
        let pose = |t: f64| {
            if is_screw {
                start.interpolate(end, t)
            } else {
                straight([start, end], tip, t)
            }
        };
        let see = |p: Vector3| camera.see(p) + v(left, 0.0);
        if is_screw {
            let [low, high] =
                [-0.9, 1.75].map(|h| see(s(0.0, 0.1, 0.0) + axis.direction * h));
            c.dashed(low, high, Color::Neutral);
        }
        let steps = (0..=48).map(|k| f64::from(k) / 48.0);
        c.curve(steps.map(|t| see(pose(t).place(tip))), Color::Vector);
        for k in 0..=6 {
            let t = f64::from(k) / 6.0;
            let color = if k % 6 == 0 {
                Color::Motion
            } else {
                Color::Faint
            };
            let place = |x: f64, y: f64, z: f64| see(pose(t).place(s(x, y, z)));
            c.line(place(0.0, 0.0, 0.0), place(0.0, 0.0, -0.75), color);
            let plate = [(-0.22, -0.14), (0.22, -0.14), (0.22, 0.14), (-0.22, 0.14)];
            c.area(plate.map(|(x, y)| place(x, y, 0.0)), color);
            c.dot(place(0.0, 0.0, -0.75), Color::Vector);
        }
        let text = if is_screw {
            "a screw"
        } else {
            "the tip on a straight line"
        };
        c.label(v(left + 0.35, -1.2), text, Anchor::Center, Color::Neutral);
    }
    c
}

/// Three ways to connect poses of a flat body.
pub fn tracks() -> Canvas {
    let mut c = Canvas::new(v(-0.5, -0.75), v(10.2, 3.6), 65.0);
    let poses: Vec<Motor> = [
        (0.0, 0.2, 60.0),
        (0.9, 1.7, 20.0),
        (2.6, 1.9, -50.0),
        (3.3, 0.6, -40.0),
        (4.6, 0.1, 30.0),
        (5.9, 1.2, 60.0),
        (7.2, 2.2, 0.0),
        (8.9, 1.6, -40.0),
    ]
    .map(|(x, y, degrees)| {
        let turn = Rotor3::exp(Bivector3::E12 * f64::to_radians(degrees));
        Motor::from_parts(turn, s(x, y, 0.0))
    })
    .to_vec();
    let see = |p: Vector3| v(p.x, p.y);
    let last = poses.len() - 1;
    let times = |from: usize, to: usize| (40 * from..=40 * to).map(|k| k as f64 / 40.0);
    let in_pieces = times(0, last).map(|t| {
        let i = (t as usize).min(last - 1);
        poses[i].interpolate(poses[i + 1], t - i as f64).origin()
    });
    c.curve(in_pieces.map(see), Color::Faint);
    let smooth = times(1, last - 1).filter_map(|t| spline(&poses, t));
    c.curve(smooth.map(|m| see(m.pose.origin())), Color::Bivector);
    let track = times(0, last).filter_map(|t| through(&poses, t));
    c.curve(track.map(|m| see(m.origin())), Color::Motion);
    for pose in &poses {
        let place = |x: f64| see(pose.place(s(x, 0.0, 0.0)));
        c.arrow(place(0.0), place(0.55), Color::Vector);
        c.dot(place(0.0), Color::Vector);
    }
    for (y, text, color) in [
        (-0.1, "screw by screw", Color::Neutral),
        (-0.35, "through all poses", Color::Motion),
        (-0.6, "spline", Color::Bivector),
    ] {
        let line = if color == Color::Neutral {
            Color::Faint
        } else {
            color
        };
        c.line(v(6.6, y), v(7.1, y), line);
        c.label(v(7.2, y), text, Anchor::Left, color);
    }
    c
}

/// A robot arm with six joints: at home, and reaching forward with a weight.
pub fn arm() -> Canvas {
    let mut c = Canvas::new(v(-0.75, -0.4), v(5.6, 2.85), 115.0);
    let camera = Camera::new();
    let forward = Rotor3::exp(Bivector3::E31 * (TAU / 4.0));
    let [shoulder, elbow, wrist] = [(0.1, 0.4), (0.1, 1.0), (0.6, 1.0)];
    let at = |(x, z): (f64, f64), direction| Line::through(s(x, 0.0, z), direction);
    let arm = Arm {
        axes: [
            at((0.0, 0.0), Vector3::E3),
            at(shoulder, Vector3::E2),
            at(elbow, Vector3::E2),
            at(wrist, Vector3::E1),
            at(wrist, Vector3::E2),
            at(wrist, Vector3::E1),
        ],
        tool: Motor::from_parts(forward, s(0.7, 0.0, 1.0)),
    };
    // The points of the arm, and the joint after which each of them moves.
    let points = [
        (s(0.0, 0.0, 0.0), 0),
        (s(0.0, 0.0, 0.4), 0),
        (s(0.1, 0.0, 0.4), 0),
        (s(0.1, 0.0, 1.0), 1),
        (s(0.6, 0.0, 1.0), 2),
        (s(0.7, 0.0, 1.0), 5),
    ];
    let scale = 1.9;
    let side = Rotor3::exp(Bivector3::E12 * 0.75);
    for (left, angles) in [(0.0, [0.0; 6]), (2.9, [0.0, 0.75, -0.5, 0.0, 0.7, 0.0])] {
        let see = |p: Vector3| camera.see(side.rotate(p) * scale) + v(left, 0.0);
        let motions = arm.motions(angles);
        let places = points.map(|(point, joint)| motions[joint].place(point));
        // The floor under the arm.
        let floor = [(-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (-0.25, 0.25)];
        c.area(floor.map(|(x, y)| see(s(x, y, 0.0))), Color::Neutral);
        let is_home = left == 0.0;
        let middles = [
            s(0.0, 0.0, 0.2),
            places[2],
            places[3],
            places[4],
            places[4],
            places[4],
        ];
        for (i, (axis, middle)) in
            arm.axes_now(angles).into_iter().zip(middles).enumerate()
        {
            // Axes 4 and 6 are the same line at home.
            let (length, name) = match i {
                0 => (1.03, "1"),
                3 if is_home => (0.45, "4 = 6"),
                5 if is_home => continue,
                _ => (0.32, ["1", "2", "3", "4", "5", "6"][i]),
            };
            let back = if i == 0 { 0.0 } else { length * 0.7 };
            let ends = [
                middle - axis.direction * back,
                middle + axis.direction * length,
            ];
            c.dashed(see(ends[0]), see(ends[1]), Color::Motion);
            let label = see(middle + axis.direction * (length + 0.06));
            c.label(label, name, Anchor::Center, Color::Motion);
        }
        for pair in places.windows(2) {
            c.bar(see(pair[0]), see(pair[1]), Color::Neutral);
        }
        places[1..]
            .iter()
            .for_each(|&p| c.dot(see(p), Color::Neutral));
        if !is_home {
            let tool = places[5];
            c.arrow(see(tool), see(tool - s(0.0, 0.0, 0.3)), Color::Vector);
            c.dashed(see(tool + s(0.0, 0.0, 0.5)), see(tool), Color::Vector);
            c.label(
                see(tool - s(0.0, 0.0, 0.17)) - v(0.08, 0.0),
                "𝑊",
                Anchor::Right,
                Color::Vector,
            );
        }
    }
    c
}
