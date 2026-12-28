//! The figures of Volume 4, Parts II and III: fitting, distances, learning, qubits.

use std::f64::consts::TAU;

use bladeworks::fit::{Sample, best_rotor, closest_pairs, toward_points};
use bladeworks::plane::Vector2;
use bladeworks::random::Random;
use bladeworks::rigid::Motor;
use bladeworks::round::{Capsule, closest_points};
use bladeworks::space::{Bivector3, Rotor3, Vector3};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, circle, s};

/// Directions of stars in a photo and in a catalog, before and after the best rotation.
pub fn stars() -> Canvas {
    let mut c = Canvas::new(v(-1.7, -1.45), v(7.6, 2.95), 90.0);
    let mut random = Random::new(5);
    let turn = Rotor3::exp(Bivector3::E12 * 1.1);
    let pairs = [0.2, 1.3, 1.9, 3.4, 4.6].map(|angle: f64| {
        let star = s(angle.cos(), angle.sin(), 0.0);
        let photo = turn.inverse().rotate(star);
        let error = Rotor3::exp(Bivector3::E12 * random.between(-0.22, 0.22));
        [error.rotate(photo), star]
    });
    let Some(best) = best_rotor(&pairs) else {
        return c;
    };
    let flat = |p: Vector3| v(p.x, p.y);
    for (left, rotor) in [(0.0, Rotor3::IDENTITY), (4.2, best)] {
        let center = v(left, 0.15);
        for [photo, star] in pairs {
            c.dashed(center, center + flat(star) * 1.2, Color::Neutral);
            c.arrow(center, center + flat(rotor.rotate(photo)), Color::Vector);
        }
        c.dot(center, Color::Neutral);
    }
    c.turn(v(0.0, 0.15), 0.45, -0.85, 1.1, Color::Motion);
    c.label(v(0.0, -1.3), "as measured", Anchor::Center, Color::Neutral);
    c.label(
        v(4.2, -1.3),
        "after the best rotation",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// Two scans of an outline, and the pairs of the closest points, in three rounds.
pub fn scans() -> Canvas {
    let mut c = Canvas::new(v(-1.5, -1.85), v(10.4, 3.2), 75.0);
    let outline = |angle: f64| {
        let radius = 0.95 + 0.22 * (2.0 * angle).sin() + 0.13 * (3.0 * angle).cos();
        s(radius * angle.cos(), radius * angle.sin(), 0.0)
    };
    let angles = |from: f64, to: f64, count: u32| {
        (0..count)
            .map(move |k| from + (to - from) * f64::from(k) / f64::from(count - 1))
    };
    let model: Vec<Sample> = angles(0.0, TAU, 80)
        .map(|angle| Sample {
            place: outline(angle),
            normal: Vector3::E1,
        })
        .collect();
    let away =
        Motor::from_parts(Rotor3::exp(Bivector3::E12 * 0.55), s(0.25, -0.1, 0.0));
    let scan: Vec<Vector3> = angles(0.25, 4.35, 26).map(outline).collect();
    let flat = |p: Vector3| v(p.x, p.y);
    let mut motion = away;
    let shown = [0, 3, 30];
    for round in 0..=30 {
        let pairs = closest_pairs(&scan, &model, motion, 1.0);
        if let Some(column) = shown.iter().position(|&r| r == round) {
            let shift: Vector2 = v(3.7, 0.0) * column as f64;
            c.curve(model.iter().map(|m| shift + flat(m.place)), Color::Neutral);
            for (point, other) in &pairs {
                c.line(
                    shift + flat(*point),
                    shift + flat(other.place),
                    Color::Motion,
                );
            }
            let points = scan.iter().map(|&p| shift + flat(motion.place(p)));
            c.curve(points, Color::Vector);
            let text = ["the first pairs", "after 3 rounds", "after 30 rounds"][column];
            c.label(shift + v(-0.1, -1.7), text, Anchor::Center, Color::Neutral);
        }
        let Some(step) = toward_points(&pairs) else {
            return c;
        };
        motion = step * motion;
    }
    c
}

/// Distances to four beacons do not fit together exactly.
pub fn beacons() -> Canvas {
    let mut c = Canvas::new(v(-0.75, -0.6), v(6.4, 3.9), 95.0);
    let (corner, size) = (v(0.0, 0.0), v(5.0, 2.8));
    let vehicle = v(2.1, 1.1);
    let places = [
        (corner, 0.13),
        (v(size.x, 0.0), -0.15),
        (size, 0.12),
        (v(0.0, size.y), 0.14),
    ];
    for (place, error) in places {
        let radius = (vehicle - place).length() + error;
        // Only the part of the circle that is in the hall.
        let toward = (vehicle - place).y.atan2((vehicle - place).x);
        let arc = (-16..=16).map(|k| toward + f64::from(k) * 0.018);
        c.curve(
            arc.map(|a| place + v(a.cos(), a.sin()) * radius),
            Color::Vector,
        );
        c.dashed(place, vehicle, Color::Neutral);
        c.dot(place, Color::Vector);
    }
    let walls = [corner, v(size.x, 0.0), size, v(0.0, size.y), corner];
    c.curve(walls, Color::Neutral);
    c.dot(vehicle, Color::Motion);
    c
}

/// Two bars with round ends, and the shortest way between them.
pub fn capsules() -> Canvas {
    let mut c = Canvas::new(v(-0.6, -0.7), v(8.2, 2.9), 80.0);
    let bar = |a: Vector2, b: Vector2, radius: f64| Capsule {
        ends: [s(a.x, a.y, 0.0), s(b.x, b.y, 0.0)],
        radius,
    };
    let flat = |p: Vector3| v(p.x, p.y);
    let pairs = [
        (
            bar(v(0.0, 0.3), v(2.2, 0.0), 0.3),
            bar(v(1.5, 0.95), v(2.6, 1.8), 0.2),
        ),
        (
            bar(v(4.0, 0.0), v(4.9, 1.5), 0.3),
            bar(v(5.6, 0.4), v(7.0, 0.8), 0.25),
        ),
    ];
    for (first, second) in pairs {
        for part in [first, second] {
            let [a, b] = part.ends.map(flat);
            let along = (b - a).y.atan2((b - a).x);
            let half = |center: Vector2, start: f64| {
                (0..=20).map(move |k| {
                    let angle = start + TAU * f64::from(k) / 40.0;
                    center + v(angle.cos(), angle.sin()) * part.radius
                })
            };
            let outline = half(b, along - TAU / 4.0).chain(half(a, along + TAU / 4.0));
            c.area(outline, Color::Neutral);
            c.line(a, b, Color::Neutral);
        }
        let [p, q] = closest_points(first.ends, second.ends);
        let way = (q - p) / (q - p).length();
        c.dashed(flat(p), flat(q), Color::Motion);
        let gap = [p + way * first.radius, q - way * second.radius].map(flat);
        c.line(gap[0], gap[1], Color::Motion);
        c.dot(flat(p), Color::Motion);
        c.dot(flat(q), Color::Motion);
    }
    c
}

/// A step along the slope leaves the circle of the rotors, and a turn does not.
pub fn steps() -> Canvas {
    let mut c = Canvas::new(v(-1.7, -1.35), v(7.4, 2.9), 90.0);
    let at = |center: Vector2, angle: f64, radius: f64| {
        center + v(angle.cos(), angle.sin()) * radius
    };
    let start = 0.35;
    for (left, is_turn) in [(0.0, false), (4.0, true)] {
        let center = v(left, 0.1);
        let circle = (0..=80).map(|k| at(center, TAU * f64::from(k) / 80.0, 1.0));
        c.curve(circle, Color::Neutral);
        let from = at(center, start, 1.0);
        c.arrow(center, from, Color::Vector);
        if is_turn {
            c.turn(center, 1.0, start, start + 0.9, Color::Motion);
            c.arrow(center, at(center, start + 0.9, 1.0), Color::Vector);
        } else {
            let aside = from + v(-start.sin(), start.cos()) * 1.1;
            c.arrow(from, aside, Color::Motion);
            let back = (aside - center) / (aside - center).length();
            c.dashed(aside, center + back, Color::Motion);
            c.arrow(center, center + back, Color::Vector);
        }
        c.dot(center, Color::Neutral);
        let text = if is_turn {
            "turn by a bivector"
        } else {
            "step aside, then scale"
        };
        c.label(v(left, -1.2), text, Anchor::Center, Color::Neutral);
    }
    c
}

/// Which unknowns of a small bundle adjustment occur together in an equation.
pub fn pattern() -> Canvas {
    let mut c = Canvas::new(v(-0.3, -0.5), v(6.1, 5.0), 90.0);
    let (cameras, points) = (4_u32, 14_u32);
    let mut random = Random::new(2);
    // The first number of each unknown, and how many it has.
    let size = |i: u32| if i < cameras { 6 } else { 3 };
    let first = |i: u32| (0..i).map(size).sum::<u32>();
    let total = first(cameras + points);
    let cell = 4.4 / f64::from(total);
    let mut block = |i: u32, j: u32, color| {
        let corner = v(f64::from(first(j)), -f64::from(first(i))) * cell + v(0.5, 4.4);
        let (width, height) = (f64::from(size(j)) * cell, f64::from(size(i)) * cell);
        let [right, down] = [v(width, 0.0), v(0.0, -height)];
        c.area(
            [corner, corner + right, corner + right + down, corner + down],
            color,
        );
    };
    for i in 0..cameras + points {
        block(
            i,
            i,
            if i < cameras {
                Color::Motion
            } else {
                Color::Vector
            },
        );
    }
    for camera in 0..cameras {
        for point in cameras..cameras + points {
            if random.between(0.0, 1.0) < 0.67 {
                block(camera, point, Color::Bivector);
                block(point, camera, Color::Bivector);
            }
        }
    }
    let edge = first(cameras);
    let middle = v(0.5 + f64::from(edge) * cell * 0.5, -0.3);
    c.label(middle, "cameras", Anchor::Center, Color::Motion);
    let middle = v(0.5 + f64::from(edge + total) * cell * 0.5, -0.3);
    c.label(middle, "points", Anchor::Center, Color::Vector);
    c
}

/// The path of the arrow of a qubit through the gates H, T, S and H.
pub fn walk() -> Canvas {
    let mut c = Canvas::new(v(-1.35, -1.2), v(2.7, 2.5), 125.0);
    let camera = Camera::new();
    let origin = v(0.0, 0.0);
    let globe = (0..=72).map(|k| f64::from(5 * k).to_radians());
    c.curve(globe.map(|a| v(a.cos(), a.sin())), Color::Faint);
    let ring = circle(Bivector3::E12, Vector3::E1, TAU);
    c.curve(ring.map(|x| camera.see(x)), Color::Faint);
    for (axis, name) in [
        (Vector3::E1, "𝐞₁"),
        (Vector3::E2, "𝐞₂"),
        (Vector3::E3, "𝐞₃"),
    ] {
        c.line(origin, camera.see(axis), Color::Neutral);
        let place = camera.see(axis * 1.14);
        c.label(place, name, Anchor::Center, Color::Neutral);
    }
    let diagonal = (Vector3::E1 + Vector3::E3) / 2.0_f64.sqrt();
    let half = TAU / 2.0;
    let gates = [
        ("H", diagonal * half),
        ("T", Vector3::E3 * (TAU / 8.0)),
        ("S", Vector3::E3 * (TAU / 4.0)),
        ("H", diagonal * half),
    ];
    let mut arrow = Vector3::E3;
    for (name, axis) in gates {
        let at = |t: f64| Rotor3::exp(axis.plane() * t).rotate(arrow);
        let path = (0..=40).map(|k| camera.see(at(f64::from(k) / 40.0)));
        c.curve(path, Color::Motion);
        // The middle of the way with S is hidden by an axis.
        let middle = if name == "S" { 0.2 } else { 0.5 };
        let place = camera.see(at(middle) * 1.12);
        c.label(place, name, Anchor::Center, Color::Motion);
        c.dot(camera.see(at(1.0)), Color::Vector);
        arrow = at(1.0);
    }
    c.dot(camera.see(Vector3::E3), Color::Vector);
    c.arrow(origin, camera.see(arrow), Color::Vector);
    c
}

/// The steps of teleportation, one line for each qubit, and time from left to right.
pub fn teleport() -> Canvas {
    let mut c = Canvas::new(v(-2.0, -0.75), v(10.6, 3.4), 70.0);
    let height = |qubit: u8| 2.0 - f64::from(qubit);
    // The places of the boxes on each line. The line has gaps there.
    let rows: [(u8, &str, &[f64]); 3] = [
        (0, "secret", &[4.2, 5.2]),
        (1, "0", &[0.8, 3.2, 5.2]),
        (2, "0", &[1.8, 6.3, 7.3, 8.3]),
    ];
    for (qubit, name, boxes) in rows {
        let mut start = 0.0;
        for x in boxes {
            let ends = [start, x - 0.3].map(|x| v(x, height(qubit)));
            c.line(ends[0], ends[1], Color::Neutral);
            start = x + 0.3;
        }
        let place = v(-0.15, height(qubit));
        c.label(place, name, Anchor::Right, Color::Neutral);
    }
    let boxed = |c: &mut Canvas, x: f64, qubit: u8, name: &str, color: Color| {
        let middle = v(x, height(qubit));
        let corners = [(-0.3, -0.3), (0.3, -0.3), (0.3, 0.3), (-0.3, 0.3)];
        c.area(corners.map(|(x, y)| middle + v(x, y)), color);
        c.label(middle, name, Anchor::Center, color);
    };
    let link = |c: &mut Canvas, x: f64, from: u8, to: u8, color: Color| {
        let way = height(to) - height(from);
        let end = height(to) - 0.3 * way.signum();
        c.line(v(x, height(from)), v(x, end), color);
        c.dot(v(x, height(from)), color);
    };
    boxed(&mut c, 0.8, 1, "H", Color::Vector);
    link(&mut c, 1.8, 1, 2, Color::Vector);
    boxed(&mut c, 1.8, 2, "X", Color::Vector);
    link(&mut c, 3.2, 0, 1, Color::Vector);
    boxed(&mut c, 3.2, 1, "X", Color::Vector);
    boxed(&mut c, 4.2, 0, "H", Color::Vector);
    for (qubit, x, name) in [(1, 6.3, "X"), (0, 7.3, "Z")] {
        boxed(&mut c, 5.2, qubit, "?", Color::Motion);
        c.dashed(v(5.5, height(qubit)), v(x, height(qubit)), Color::Motion);
        c.dashed(v(x, height(qubit)), v(x, height(2) + 0.3), Color::Motion);
        boxed(&mut c, x, 2, name, Color::Motion);
    }
    c.label(v(8.1, height(2)), "secret", Anchor::Left, Color::Neutral);
    c
}

/// Four strings on five qubits, and an error that disagrees with some of their letters.
pub fn answers() -> Canvas {
    let mut c = Canvas::new(v(-1.9, -0.75), v(9.1, 5.6), 62.0);
    let error = (2, 'Y');
    let column = |qubit: usize| 0.95 * qubit as f64;
    let boxed = |c: &mut Canvas, at: Vector2, color: Color| {
        let corners = [(-0.36, -0.33), (0.36, -0.33), (0.36, 0.33), (-0.36, 0.33)];
        c.area(corners.map(|(x, y)| at + v(x, y)), color);
    };
    for qubit in 0..5 {
        let at = v(column(qubit), 4.15);
        let (letter, color) = if qubit == error.0 {
            boxed(&mut c, at, Color::Motion);
            (error.1, Color::Motion)
        } else {
            ('I', Color::Neutral)
        };
        c.label(at, &letter.to_string(), Anchor::Center, color);
    }
    c.label(v(-0.6, 4.15), "error", Anchor::Right, Color::Motion);
    c.label(
        v(5.6, 4.15),
        "changed answer?",
        Anchor::Center,
        Color::Neutral,
    );
    for (row, string) in ["XZZXI", "IXZZX", "XIXZZ", "ZXIXZ"].iter().enumerate() {
        let height = 3.0 - row as f64;
        for (qubit, letter) in string.chars().enumerate() {
            let at = v(column(qubit), height);
            let color = match letter {
                'I' => Color::Faint,
                _ if qubit == error.0 && letter != error.1 => {
                    boxed(&mut c, at, Color::Motion);
                    Color::Motion
                }
                _ => Color::Vector,
            };
            c.label(at, &letter.to_string(), Anchor::Center, color);
        }
        // In the column of the error, a different letter anticommutes with it.
        let letter = string.chars().nth(error.0);
        let differs = letter.is_some_and(|letter| letter != 'I' && letter != error.1);
        let (text, color) = if differs {
            ("yes", Color::Motion)
        } else {
            ("no", Color::Neutral)
        };
        c.label(v(5.6, height), text, Anchor::Center, color);
        let name = format!("question {}", row + 1);
        c.label(v(-0.6, height), &name, Anchor::Right, Color::Neutral);
    }
    c
}

/// Where an electron is found on a chain of atoms, at three times.
pub fn chain() -> Canvas {
    let mut c = Canvas::new(v(-1.0, -0.65), v(11.5, 4.9), 62.0);
    let sites = 81;
    let place = |site: usize| 0.12 * site as f64;
    for (row, time) in [2.0, 8.0, 16.0].into_iter().enumerate() {
        let floor = 2.9 - 1.4 * row as f64;
        // The two components for each atom, turned a little in many steps.
        let mut parts = vec![[0.0_f64; 2]; sites];
        parts[sites / 2][0] = 1.0;
        let step = 0.01_f64;
        let (sin, cos) = step.sin_cos();
        for _ in 0..(time / step).round() as u32 {
            for site in 0..sites - 1 {
                let ([a, b], [d, e]) = (parts[site], parts[site + 1]);
                parts[site] = [cos * a - sin * e, sin * d + cos * b];
                parts[site + 1] = [cos * d - sin * b, sin * a + cos * e];
            }
        }
        c.line(v(0.0, floor), v(place(sites - 1), floor), Color::Neutral);
        for (site, [x, y]) in parts.iter().enumerate() {
            let height = 3.6 * (x * x + y * y);
            if height > 0.004 {
                let foot = v(place(site), floor);
                c.bar(foot, foot + v(0.0, height), Color::Vector);
            }
        }
        let text = format!("time {time:.0}");
        c.label(v(0.0, floor + 0.3), &text, Anchor::Left, Color::Neutral);
    }
    let middle = place(sites / 2);
    c.dot(v(middle, 0.1), Color::Motion);
    c.label(v(middle, -0.3), "start", Anchor::Center, Color::Motion);
    c
}

/// The part, the board, and the six places from which the camera looks at the part.
pub fn cell() -> Canvas {
    let mut c = Canvas::new(v(-4.3, -1.35), v(7.6, 4.45), 80.0);
    let camera = Camera::new();
    let side = Rotor3::exp(Bivector3::E12 * 0.75);
    let see = |p: Vector3| camera.see(side.rotate(p) * 13.0);
    // The middle of the upper face is the origin. All lengths are in meters.
    let plate = |height: f64| {
        [
            (-0.08, -0.055),
            (0.08, -0.055),
            (0.08, 0.055),
            (-0.08, 0.055),
        ]
        .map(|(x, y)| see(s(x, y, height)))
    };
    let (top, bottom) = (plate(0.0), plate(-0.03));
    c.area(bottom, Color::Neutral);
    for (a, b) in top.into_iter().zip(bottom) {
        c.line(a, b, Color::Neutral);
    }
    c.area(top, Color::Neutral);
    let holes = [
        (-0.06, -0.035, 0.005),
        (0.06, -0.035, 0.005),
        (0.06, 0.035, 0.004),
        (-0.06, 0.035, 0.004),
        (-0.03, 0.0, 0.008),
        (0.03, 0.0, 0.008),
    ];
    for (x, y, radius) in holes {
        let rim = circle(Bivector3::E12, Vector3::E1 * radius, TAU);
        c.curve(rim.map(|p| see(p + s(x, y, 0.0))), Color::Vector);
    }
    c.bar(
        see(s(0.0, 0.0, 0.0)),
        see(s(0.0, 0.0, 0.06)),
        Color::Neutral,
    );
    // The board, with its marks.
    let board = |x: f64, y: f64| see(s(x - 0.03, y - 0.21, -0.03));
    let corners = [
        (-0.09, -0.065),
        (0.09, -0.065),
        (0.09, 0.065),
        (-0.09, 0.065),
    ];
    c.area(corners.map(|(x, y)| board(x, y)), Color::Faint);
    let marks = (0..35).map(|i| (f64::from(i % 7) - 3.0, f64::from(i / 7) - 2.0));
    c.specks(
        marks.map(|(x, y)| board(x * 0.025, y * 0.025)),
        Color::Neutral,
    );
    c.label(board(0.118, -0.01), "board", Anchor::Center, Color::Neutral);
    // The places of the camera, as small pyramids that look at the part.
    let views = [
        (0.0, 0.643, 0.766),
        (0.0, -0.174, 0.985),
        (-0.643, 0.0, 0.766),
        (0.643, 0.0, 0.766),
        (0.455, -0.455, 0.766),
        (-0.455, 0.455, 0.766),
    ];
    for (number, (x, y, z)) in (1..).zip(views) {
        let look = s(-x, -y, z);
        // Closer than in the program, so that the picture is not too large.
        let place = look * 0.2;
        let Some(turn) = Rotor3::between(Vector3::E3, -look) else {
            continue;
        };
        let frame = [(-1.0, -0.75), (1.0, -0.75), (1.0, 0.75), (-1.0, 0.75)]
            .map(|(x, y)| see(place + turn.rotate(s(x, y, 1.6) * 0.012)));
        c.dashed(see(place), see(Vector3::default()), Color::Faint);
        c.area(frame, Color::Motion);
        for corner in frame {
            c.line(see(place), corner, Color::Motion);
        }
        let text = number.to_string();
        let above = see(place) + v(0.0, 0.2);
        c.label(above, &text, Anchor::Center, Color::Motion);
    }
    c
}

/// Three measured values with their spreads, next to a limit.
pub fn verdicts() -> Canvas {
    let mut c = Canvas::new(v(-1.6, -0.75), v(9.9, 3.35), 70.0);
    // A tenth of a millimeter is 4.5 wide.
    let x = |value: f64| 45.0 * value;
    let limit = 0.1;
    c.dashed(v(x(limit), -0.1), v(x(limit), 2.35), Color::Motion);
    c.label(v(x(limit), -0.4), "limit", Anchor::Center, Color::Motion);
    c.line(v(0.0, -0.1), v(0.0, 2.35), Color::Neutral);
    c.label(v(0.0, -0.4), "drawing", Anchor::Center, Color::Neutral);
    let rows = [
        ("hole 5", 0.037, 0.004, "good", Color::Bivector),
        ("hole 6", 0.089, 0.007, "open", Color::Neutral),
        ("hole 4", 0.150, 0.006, "bad", Color::Motion),
    ];
    for (height, (name, value, spread, verdict, color)) in
        [2.0, 1.15, 0.3].into_iter().zip(rows)
    {
        let [low, high] = [-2.0, 2.0].map(|k| v(x(value + k * spread), height));
        c.bar(low, high, color);
        c.dot(v(x(value), height), color);
        c.label(v(-0.25, height), name, Anchor::Right, Color::Neutral);
        c.label(v(7.9, height), verdict, Anchor::Left, color);
    }
    c
}
