//! The figures of Volume 2, Part I: turning frames, orbits, rigid bodies and screws.

use std::f64::consts::{FRAC_PI_2, TAU};

use bladeworks::mechanics::{Inertia, Motion, RigidBody, euler_step};
use bladeworks::plane::{Even2, Rotor2, Vector2};
use bladeworks::space::{Bivector3, Rotor3};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, circle, disk, s};

/// A circle in the plane, as points.
fn ring(center: Vector2, radius: f64) -> impl Iterator<Item = Vector2> {
    (0..=72).map(move |i| {
        center + Rotor2::new(TAU * f64::from(i) / 72.0).rotate(v(radius, 0.0))
    })
}

pub fn turntable() -> Canvas {
    let mut c = Canvas::new(v(-2.7, -2.7), v(11.2, 5.7), 42.0);
    // The puck of `ch02_turntable`: straight across in four seconds, at a quarter turn
    // per second.
    let line = |t: f64| v(-2.0 + t, 0.5);
    let on_table = |t: f64| Rotor2::new(-FRAC_PI_2 * t).rotate(line(t));
    let right = v(5.8, 0.0);
    for (center, title) in [(v(0.0, 0.0), "from the room"), (right, "from the table")] {
        c.area(ring(center, 2.3), Color::Faint);
        c.dot(center, Color::Neutral);
        c.label(center + v(0.0, 2.6), title, Anchor::Center, Color::Neutral);
    }
    c.arrow(line(0.0), line(4.0), Color::Vector);
    c.curve(
        (0..=160).map(|i| right + on_table(f64::from(i) / 40.0)),
        Color::Vector,
    );
    for second in 0..=4 {
        let t = f64::from(second);
        c.dot(line(t), Color::Vector);
        c.dot(right + on_table(t), Color::Vector);
        c.label(
            line(t) + v(0.0, 0.25),
            &format!("{second}"),
            Anchor::Center,
            Color::Neutral,
        );
        let at = on_table(t);
        let out = at.normalized().unwrap_or(Vector2::E1) * 0.25;
        c.label(
            right + at + out,
            &format!("{second}"),
            Anchor::Center,
            Color::Neutral,
        );
    }
    c.turn(v(0.0, 0.0), 1.9, -1.1, -0.3, Color::Motion);
    c
}

pub fn spiral() -> Canvas {
    let mut c = Canvas::new(v(-2.5, -2.2), v(9.4, 4.4), 48.0);
    type State = Motion<Vector2>;
    let gravity = |x: Vector2| x * (-1.0 / x.length().powi(3));
    let rate = |state: State| Motion {
        position: state.velocity,
        velocity: gravity(state.position),
    };
    let start = Motion {
        position: v(1.0, 0.0),
        velocity: v(0.0, 1.0),
    };
    let dt = TAU / 150.0;
    let euler: &dyn Fn(State) -> State = &|state| euler_step(state, dt, rate);
    let leapfrog: &dyn Fn(State) -> State = &|state| state.leapfrog(dt, gravity);
    let panels = [(0.0, "Euler", euler), (4.6, "leapfrog", leapfrog)];
    for (shift, title, step) in panels {
        let center = v(shift, 0.0);
        c.dot(center, Color::Motion);
        c.label(center + v(-2.0, 1.85), title, Anchor::Left, Color::Neutral);
        let path = std::iter::successors(Some(start), |&state| Some(step(state)));
        let path = path.take(900).map(|state| state.position);
        let path = path.take_while(|x| x.length() < 1.95).map(|x| center + x);
        c.curve(path, Color::Vector);
    }
    c
}

pub fn torque() -> Canvas {
    let mut c = Canvas::new(v(-0.6, -0.7), v(11.0, 2.9), 48.0);
    // Two doors seen from above, pushed with the same force.
    for (shift, arm, name) in [(0.0, 1.1, "small area"), (5.6, 3.6, "large area")] {
        let hinge = v(shift, 0.0);
        let at = hinge + v(arm, 0.0);
        let force = v(0.0, 1.5);
        c.line(hinge, hinge + v(4.0, 0.0), Color::Neutral);
        c.dot(hinge, Color::Neutral);
        c.label(
            hinge + v(0.0, -0.3),
            "hinge",
            Anchor::Center,
            Color::Neutral,
        );
        c.area([hinge, at, at + force, hinge + force], Color::Bivector);
        c.arrow(hinge, at, Color::Vector);
        c.arrow(at, at + force, Color::Motion);
        c.label(at + v(0.12, 1.3), "𝐅", Anchor::Left, Color::Motion);
        c.label(
            hinge + v(arm / 2.0, -0.3),
            "𝐱",
            Anchor::Center,
            Color::Vector,
        );
        c.label(
            hinge + v(arm / 2.0, 0.75),
            "𝐱 ∧ 𝐅",
            Anchor::Center,
            Color::Bivector,
        );
        c.label(hinge + v(2.0, 1.9), name, Anchor::Center, Color::Neutral);
    }
    c
}

pub fn eccentricity() -> Canvas {
    let mut c = Canvas::new(v(-4.2, -2.6), v(6.4, 5.0), 62.0);
    // An ellipse with half axis 2.4 and eccentricity 0.6 around the focus at the
    // origin.
    let (a, e) = (2.4, 0.6);
    let at = |angle: f64| {
        let r = a * (1.0 - e * e) / (1.0 + e * angle.cos());
        Rotor2::new(angle).rotate(v(r, 0.0))
    };
    c.curve(
        (0..=120).map(|i| at(TAU * f64::from(i) / 120.0)),
        Color::Neutral,
    );
    c.dot(v(0.0, 0.0), Color::Motion);
    let size = 0.75;
    for (degrees, name) in [(65.0_f64, true), (150.0, false), (255.0, false)] {
        let angle = degrees.to_radians();
        let position = at(angle);
        c.dashed(v(0.0, 0.0), position, Color::Faint);
        let unit = Rotor2::new(angle).rotate(v(size, 0.0));
        let eccentricity = v(e * size, 0.0);
        // The arrow from x: first the sum of both, then back by the unit vector.
        c.arrow(position, position + unit, Color::Vector);
        c.arrow(
            position + unit,
            position + unit + eccentricity,
            Color::Motion,
        );
        c.arrow(position, position + unit + eccentricity, Color::Bivector);
        if name {
            c.label(position + v(0.0, 0.5), "𝐱/r", Anchor::Right, Color::Vector);
            c.label(
                position + unit + v(0.2, 0.2),
                "𝐞",
                Anchor::Center,
                Color::Motion,
            );
            c.label(
                position + v(0.62, 0.25),
                "h𝐯/k",
                Anchor::Left,
                Color::Bivector,
            );
        }
    }
    c.arrow(v(0.0, 0.0), v(e * size, 0.0), Color::Motion);
    c
}

pub fn square() -> Canvas {
    let mut c = Canvas::new(v(-2.3, -2.1), v(9.8, 4.2), 50.0);
    // z = a cos s + b I sin s, and its square.
    let (a, b) = (1.5, 0.75);
    let root = |s: f64| Even2::new(a * s.cos(), b * s.sin());
    let draw = |z: Even2| v(z.scalar, z.bivector.xy);
    let right = v(4.9, 0.0);
    let shrink = 0.8;
    let turn = |n: i32| (0..=n).map(move |i| TAU * f64::from(i) / f64::from(n));
    c.curve(turn(96).map(|s| draw(root(s))), Color::Vector);
    c.curve(
        turn(96).map(|s| right + draw(root(s) * root(s)) * shrink),
        Color::Motion,
    );
    c.dot(v(0.0, 0.0), Color::Neutral);
    c.dot(right, Color::Neutral);
    for i in 0..6 {
        let s = TAU * f64::from(i) / 12.0;
        let (z, name) = (root(s), format!("{i}"));
        let out = |x: Vector2| x.normalized().unwrap_or(Vector2::E1) * 0.24;
        c.dot(draw(z), Color::Vector);
        c.dot(draw(-z), Color::Vector);
        for point in [draw(z), draw(-z)] {
            c.label(point + out(point), &name, Anchor::Center, Color::Neutral);
        }
        let point = draw(z * z) * shrink;
        c.dot(right + point, Color::Motion);
        // Away from the middle of the ellipse, not from the focus.
        let middle = v((a * a - b * b) / 2.0 * shrink, 0.0);
        c.label(
            right + point + out(point - middle),
            &name,
            Anchor::Center,
            Color::Neutral,
        );
    }
    c.label(v(0.0, -1.7), "U", Anchor::Center, Color::Vector);
    c.label(right + v(0.6, -1.7), "U²", Anchor::Center, Color::Motion);
    c
}

pub fn momentum_sphere() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -2.1), v(5.4, 4.7), 70.0);
    let camera = Camera::new();
    let radius = 1.8;
    c.area(ring(v(0.0, 0.0), radius), Color::Faint);
    let inertia = Inertia {
        yz: 1.0,
        zx: 2.0,
        xy: 3.0,
    };
    // Starting momenta near the three axes, as normals of the planes.
    let mut starts = Vec::new();
    for tilt in [0.15, 0.32, 0.48] {
        for sign in [1.0, -1.0] {
            starts.push((s(tilt, 0.0, sign * 1.0), Color::Bivector));
            starts.push((s(sign * 1.0, 0.0, tilt * 2.6), Color::Vector));
        }
    }
    // The two curves that cross at the middle axis.
    let Inertia { yz, zx, xy } = inertia;
    let edge = ((1.0 / yz - 1.0 / zx) / (1.0 / zx - 1.0 / xy)).sqrt();
    for (x, z) in [(1.0, edge), (-1.0, edge), (1.0, -edge), (-1.0, -edge)] {
        starts.push((s(x, 0.0, z), Color::Motion));
    }
    for (direction, color) in starts {
        let Some(direction) = direction.normalized() else {
            continue;
        };
        let start = RigidBody {
            inertia,
            attitude: Rotor3::IDENTITY,
            momentum: direction.plane() * radius,
        };
        let mut piece = Vec::new();
        let path =
            std::iter::successors(Some(start), |body| Some(body.free_step(0.02)));
        let mut gone = false;
        for body in path.take(1500).step_by(5) {
            let point = body.momentum.dual();
            // Once around is enough.
            let away = (point - start.momentum.dual()).length();
            if gone && away < 0.04 {
                piece.push(camera.see(start.momentum.dual()));
                break;
            }
            gone |= away > 0.1;
            if camera.is_in_front(point) {
                piece.push(camera.see(point));
            } else if !piece.is_empty() {
                c.curve(piece.drain(..), color);
            }
        }
        c.curve(piece, color);
    }
    for (axis, name, shift) in [
        (s(1.0, 0.0, 0.0), "𝐞₂₃", v(-0.3, -0.12)),
        (s(0.0, 1.0, 0.0), "𝐞₃₁", v(0.32, 0.0)),
        (s(0.0, 0.0, 1.0), "𝐞₁₂", v(0.0, 0.2)),
    ] {
        let end = camera.see(axis * 2.15);
        c.arrow(camera.see(axis * radius), end, Color::Neutral);
        c.label(end + shift, name, Anchor::Center, Color::Neutral);
    }
    c
}

pub fn force_lines() -> Canvas {
    let mut c = Canvas::new(v(-0.4, -1.9), v(13.2, 4.3), 46.0);
    // Two forces whose lines cross: the sum acts along the line through the crossing.
    let crossing = v(2.6, 1.3);
    let forces = [v(1.5, -0.55), v(0.9, 1.0)];
    let starts = [crossing - forces[0] * 1.6, crossing - forces[1] * 2.4];
    for (start, force) in starts.into_iter().zip(forces) {
        c.dashed(start, crossing + force * 0.7, Color::Faint);
        c.arrow(start, start + force, Color::Vector);
    }
    let sum = forces[0] + forces[1];
    c.dashed(crossing - sum * 0.7, crossing + sum * 0.7, Color::Faint);
    c.arrow(crossing, crossing + sum * 0.6, Color::Motion);
    c.dot(crossing, Color::Neutral);
    c.label(
        v(2.6, -1.5),
        "two forces, one line",
        Anchor::Center,
        Color::Neutral,
    );
    // A pair of opposite forces: a torque, the same everywhere.
    let middle = v(9.6, 0.9);
    let arm = v(0.0, 0.9);
    c.area(
        [
            middle - arm,
            middle - arm + v(1.7, 0.0),
            middle + arm + v(1.7, 0.0),
            middle + arm,
        ],
        Color::Bivector,
    );
    for sign in [1.0, -1.0] {
        let at = middle + arm * sign;
        c.dashed(at - v(2.2, 0.0), at + v(2.4, 0.0), Color::Faint);
        let from = if sign > 0.0 { at + v(1.7, 0.0) } else { at };
        c.arrow(from, from - v(1.7 * sign, 0.0), Color::Vector);
    }
    c.turn(middle + v(0.85, 0.0), 0.42, -1.2, 3.3, Color::Bivector);
    c.label(
        v(10.4, -1.5),
        "a pair of forces, no line",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn precession() -> Canvas {
    let mut c = Canvas::new(v(-2.4, -0.9), v(4.8, 3.9), 74.0);
    let camera = Camera::new();
    let see = |p| camera.see(p);
    let tip = s(0.0, 0.0, 0.0);
    // The axis of the top, tilted, and the circle it follows.
    let tilt = Rotor3::exp(Bivector3::E31 * 0.5);
    let axis = tilt.rotate(s(0.0, 0.0, 2.2));
    let around: Vec<_> = circle(Bivector3::E12, axis, TAU).map(see).collect();
    c.curve(around, Color::Faint);
    c.dashed(tip_of(&camera, 0.0), tip_of(&camera, 2.7), Color::Faint);
    c.line(see(tip), see(axis), Color::Neutral);
    disk(
        &mut c,
        &camera,
        axis * 0.62,
        tilt.rotate_plane(Bivector3::E12),
        0.85,
    );
    // The weight, and the change of the momentum it causes.
    let center = axis * 0.62;
    c.arrow(see(center), see(center + s(0.0, 0.0, -0.9)), Color::Vector);
    c.label(
        see(center + s(0.0, 0.0, -0.9)) + v(-0.12, 0.05),
        "𝐅",
        Anchor::Right,
        Color::Vector,
    );
    c.arrow(see(axis), see(axis + s(0.0, 0.8, 0.0)), Color::Motion);
    c.dot(see(tip), Color::Neutral);
    c
}

fn tip_of(camera: &Camera, height: f64) -> Vector2 {
    camera.see(s(0.0, 0.0, height))
}

/// The point closest to the center moves on by 30° in every revolution.
pub fn rosette() -> Canvas {
    let mut c = Canvas::new(v(-4.0, -4.0), v(6.8, 6.0), 52.0);
    let (closest, e, ratio) = (1.0, 0.58, 12.0 / 13.0);
    let at = |angle: f64| {
        let r = closest * (1.0 + e) / (1.0 + e * (ratio * angle).cos());
        Rotor2::new(angle).rotate(v(r, 0.0))
    };
    let turns = 4;
    c.curve(
        (0..=120 * turns).map(|i| at(TAU * f64::from(i) / 120.0)),
        Color::Neutral,
    );
    c.dot(v(0.0, 0.0), Color::Motion);
    for turn in 0..=3 {
        let position = at(TAU / ratio * f64::from(turn));
        c.dashed(v(0.0, 0.0), position, Color::Faint);
        c.dot(position, Color::Vector);
    }
    c
}

/// A probe pushed off center, with its outline at equal distances of time.
pub fn thruster() -> Canvas {
    let mut c = Canvas::new(v(-1.4, -0.7), v(11.4, 4.8), 48.0);
    // Without the slow roll of `ch08_thruster`, the motion stays in the plane.
    let (push, spin_up, dt) = (0.16, 0.032, 0.02);
    let start = (Motion::<Vector2>::default(), 0.0);
    let path: Vec<(Vector2, f64)> = (0..=540_i32)
        .scan(start, |(center, angle), step| {
            let now = (center.position, *angle);
            let time = f64::from(step) * dt;
            *angle = 0.5 * spin_up * (time + dt).powi(2);
            let force = Rotor2::new(*angle).rotate(v(push, 0.0));
            *center = center.kick(force, dt).drift(dt);
            Some(now)
        })
        .collect();
    c.curve(path.iter().map(|&(x, _)| x), Color::Neutral);
    for &(center, angle) in path.iter().step_by(135) {
        let turn = Rotor2::new(angle);
        let place = |x: f64, y: f64| center + turn.rotate(v(x, y));
        let corners = [(-0.4, -0.22), (0.4, -0.22), (0.4, 0.22), (-0.4, 0.22)];
        c.area(corners.map(|(x, y)| place(x, y)), Color::Bivector);
        c.arrow(place(-1.15, -0.12), place(-0.42, -0.12), Color::Vector);
        c.dot(center, Color::Neutral);
    }
    c
}
