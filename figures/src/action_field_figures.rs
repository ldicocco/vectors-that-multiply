//! The figures of Volume 3, Part V: fields from an action.

use std::f64::consts::{PI, TAU};

use bladeworks::fields::{Source, field_line, split, static_field};
use bladeworks::plane::Vector2;
use bladeworks::space::{Rotor3, Vector3};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, s};

/// Numbers from `low` to `high` at equal distances.
fn range(low: f64, high: f64, steps: u32) -> impl Iterator<Item = f64> + Clone {
    (0..=steps).map(move |i| low + (high - low) * f64::from(i) / f64::from(steps))
}

/// A spring between two points: a zigzag with straight ends.
fn spring(from: Vector2, to: Vector2, size: f64) -> Vec<Vector2> {
    let along = to - from;
    let across = v(-along.y, along.x) * (size / along.length());
    let teeth = (1..=9_u32).map(|k| {
        let side = match k {
            1 | 9 => 0.0,
            k if k % 2 == 0 => 1.0,
            _ => -1.0,
        };
        from + along * (0.15 + 0.07 * f64::from(k)) + across * side
    });
    std::iter::once(from).chain(teeth).chain([to]).collect()
}

pub fn chain() -> Canvas {
    let mut c = Canvas::new(v(-0.3, -0.85), v(9.4, 3.9), 66.0);
    let shape = |x: f64| 0.55 * (PI * x).sin() + 0.18 * (3.0 * PI * x).sin();
    for (level, beads) in [(2.2, 5_u32), (1.1, 17), (0.0, 0)] {
        let at = |x: f64| v(8.8 * x, level - 0.4 + shape(x));
        if beads == 0 {
            c.curve(range(0.0, 1.0, 120).map(at), Color::Vector);
            continue;
        }
        let places: Vec<_> = range(0.0, 1.0, beads + 1).map(at).collect();
        for ends in places.windows(2) {
            c.curve(spring(ends[0], ends[1], 0.07), Color::Neutral);
        }
        for &place in &places[1..places.len() - 1] {
            c.dot(place, Color::Motion);
        }
    }
    c
}

pub fn sheet() -> Canvas {
    let mut c = Canvas::new(v(-2.5, -1.75), v(10.4, 3.6), 62.0);
    let camera = Camera::new();
    // The height of a string over the place and the time: a standing wave.
    let wave = |x: f64, t: f64| 0.5 * (PI * x).sin() * (1.6 * PI * t).cos();
    let bump = |x: f64, t: f64| 0.75 * ((PI * x).sin() * (PI * t).sin()).powi(6);
    for (shift, size) in [(0.0, 0.0), (5.3, 1.0)] {
        let place = |x: f64, t: f64| {
            let height = wave(x, t) + size * bump(x, t);
            camera.see(s(3.0 * t - 1.5, 3.0 * x - 1.5, height)) + v(shift, 0.0)
        };
        let color = |x: f64, t: f64| {
            if size * bump(x, t) > 0.02 {
                Color::Motion
            } else {
                Color::Vector
            }
        };
        for fixed in range(0.0, 1.0, 12) {
            let along: Vec<_> = range(0.0, 1.0, 60).collect();
            for ends in along.windows(2) {
                let [a, b] = [ends[0], ends[1]];
                let middle = (a + b) / 2.0;
                c.line(place(fixed, a), place(fixed, b), color(fixed, middle));
                c.line(place(a, fixed), place(b, fixed), color(middle, fixed));
            }
        }
        c.label(
            place(1.0, 0.5) + v(0.45, -0.3),
            "time",
            Anchor::Center,
            Color::Neutral,
        );
        c.label(
            place(0.5, 1.0) + v(0.0, -0.75),
            "place",
            Anchor::Center,
            Color::Neutral,
        );
    }
    c
}

pub fn spacetime_box() -> Canvas {
    let mut c = Canvas::new(v(-1.6, -0.75), v(7.2, 3.6), 72.0);
    let corners = [v(0.5, 0.0), v(3.5, 0.0), v(3.5, 2.2), v(0.5, 2.2)];
    c.area(corners, Color::Bivector);
    // Lines of the flow: some stay, some leave through a wall, some enter.
    let flow = |x: f64, t: f64| v(x + 0.55 * t + 0.09 * t * t * (x - 1.2), t);
    for x in [-0.6, 0.0, 0.6, 1.2, 1.8, 2.4, 3.0] {
        let line: Vec<_> = range(-0.45, 2.55, 40).map(|t| flow(x, t)).collect();
        let [before, end] = [line[line.len() - 2], line[line.len() - 1]];
        c.curve(line, Color::Vector);
        c.arrow(before, end, Color::Vector);
    }
    c.arrow(v(-1.2, -0.45), v(-1.2, 1.0), Color::Neutral);
    c.label(v(-1.05, 0.9), "time", Anchor::Left, Color::Neutral);
    c.label(
        v(2.0, -0.62),
        "what was there",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(
        v(2.0, 2.68),
        "what is there later",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(
        v(3.95, 0.45),
        "through the wall",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

pub fn tension() -> Canvas {
    let mut c = Canvas::new(v(-2.45, -1.6), v(10.7, 3.2), 62.0);
    for (shift, left) in [(0.0, -1.0), (5.8, 1.0)] {
        let flat = |x: Vector3| v(x.x + shift, x.y);
        let sources = [
            Source::charge(left, -Vector3::E1),
            Source::charge(1.0, Vector3::E1),
        ];
        let inside = |x: Vector3| x.x.abs() < 2.35 && x.y.abs() < 1.5;
        for (center, sign) in [(Vector3::E1, 1.0), (-Vector3::E1, left)] {
            let field = |x: Vector3| split(static_field(&sources, x))[0] * sign;
            for i in 0..16 {
                let angle = TAU * (f64::from(i) + 0.5) / 16.0;
                let start = center + Vector3::new(angle.cos(), angle.sin(), 0.0) * 0.1;
                let far = |x: Vector3| (x + center).length() > 0.1;
                let line: Vec<_> = field_line(field, start, 0.02)
                    .take_while(|&x| inside(x) && far(x))
                    .take(2000)
                    .collect();
                // A line between unlike charges is drawn only once.
                let arrives =
                    line.last().is_some_and(|&x| (x + center).length() < 0.13);
                if !(arrives && center.x < 0.0) {
                    c.curve(line.into_iter().step_by(3).map(flat), Color::Faint);
                }
            }
        }
        c.dashed(v(shift, -1.5), v(shift, 1.5), Color::Neutral);
        for (x, charge) in [(-1.0, left), (1.0, 1.0)] {
            let at = v(shift + x, 0.0);
            c.arrow(at, at + v(0.7 * x * left, 0.0), Color::Motion);
            c.dot(at, Color::Motion);
            let sign = if charge > 0.0 { "+" } else { "−" };
            c.label(at + v(0.0, 0.3), sign, Anchor::Center, Color::Motion);
        }
    }
    c
}

/// The angle of a pendulum in a twist: one full turn around the place zero.
fn twist(x: f64) -> f64 {
    4.0 * x.exp().atan()
}

pub fn pendulums() -> Canvas {
    let mut c = Canvas::new(v(-4.7, -1.65), v(9.4, 3.3), 66.0);
    // The row runs to the right, and we look at it from the front and a bit from above.
    let see = |x: Vector3| v(x.x - 0.28 * x.y, x.z - 0.42 * x.y);
    let tip = |x: f64| {
        let (sin, cos) = twist(1.1 * x).sin_cos();
        s(x, -sin, -cos)
    };
    let axis = |x: f64| s(x, 0.0, 0.0);
    let places: Vec<_> = range(-4.2, 4.2, 56).collect();
    // First those that point away from us.
    let (front, behind): (Vec<_>, Vec<_>) =
        places.iter().partition(|&&x| tip(x).y < 0.2);
    for (group, color) in [(behind, Color::Faint), (front, Color::Vector)] {
        for x in group {
            c.line(see(axis(x)), see(tip(x)), color);
            c.dot(see(tip(x)), Color::Motion);
        }
    }
    c.line(see(axis(-4.5)), see(axis(4.5)), Color::Neutral);
    c
}

pub fn meeting() -> Canvas {
    let mut c = Canvas::new(v(-3.2, -0.55), v(8.4, 4.1), 62.0);
    let (speed, factor) = (0.6_f64, 1.25_f64);
    let place = |x: f64, t: f64| v(x * 0.19, 1.6 + t * 0.105);
    // The place of the outer edge of the two twists, from the exact solution.
    let outer = |t: f64| ((factor * speed * t).cosh() / speed).asinh() / factor;
    for side in [1.0, -1.0] {
        let line = range(-18.0, 18.0, 160).map(|t| place(side * outer(t), t));
        c.curve(line, Color::Vector);
        // The way before the meeting, continued.
        let shift = (1.0 / speed).ln() / factor;
        let alone = |t: f64| place(side * (speed * t - shift), t);
        c.dashed(alone(-18.0), alone(18.0), Color::Neutral);
    }
    c.arrow(v(-3.0, 0.0), v(-3.0, 1.4), Color::Neutral);
    c.label(v(-2.85, 1.3), "time", Anchor::Left, Color::Neutral);
    // Right: the row before, during and after.
    let row = |x: f64, t: f64| {
        let wave = speed * (factor * x).sinh() / (factor * speed * t).cosh();
        4.0 * wave.atan()
    };
    for (t, level) in [(-14.0, 0.15), (0.0, 1.6), (14.0, 3.05)] {
        let line = range(-14.0, 14.0, 160)
            .map(|x| v(3.6 + 0.1 * x, level + 0.075 * row(x, t)));
        c.curve(line, Color::Motion);
    }
    c
}

pub fn sphere() -> Canvas {
    let mut c = Canvas::new(v(-2.1, -2.05), v(4.2, 4.1), 78.0);
    let camera = Camera::new();
    let size = 1.9;
    c.curve(
        range(0.0, TAU, 90).map(|a| v(a.cos(), a.sin()) * size),
        Color::Faint,
    );
    let (e1, e2, e3) = (Vector3::E1, Vector3::E2, Vector3::E3);
    // From corner to corner; the arrow starts along the first side.
    let mut arrow = e2;
    for [from, to] in [[e1, e2], [e2, e3], [e3, e1]] {
        let place = |a: f64| from * a.cos() + to * a.sin();
        let side = range(0.0, PI / 2.0, 40).map(|a| camera.see(place(a) * size));
        c.curve(side, Color::Neutral);
        let plane = from.wedge(to);
        for part in 0..4 {
            let angle = PI / 8.0 * f64::from(part);
            let turned = Rotor3::new(plane, angle).map_or(arrow, |r| r.rotate(arrow));
            let foot = place(angle) * size;
            c.arrow(
                camera.see(foot),
                camera.see(foot + turned * 0.55),
                Color::Vector,
            );
        }
        arrow = Rotor3::new(plane, PI / 2.0).map_or(arrow, |r| r.rotate(arrow));
    }
    c.arrow(
        camera.see(e1 * size),
        camera.see(e1 * size + arrow * 0.55),
        Color::Motion,
    );
    c
}

pub fn two_ways() -> Canvas {
    let mut c = Canvas::new(v(-4.6, -1.75), v(9.2, 3.5), 66.0);
    // The potential goes around the coil and becomes weaker outside.
    for radius in [0.55, 0.95, 1.4] {
        let ring = range(0.0, TAU, 72).map(|a| v(a.cos(), a.sin()) * radius);
        c.curve(ring, Color::Faint);
        for k in 0..4 {
            let angle = TAU * (f64::from(k) + 0.5) / 4.0;
            let (sin, cos) = angle.sin_cos();
            let (at, along) = (v(cos, sin) * radius, v(-sin, cos) * (0.16 / radius));
            c.arrow(at - along, at + along, Color::Bivector);
        }
    }
    let coil = range(0.0, TAU, 36).map(|a| v(a.cos(), a.sin()) * 0.2);
    c.area(coil, Color::Motion);
    for side in [1.0, -1.0] {
        let way = |x: f64| v(x, side * 1.2 * (1.0 - (x / 4.0).powi(2)));
        c.curve(range(-4.0, 4.0, 80).map(way), Color::Vector);
        c.arrow(way(1.9), way(2.1), Color::Vector);
    }
    for x in [-4.0, 4.0] {
        c.dot(v(x, 0.0), Color::Neutral);
    }
    c
}

pub fn edges() -> Canvas {
    let mut c = Canvas::new(v(-0.6, -0.6), v(6.4, 3.2), 74.0);
    let place = |i: u32, j: u32| v(1.7 * f64::from(i), 1.0 * f64::from(j));
    c.area(
        [place(1, 0), place(2, 0), place(2, 1), place(1, 1)],
        Color::Bivector,
    );
    for j in 0..3 {
        c.line(place(0, j), place(3, j), Color::Neutral);
    }
    for i in 0..4 {
        c.line(place(i, 0), place(i, 2), Color::Neutral);
        for j in 0..3 {
            let at = place(i, j);
            // An angle chosen without any reason, for each point.
            let angle = f64::from((i * 5 + j * 7 + i * j * 3) % 12) * TAU / 12.0;
            c.area(
                range(0.0, TAU, 36).map(|a| at + v(a.cos(), a.sin()) * 0.24),
                Color::Faint,
            );
            c.arrow(at, at + v(angle.cos(), angle.sin()) * 0.24, Color::Vector);
        }
    }
    let middle = (place(1, 0) + place(2, 1)) / 2.0;
    c.turn(middle, 0.24, 0.4, 5.2, Color::Bivector);
    c.label(place(3, 1) + v(0.35, 0.0), "ψ", Anchor::Left, Color::Vector);
    c.label(
        place(1, 2) + v(0.85, 0.2),
        "A",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(middle + v(0.45, 0.0), "F", Anchor::Left, Color::Bivector);
    c
}
