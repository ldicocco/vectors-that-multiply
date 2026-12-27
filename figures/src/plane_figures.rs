//! The figures of Volume 1, Part I, and of Chapter 11.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use bladeworks::plane::{Bivector2, Even2, Rotor2, Vector2};

use crate::canvas::{Anchor, Canvas, Color};

/// Shorthand for positions.
pub const fn v(x: f64, y: f64) -> Vector2 {
    Vector2::new(x, y)
}

fn unit(angle: f64) -> Vector2 {
    v(angle.cos(), angle.sin())
}

const ORIGIN: Vector2 = v(0.0, 0.0);

pub fn sum_and_product() -> Canvas {
    let mut c = Canvas::new(v(-0.4, -1.0), v(11.2, 4.4), 44.0);
    let (a, b) = (v(3.0, 0.5), v(1.0, 2.0));
    for (shift, title) in [(ORIGIN, "𝐚 + 𝐛"), (v(5.8, 0.0), "𝐚𝐛 = 𝐚·𝐛 + 𝐚∧𝐛")]
    {
        c.label(shift + v(2.0, -0.7), title, Anchor::Center, Color::Neutral);
    }
    c.dashed(a, a + b, Color::Faint);
    c.dashed(b, a + b, Color::Faint);
    c.arrow(ORIGIN, a, Color::Vector);
    c.arrow(ORIGIN, b, Color::Vector);
    c.arrow(ORIGIN, a + b, Color::Motion);
    c.label(a + v(0.15, -0.2), "𝐚", Anchor::Left, Color::Vector);
    c.label(b + v(-0.1, 0.25), "𝐛", Anchor::Right, Color::Vector);

    let s = v(5.8, 0.0);
    c.area([s, s + a, s + a + b, s + b], Color::Bivector);
    let foot = b.along(a).expect("a is not zero");
    c.dashed(s + b, s + foot, Color::Neutral);
    c.arrow(s, s + a, Color::Vector);
    c.arrow(s, s + b, Color::Vector);
    c.line(s + v(0.03, -0.14), s + foot + v(0.03, -0.14), Color::Motion);
    c.label(
        s + foot * 0.5 + v(0.05, -0.38),
        "along",
        Anchor::Center,
        Color::Motion,
    );
    c.label(
        s + (a + b) * 0.55 + v(0.4, 0.1),
        "area",
        Anchor::Center,
        Color::Bivector,
    );
    c.label(s + a + v(0.15, -0.2), "𝐚", Anchor::Left, Color::Vector);
    c.label(s + b + v(-0.1, 0.25), "𝐛", Anchor::Right, Color::Vector);
    c
}

pub fn ferry() -> Canvas {
    let mut c = Canvas::new(v(-2.9, -0.7), v(9.6, 4.1), 46.0);
    let current = v(1.2, 0.0);
    for (shift, through) in [(0.0, v(0.0, 2.75)), (4.6, v(-1.2, 2.497))] {
        let s = v(shift, 0.0);
        c.line(s + v(-1.7, 0.0), s + v(1.8, 0.0), Color::Neutral);
        c.line(s + v(-1.7, 3.0), s + v(1.8, 3.0), Color::Neutral);
        c.arrow(s, s + through, Color::Vector);
        c.arrow(s + through, s + through + current, Color::Bivector);
        c.arrow(s, s + through + current, Color::Motion);
    }
    c.label(
        v(-0.12, 1.5),
        "through the water",
        Anchor::Right,
        Color::Vector,
    );
    c.label(v(0.75, 1.3), "over ground", Anchor::Left, Color::Motion);
    c.label(v(1.35, 2.75), "current", Anchor::Left, Color::Bivector);
    c.label(
        v(0.0, -0.35),
        "steering straight",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(
        v(4.6, -0.35),
        "steering upstream",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn orientation() -> Canvas {
    let mut c = Canvas::new(v(-0.4, -0.9), v(12.9, 3.2), 44.0);
    let (a, b) = (v(2.0, 0.3), v(0.4, 1.5));
    let panels = [
        (0.0, a, b, "𝐚", "𝐛", "𝐚 ∧ 𝐛"),
        (4.1, b, a, "𝐛", "𝐚", "𝐛 ∧ 𝐚 = −𝐚 ∧ 𝐛"),
        (8.2, a, b + a * 0.45, "𝐚", "𝐛 + s𝐚", "𝐚 ∧ (𝐛 + s𝐚) = 𝐚 ∧ 𝐛"),
    ];
    for (shift, first, second, first_name, second_name, title) in panels {
        let s = v(shift, 0.0);
        c.area(
            [s, s + first, s + first + second, s + second],
            Color::Bivector,
        );
        c.arrow(s, s + first, Color::Vector);
        c.arrow(s + first, s + first + second, Color::Vector);
        let center = s + (first + second) / 2.0;
        let start = -FRAC_PI_2;
        let sweep = 1.5 * PI * first.wedge(second).xy.signum();
        c.turn(center, 0.32, start, start + sweep, Color::Bivector);
        let outside =
            |edge: Vector2, turn: f64| Rotor2::new(turn).rotate(edge) / edge.length();
        let turn = -FRAC_PI_2 * first.wedge(second).xy.signum();
        c.label(
            s + first / 2.0 + outside(first, turn) * 0.28,
            first_name,
            Anchor::Center,
            Color::Vector,
        );
        let gap = outside(second, turn) * 0.2;
        let anchor = if gap.x > 0.0 {
            Anchor::Left
        } else {
            Anchor::Center
        };
        c.label(
            s + first + second * 0.55 + gap,
            second_name,
            anchor,
            Color::Vector,
        );
        c.label(s + v(1.2, -0.65), title, Anchor::Center, Color::Neutral);
    }
    c
}

pub fn kepler() -> Canvas {
    let mut c = Canvas::new(v(-1.45, -0.78), v(2.2, 1.56), 230.0);
    // The orbit of the example `ch03_equal_areas`.
    let (mut position, mut velocity) = (v(0.5, 0.0), v(0.0, 10.5));
    let (dt, per_sector) = (1e-4, 700);
    let mut path = vec![position];
    for _ in 0..8231 {
        velocity += position * (-4.0 * PI * PI / position.length().powi(3) * dt);
        position += velocity * dt;
        path.push(position);
    }
    c.curve(path.iter().copied().step_by(20), Color::Neutral);
    for start in [0, 2300, 3900, 6600] {
        let arc = path[start..=start + per_sector].iter().copied().step_by(20);
        c.area(std::iter::once(ORIGIN).chain(arc), Color::Bivector);
    }
    c.dot(ORIGIN, Color::Motion);
    c.label(v(-0.03, 0.05), "Sun", Anchor::Right, Color::Motion);
    c
}

pub fn along_and_across() -> Canvas {
    let mut c = Canvas::new(v(-0.5, -0.6), v(5.6, 4.0), 56.0);
    let (a, b) = (v(2.0, 3.0), v(4.4, 1.1));
    let along = a.along(b).expect("b is not zero");
    c.dashed(ORIGIN, b * 1.05, Color::Faint);
    c.arrow(ORIGIN, b, Color::Neutral);
    c.arrow(ORIGIN, along, Color::Motion);
    c.arrow(along, a, Color::Bivector);
    c.arrow(ORIGIN, a, Color::Vector);
    c.label(a + v(-0.1, 0.2), "𝐚", Anchor::Right, Color::Vector);
    c.label(b + v(0.12, 0.0), "𝐛", Anchor::Left, Color::Neutral);
    c.label(
        along / 2.0 + v(0.1, -0.3),
        "(𝐚·𝐛)𝐛⁻¹",
        Anchor::Left,
        Color::Motion,
    );
    c.label(
        (along + a) / 2.0 + v(0.12, 0.1),
        "(𝐚∧𝐛)𝐛⁻¹",
        Anchor::Left,
        Color::Bivector,
    );
    c
}

pub fn circular() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -2.35), v(6.4, 5.2), 52.0);
    let radius = 2.0;
    c.curve(
        (0..=96).map(|i| radius * unit(TAU * f64::from(i) / 96.0)),
        Color::Faint,
    );
    let position = radius * v(1.0, 0.0) * Even2::from_polar(1.0, 0.7);
    let velocity = position * Bivector2 { xy: 0.75 };
    let acceleration = velocity * Bivector2 { xy: 0.75 };
    c.arrow(ORIGIN, radius * Vector2::E1, Color::Faint);
    c.turn(ORIGIN, 0.7, 0.0, 0.7, Color::Neutral);
    c.label(v(0.85, 0.3), "ωt", Anchor::Left, Color::Neutral);
    c.arrow(ORIGIN, position, Color::Vector);
    c.arrow(position, position + velocity, Color::Motion);
    c.arrow(position, position + acceleration, Color::Bivector);
    c.label(
        position * 0.42 + v(-0.1, 0.3),
        "𝐱",
        Anchor::Right,
        Color::Vector,
    );
    c.label(
        position + velocity + v(0.15, 0.2),
        "𝐱 ωI",
        Anchor::Left,
        Color::Motion,
    );
    c.label(
        position + v(0.15, -0.1),
        "−ω²𝐱 (inward)",
        Anchor::Left,
        Color::Bivector,
    );
    c.dot(position, Color::Vector);
    c
}

pub fn two_mirrors() -> Canvas {
    let mut c = Canvas::new(v(-3.0, -0.9), v(7.6, 4.3), 52.0);
    let (first, second) = (15f64.to_radians(), 55f64.to_radians());
    let x = 2.7 * unit(-5f64.to_radians());
    // The normals are perpendicular to the mirror lines.
    let normal = |angle: f64| unit(angle + FRAC_PI_2);
    let once = x.reflect(normal(first)).expect("unit normal");
    let twice = once.reflect(normal(second)).expect("unit normal");
    for (angle, name) in [(first, "first mirror"), (second, "second mirror")] {
        c.line(unit(angle) * -0.6, unit(angle) * 3.3, Color::Neutral);
        c.label(unit(angle) * 3.4, name, Anchor::Left, Color::Neutral);
    }
    c.arrow(ORIGIN, x, Color::Vector);
    c.arrow(ORIGIN, once, Color::Faint);
    c.arrow(ORIGIN, twice, Color::Vector);
    let angle = |v: Vector2| v.y.atan2(v.x);
    c.turn(ORIGIN, 1.2, first, second, Color::Neutral);
    c.label(
        unit((first + second) / 2.0) * 1.45,
        "θ/2",
        Anchor::Center,
        Color::Neutral,
    );
    c.turn(ORIGIN, 2.1, angle(x), angle(twice), Color::Motion);
    c.label(unit(1.0) * 2.35, "θ", Anchor::Center, Color::Motion);
    c.label(x + v(0.12, -0.05), "𝐱", Anchor::Left, Color::Vector);
    c.label(
        once + v(0.1, 0.05),
        "one reflection",
        Anchor::Left,
        Color::Neutral,
    );
    c.label(
        twice + v(-0.1, 0.12),
        "𝐱′ = R𝐱R̃",
        Anchor::Right,
        Color::Vector,
    );
    c
}

/// A panel of [`three_circles`]: its position, title, curve and range.
type Panel = (f64, &'static str, fn(f64) -> Vector2, f64);

/// The curves `e^(u φ)` for the three possible squares of `u`.
pub fn three_circles() -> Canvas {
    let mut c = Canvas::new(v(-1.8, -2.5), v(12.6, 4.8), 40.0);
    let panels: [Panel; 3] = [
        (0.0, "u² = −1: circle", |t| v(t.cos(), t.sin()), PI),
        (4.4, "u² = 0: line", |t| v(1.0, t), 1.7),
        (8.6, "u² = 1: hyperbola", |t| v(t.cosh(), t.sinh()), 1.25),
    ];
    for (shift, title, point, limit) in panels {
        let s = v(shift, 0.0);
        c.arrow(s + v(-1.5, 0.0), s + v(1.95, 0.0), Color::Faint);
        c.arrow(s + v(0.0, -1.7), s + v(0.0, 1.9), Color::Faint);
        let at = |i: i32| s + point(limit * f64::from(i) / 60.0);
        c.curve((-60..=60).map(at), Color::Motion);
        c.arrow(s, s + point(0.0), Color::Vector);
        c.arrow(s, s + point(0.8), Color::Vector);
        c.label(s + v(0.12, 1.75), "u", Anchor::Left, Color::Neutral);
        c.label(s + v(1.75, -0.25), "1", Anchor::Left, Color::Neutral);
        c.label(s + v(0.2, -2.2), title, Anchor::Center, Color::Neutral);
    }
    c
}
