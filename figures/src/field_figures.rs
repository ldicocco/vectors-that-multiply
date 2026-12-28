//! The figures of Volume 3, Parts I and II: fields and their derivatives.

use std::iter::successors;

use std::f64::consts::{PI, TAU};

use bladeworks::Blade;
use bladeworks::fields::{Source, field_line, ring, split, static_field};
use bladeworks::grid::GridField;
use bladeworks::plane::Vector2;
use bladeworks::space::{Bivector3, Vector3};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, circle};

/// Follows a field from `start` until `inside` is false, in steps of the same length.
fn streamline(
    field: impl Fn(Vector2) -> Vector2,
    start: Vector2,
    inside: impl Fn(Vector2) -> bool,
) -> Vec<Vector2> {
    let step = 0.02;
    let direction = |x| field(x).normalized();
    successors(Some(start), |&x| {
        let middle = x + direction(x)? * (step / 2.0);
        Some(x + direction(middle)? * step)
    })
    .take_while(|&x| inside(x))
    .take(5000)
    .enumerate()
    .filter_map(|(i, x)| (i % 5 == 0).then_some(x))
    .collect()
}

pub fn cylinder() -> Canvas {
    let mut c = Canvas::new(v(-3.6, -2.5), v(7.2, 5.0), 62.0);
    // `v = e1 - x⁻¹ e1 x⁻¹`, where `x⁻¹ e1 x⁻¹` is `e1` reflected at `x`, over `x²`.
    let flow = |x: Vector2| {
        let r2 = x.length_squared();
        let mirrored = x * (2.0 * x.x / r2) - Vector2::E1;
        Vector2::E1 - mirrored / r2
    };
    for i in 0..10 {
        let height = 0.35 + 0.4 * f64::from(i / 2);
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let line = streamline(flow, v(-3.4, sign * height), |x| x.x < 3.4);
        c.curve(line, Color::Vector);
    }
    let circle = (0..72).map(|i| (5.0 * f64::from(i)).to_radians());
    let circle = circle.map(|angle| v(angle.cos(), angle.sin()));
    c.area(circle, Color::Neutral);
    for (x, y, color) in [(-1.0, 0.0, Color::Motion), (1.0, 0.0, Color::Motion)] {
        c.dot(v(x, y), color);
    }
    for y in [1.0, -1.0] {
        c.arrow(v(-0.6, y * 1.12), v(0.75, y * 1.12), Color::Motion);
    }
    c
}

pub fn cyclone() -> Canvas {
    // One unit is 100 km.
    let mut c = Canvas::new(v(-6.4, -5.3), v(12.8, 10.0), 40.0);
    let wind = |x: Vector2| {
        let turning = v(-x.y, x.x);
        let size = 2.0 * 20.0 * 3.0 / (9.0 + x.length_squared());
        Vector2::E1 * 8.0 + (turning - x * 0.25) * size
    };
    let grid = (-6..=6).flat_map(|x| (-4..=4).map(move |y| (x, y)));
    for (x, y) in grid.filter(|&place| place != (0, 0)) {
        let at = v(f64::from(x), f64::from(y));
        let arrow = wind(at) * 0.032;
        c.arrow(at - arrow * 0.5, at + arrow * 0.5, Color::Vector);
    }
    let place = v(1.5, 1.0);
    for e in [Vector2::E1, Vector2::E2] {
        c.dashed(place - e, place + e, Color::Motion);
        c.dot(place + e, Color::Motion);
        c.dot(place - e, Color::Motion);
    }
    c.label(v(0.0, 0.0), "L", Anchor::Center, Color::Bivector);
    c.line(v(-5.9, -4.95), v(-2.9, -4.95), Color::Neutral);
    c.label(v(-2.7, -4.95), "300 km", Anchor::Left, Color::Neutral);
    c
}

pub fn cells() -> Canvas {
    let mut c = Canvas::new(v(-0.6, -0.6), v(9.0, 4.2), 56.0);
    let cells = [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (1, 2), (2, 1)];
    let sides = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let place = |(i, j): (i32, i32)| v(f64::from(i), f64::from(j));
    for (shift, all) in [(v(0.0, 0.0), true), (v(4.8, 0.0), false)] {
        for cell in cells.into_iter().filter(|_| all) {
            let corners = [(0, 0), (1, 0), (1, 1), (0, 1)];
            let square = corners.map(|at| shift + place(cell) + place(at));
            c.area(square, Color::Bivector);
        }
        for cell in cells {
            let corner = shift + place(cell);
            for side in sides {
                let outer = !cells.contains(&(cell.0 + side.0, cell.1 + side.1));
                let normal = place(side);
                let middle = corner + v(0.5, 0.5) + normal * 0.5;
                let along = v(-normal.y, normal.x);
                if outer {
                    c.line(middle - along * 0.5, middle + along * 0.5, Color::Bivector);
                    c.arrow(middle, middle + normal * 0.42, Color::Motion);
                } else if all {
                    // Two neighbors, side by side.
                    let from = middle + along * 0.16;
                    c.arrow(from, from + normal * 0.3, Color::Neutral);
                }
            }
        }
    }
    c
}

pub fn cut() -> Canvas {
    let mut c = Canvas::new(v(-3.6, -2.5), v(7.2, 5.0), 56.0);
    let edge = |angle: f64| {
        let r = 1.9 + 0.35 * (2.0 * angle).cos() + 0.15 * (3.0 * angle).sin();
        v(1.2 * r * angle.cos(), r * angle.sin())
    };
    let center = v(-0.7, 0.25);
    let hole = |angle: f64| center + v(angle.cos(), angle.sin()) * 0.62;
    let around = (0..90).map(|i| (4.0 * f64::from(i)).to_radians());
    c.area_with_hole(around.clone().map(edge), around.map(hole), Color::Bivector);
    for angle in (0..8).map(|i| (45.0 * f64::from(i) + 20.0).to_radians()) {
        let along = edge(angle + 0.01) - edge(angle - 0.01);
        if let Some(along) = along.normalized() {
            let at = edge(angle);
            c.arrow(at, at + v(along.y, -along.x) * 0.55, Color::Motion);
        }
        let at = hole(angle);
        c.arrow(at, at + (center - at) * 0.6, Color::Motion);
    }
    c.dot(center, Color::Vector);
    let far = edge(0.35);
    c.dashed(center, far, Color::Vector);
    c.dot(far, Color::Vector);
    c.label(center + v(0.0, -0.95), "𝐲", Anchor::Center, Color::Vector);
    c.label(far + v(-0.2, -0.3), "𝐱", Anchor::Center, Color::Vector);
    c.label(v(3.2, 1.3), "𝐧", Anchor::Center, Color::Motion);
    c
}

pub fn places() -> Canvas {
    let mut c = Canvas::new(v(-0.5, -0.9), v(9.6, 4.0), 56.0);
    for i in 0..=3 {
        let i = f64::from(i);
        c.line(v(i, 0.0), v(i, 3.0), Color::Faint);
        c.line(v(0.0, i), v(3.0, i), Color::Faint);
    }
    // What belongs to the point (1, 1).
    let at = v(1.0, 1.0);
    c.area(
        [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| at + v(x, y)),
        Color::Bivector,
    );
    c.turn(at + v(0.5, 0.5), 0.2, 0.3, 5.6, Color::Bivector);
    c.arrow(at, at + Vector2::E1, Color::Vector);
    c.arrow(at, at + Vector2::E2, Color::Vector);
    c.dot(at, Color::Motion);
    c.label(at + v(-0.2, -0.25), "1", Anchor::Center, Color::Motion);
    c.label(at + v(0.5, -0.25), "𝐞₁", Anchor::Center, Color::Vector);
    c.label(at + v(-0.25, 0.5), "𝐞₂", Anchor::Center, Color::Vector);
    c.label(at + v(1.3, 0.55), "𝐞₁₂", Anchor::Center, Color::Bivector);
    // The way around a face, and what leaves a point.
    let corner = v(4.4, 0.6);
    let side = 1.8;
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .map(|(x, y)| corner + v(x, y) * side);
    c.area(square, Color::Bivector);
    for (from, to) in [(0, 1), (1, 2), (3, 2), (0, 3)] {
        c.arrow(square[from], square[to], Color::Vector);
    }
    let middle = corner + v(0.5, 0.5) * side;
    c.turn(middle, 0.32, 0.3, 5.6, Color::Bivector);
    for (direction, sign) in [
        (v(0.0, -1.0), "+"),
        (v(1.0, 0.0), "+"),
        (v(0.0, 1.0), "−"),
        (v(-1.0, 0.0), "−"),
    ] {
        c.label(
            middle + direction * 1.15,
            sign,
            Anchor::Center,
            Color::Vector,
        );
    }
    let point = v(7.9, 1.5);
    for (direction, sign) in [
        (Vector2::E1, "+"),
        (Vector2::E2, "+"),
        (-Vector2::E1, "−"),
        (-Vector2::E2, "−"),
    ] {
        let end = point + direction;
        let (from, to) = if sign == "+" {
            (point, end)
        } else {
            (end, point)
        };
        c.arrow(from, to, Color::Vector);
        let beside = v(direction.y, -direction.x) * 0.22;
        c.label(
            point + direction * 0.6 + beside,
            sign,
            Anchor::Center,
            Color::Vector,
        );
    }
    c.dot(point, Color::Motion);
    for (x, text) in [
        (1.5, "where the numbers live"),
        (5.3, "∇ ∧ 𝐯 on a face"),
        (7.9, "∇ · 𝐯 at a point"),
    ] {
        c.label(v(x, -0.6), text, Anchor::Center, Color::Neutral);
    }
    c
}

/// The lines on which a field of numbers has a given value, as short pieces.
fn contour(field: &GridField<f64, 2>, level: f64) -> Vec<[Vector2; 2]> {
    let [n, m] = field.size();
    let cells = (0..n - 1).flat_map(|i| (0..m - 1).map(move |j| [i, j]));
    cells
        .filter_map(|[i, j]| {
            let corners = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]];
            let corners = corners.map(|point| {
                let [x, y] = point.map(|i| i as f64);
                (v(x, y), field.at(Blade::SCALAR, point) - level)
            });
            let sides = corners.into_iter().zip(corners.into_iter().cycle().skip(1));
            let mut crossings = sides
                .filter(|((_, a), (_, b))| (*a < 0.0) != (*b < 0.0))
                .map(|((p, a), (q, b))| p + (q - p) * (a / (a - b)));
            Some([crossings.next()?, crossings.next()?])
        })
        .collect()
}

pub fn cable() -> Canvas {
    let mut c = Canvas::new(v(-34.0, -34.0), v(68.0, 68.0), 5.2);
    let size = [66, 66];
    let metal = |[x, y]: [usize; 2]| match x.abs_diff(33).max(y.abs_diff(33)) {
        0..=16 => Some(1.0),
        32.. => Some(0.0),
        _ => None,
    };
    let point = [Blade::SCALAR];
    let mut potential =
        GridField::from_fn(size, point, |_, at| metal(at).unwrap_or(0.0));
    let rest = |potential: &GridField<f64, 2>| {
        let laplacian = potential.nabla().nabla();
        GridField::from_fn(size, point, |blade, at| {
            metal(at).map_or(-laplacian.at(blade, at), |_| 0.0)
        })
    };
    let mut right = GridField::zero(size);
    right.add_scaled(&rest(&potential), -1.0);
    if let Some((free, _)) = GridField::solve(rest, &right, 1e-9) {
        potential.add_scaled(&free, 1.0);
    }
    let square = |r: f64| [v(-r, -r), v(r, -r), v(r, r), v(-r, r)];
    c.area(square(32.0), Color::Faint);
    c.area(square(16.0), Color::Neutral);
    for level in (1..10).map(|i| f64::from(i) / 10.0) {
        let center = v(33.0, 33.0);
        let pieces = contour(&potential, level).into_iter();
        c.pieces(pieces.map(|x| x.map(|x| x - center)), Color::Bivector);
    }
    let gradient = potential.outer();
    let along = |k: u32, [i, j]: [usize; 2]| gradient.at(Blade::vector(k), [i, j]);
    for [i, j] in (3..=63)
        .step_by(6)
        .flat_map(|i| (3..=63).step_by(6).map(move |j| [i, j]))
        .filter(|&at| metal(at).is_none())
    {
        // The average of the two edges that meet at the point.
        let field = -v(
            along(0, [i, j]) + along(0, [i - 1, j]),
            along(1, [i, j]) + along(1, [i, j - 1]),
        ) / 2.0;
        let at = v(i as f64, j as f64) - v(33.0, 33.0);
        c.arrow(at - field * 28.0, at + field * 28.0, Color::Vector);
    }
    c
}

pub fn dipoles() -> Canvas {
    let mut c = Canvas::new(v(-3.0, -3.0), v(12.6, 6.0), 46.0);
    let flat = |x: Vector3| v(x.x, x.z);
    let limit = 2.9;
    let inside = |x: Vector3| x.x.abs() < limit && x.z.abs() < limit;
    // Every fifth point is enough for a smooth curve.
    let draw = |c: &mut Canvas, shift: Vector2, line: Vec<Vector3>| {
        let thinned = line.iter().step_by(5).chain(line.last());
        c.curve(thinned.map(|&x| shift + flat(x)), Color::Vector);
    };
    let head = |c: &mut Canvas, at: Vector2, direction: Vector3| {
        if let Some(along) = flat(direction).normalized() {
            c.arrow(at - along * 0.1, at + along * 0.1, Color::Vector);
        }
    };

    // Two charges.
    let half = Vector3::E3 * 0.8;
    let pair = [Source::charge(1.0, half), Source::charge(-1.0, -half)];
    let electric = |x: Vector3| split(static_field(&pair, x))[0];
    for i in 0..16 {
        let angle = TAU * (f64::from(i) + 0.5) / 16.0;
        let start = half + Vector3::new(angle.sin(), 0.0, angle.cos()) * 0.1;
        let line = field_line(electric, start, 0.02)
            .take_while(|&x| inside(x) && (x + half).length() > 0.1);
        draw(&mut c, v(0.0, 0.0), line.take(2000).collect());
    }
    // The other half of the lines that leave the picture.
    for i in 0..16 {
        let angle = TAU * (f64::from(i) + 0.5) / 16.0;
        let start = -half + Vector3::new(angle.sin(), 0.0, angle.cos()) * 0.1;
        let line: Vec<_> = field_line(|x| -electric(x), start, 0.02)
            .take_while(|&x| inside(x) && (x - half).length() > 0.1)
            .take(2000)
            .collect();
        if line.last().is_some_and(|&x| (x - half).length() > 0.2) {
            draw(&mut c, v(0.0, 0.0), line);
        }
    }
    head(&mut c, v(0.0, 0.0), -Vector3::E3);
    for (at, sign) in [(half, "+"), (-half, "−")] {
        c.dot(flat(at), Color::Motion);
        c.label(flat(at) + v(0.24, 0.0), sign, Anchor::Center, Color::Motion);
    }

    // A ring of current, cut by the plane of the drawing.
    let shift = v(6.6, 0.0);
    let axes = [Vector3::E1 * 0.8, Vector3::E2 * 0.8];
    let wire = ring(1.0, Vector3::default(), axes, 240);
    let magnetic = |x: Vector3| split(static_field(&wire, x))[1];
    for x in [0.0, 0.18, 0.34, 0.48, 0.6] {
        for side in [1.0, -1.0] {
            let start = Vector3::E1 * (side * x);
            for sign in [1.0, -1.0] {
                let line = field_line(|x| magnetic(x) * sign, start, 0.02)
                    .enumerate()
                    .take_while(|&(i, x)| inside(x) && (i < 10 || x.z * sign > 0.0))
                    .map(|(_, x)| x);
                draw(&mut c, shift, line.take(2000).collect());
            }
        }
    }
    head(&mut c, shift, Vector3::E3);
    // The current comes toward the viewer on the left and goes away on the right.
    for (x, mark) in [(-0.8, "⊙"), (0.8, "⊗")] {
        c.label(shift + v(x, 0.0), mark, Anchor::Center, Color::Motion);
    }
    c
}

pub fn winding() -> Canvas {
    let mut c = Canvas::new(v(-2.5, -1.7), v(5.0, 3.4), 92.0);
    let camera = Camera::new();
    let axes = [Vector3::E1, Vector3::E2];
    let wire = ring(1.0, Vector3::default(), axes, 90);
    let field = |x: Vector3| {
        let [_, b] = split(static_field(&wire, x));
        let from_axis = Vector3::new(x.x, x.y, 0.0);
        let around = Vector3::E3.cross(from_axis);
        b + around * (0.1 / (TAU * from_axis.length_squared()))
    };
    let line: Vec<_> = field_line(field, Vector3::E1 * 0.6, 0.02)
        .step_by(3)
        .take(1000)
        .collect();
    let axis = [-1.4, 1.4].map(|z| camera.see(Vector3::E3 * z));
    c.curve(axis, Color::Motion);
    let hoop = circle(Bivector3::E12, Vector3::E1, TAU);
    c.curve(hoop.map(|x| camera.see(x)), Color::Motion);
    c.curve(line.into_iter().map(|x| camera.see(x)), Color::Vector);
    c
}

pub fn capacitor() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -2.5), v(10.0, 5.0), 56.0);
    let ellipse = |center: Vector2, width: f64, from: f64, to: f64| {
        (0..=48).map(move |i| {
            let angle = from + (to - from) * f64::from(i) / 48.0;
            center + v(width * angle.cos(), 0.18 * width * angle.sin())
        })
    };
    // A loop around the wire, a flat surface in it, and one that avoids the wire.
    let low = v(0.0, -1.5);
    c.arrow(v(0.0, -2.4), v(0.0, -0.35), Color::Motion);
    c.arrow(v(0.0, 0.35), v(0.0, 2.3), Color::Motion);
    for y in [-0.35, 0.35] {
        c.area(ellipse(v(0.0, y), 1.0, 0.0, TAU), Color::Neutral);
    }
    c.area(ellipse(low, 1.6, 0.0, TAU), Color::Bivector);
    let bulge = (0..=48).map(|i| {
        let angle = TAU / 2.0 * f64::from(i) / 48.0;
        low + v(1.6 * angle.cos(), 1.5 * angle.sin().sqrt())
    });
    c.area(bulge, Color::Vector);
    c.curve(ellipse(low, 1.6, 0.0, TAU), Color::Bivector);
    c.label(v(-1.95, -1.5), "1", Anchor::Center, Color::Bivector);
    c.label(v(-1.75, -0.3), "2", Anchor::Center, Color::Vector);
    c.label(v(0.3, 1.9), "𝑖", Anchor::Center, Color::Motion);

    // The energy flows in from the sides.
    let shift = v(4.8, 0.0);
    for (y, sign) in [(0.9, "−"), (-0.9, "+")] {
        c.area(
            [
                (-1.6, y - 0.06),
                (1.6, y - 0.06),
                (1.6, y + 0.06),
                (-1.6, y + 0.06),
            ]
            .map(|(x, y)| shift + v(x, y)),
            Color::Neutral,
        );
        c.label(shift + v(1.85, y), sign, Anchor::Center, Color::Neutral);
    }
    c.arrow(shift + v(0.0, -2.3), shift + v(0.0, -0.98), Color::Motion);
    c.arrow(shift + v(0.0, 0.98), shift + v(0.0, 2.3), Color::Motion);
    for x in [-1.2, -0.6, 0.0, 0.6, 1.2] {
        c.arrow(shift + v(x, -0.78), shift + v(x, 0.78), Color::Vector);
    }
    for (x, y) in [-1.0, 1.0]
        .into_iter()
        .flat_map(|x| [-0.45, 0.0, 0.45].map(|y| (x, y)))
    {
        c.arrow(
            shift + v(x * 2.5, y),
            shift + v(x * 1.75, y),
            Color::Bivector,
        );
    }
    c.label(shift + v(0.3, 0.0), "𝐄", Anchor::Center, Color::Vector);
    c
}

/// Arrows of the electric field along a wave that runs along `e1`.
fn wave_arrows(c: &mut Canvas, shift: Vector2, field: impl Fn(f64) -> Vector3) {
    // The wave runs to the right, and the camera looks at it a little from above.
    let see = |x: Vector3| shift + v(x.x + 0.25 * x.y, x.z + 0.35 * x.y);
    c.arrow(
        see(Vector3::default()),
        see(Vector3::E1 * 5.6),
        Color::Neutral,
    );
    let tips = (0..=100).map(|i| f64::from(i) * 0.05);
    c.curve(tips.map(|x| see(Vector3::E1 * x + field(x))), Color::Vector);
    for x in (0..=20).map(|i| f64::from(i) * 0.25) {
        let from = Vector3::E1 * x;
        c.arrow(see(from), see(from + field(x)), Color::Vector);
    }
}

pub fn waves() -> Canvas {
    let mut c = Canvas::new(v(-0.8, -1.5), v(13.6, 3.0), 46.0);
    let rate = TAU / 2.5;
    wave_arrows(&mut c, v(0.0, 0.0), |x| {
        Vector3::E3 * (0.9 * (rate * x).cos())
    });
    wave_arrows(&mut c, v(6.8, 0.0), |x| {
        (Vector3::E3 * (rate * x).cos() - Vector3::E2 * (rate * x).sin()) * 0.9
    });
    c
}

pub fn surface() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -2.2), v(11.2, 4.5), 52.0);
    let index = 1.333;
    // The three rays.
    let angle = 53.12_f64.to_radians();
    let along = angle.sin() / index;
    let below = v(along, -(1.0 - along * along).sqrt());
    c.area(
        [(-2.3, 0.0), (2.3, 0.0), (2.3, -2.1), (-2.3, -2.1)].map(|(x, y)| v(x, y)),
        Color::Vector,
    );
    c.arrow(
        v(-angle.sin(), angle.cos()) * 2.3,
        v(0.0, 0.0),
        Color::Motion,
    );
    c.arrow(
        v(0.0, 0.0),
        v(angle.sin(), angle.cos()) * 2.3,
        Color::Motion,
    );
    c.arrow(v(0.0, 0.0), below * 2.1, Color::Motion);
    c.dashed(v(0.0, -2.0), v(0.0, 2.1), Color::Neutral);
    c.arrow(v(0.0, 0.0), v(0.0, 0.9), Color::Bivector);
    c.label(v(0.2, 1.05), "𝐧", Anchor::Center, Color::Bivector);
    c.label(v(-1.3, 0.62), "𝐤", Anchor::Center, Color::Motion);
    c.label(v(1.55, 0.72), "−𝐧𝐤𝐧", Anchor::Center, Color::Motion);

    // The reflected part against the angle.
    let origin = v(3.6, -1.8);
    let place = |degrees: f64, part: f64| origin + v(degrees / 90.0 * 3.8, part * 3.6);
    c.arrow(origin, origin + v(4.1, 0.0), Color::Neutral);
    c.arrow(origin, origin + v(0.0, 3.9), Color::Neutral);
    let curve = |vertical: bool| {
        (0..=90).map(move |degrees| {
            let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
            let below = (1.0 - (sin / index).powi(2)).sqrt();
            let (a, b) = if vertical {
                (index * cos, below)
            } else {
                (cos, index * below)
            };
            place(f64::from(degrees), ((a - b) / (a + b)).powi(2))
        })
    };
    c.curve(curve(false), Color::Vector);
    c.curve(curve(true), Color::Motion);
    for degrees in [30.0, 60.0, 90.0] {
        let at = place(degrees, 0.0);
        c.line(at, at + v(0.0, 0.08), Color::Neutral);
        c.label(
            at - v(0.0, 0.25),
            &format!("{degrees}°"),
            Anchor::Center,
            Color::Neutral,
        );
    }
    c.label(place(-1.0, 1.0), "100 %", Anchor::Right, Color::Neutral);
    c.label(
        place(66.0, 0.42),
        "horizontal",
        Anchor::Right,
        Color::Vector,
    );
    c.label(place(86.0, 0.24), "vertical", Anchor::Left, Color::Motion);
    c
}

/// A wave on a grid, driven by an antenna, after some steps. The electric field is
/// perpendicular to the drawing, and `walls` says what a step leaves of the field.
fn driven_wave(
    size: [usize; 2],
    walls: impl Fn(Blade, [usize; 2]) -> f64,
    antenna: impl Fn([usize; 2]) -> f64,
    rate: f64,
    steps: u32,
) -> GridField<f64, 2> {
    let dt = 0.7;
    // The antenna is switched on slowly, during the first half of the time.
    let slowly = f64::from(steps) * dt / 2.0;
    let point = Blade::SCALAR;
    let walls =
        GridField::from_fn(size, [point, Blade::vector(0), Blade::vector(1)], walls);
    let antenna = GridField::from_fn(size, [point], |_, at| antenna(at));
    let mut field = GridField::zero(size);
    for time in (0..steps).map(|k| f64::from(k) * dt) {
        field.leap(1, dt);
        field.leap(0, dt);
        let growth = (PI / 2.0 * (time / slowly).min(1.0)).sin().powi(2);
        let strength = growth * (rate * time).sin();
        field.add_scaled(&antenna, strength * dt);
        field = field.times(&walls);
    }
    field
}

pub fn channel() -> Canvas {
    let mut c = Canvas::new(v(-0.3, -0.5), v(12.6, 4.6), 46.0);
    let size = [340, 16];
    let walls = |blade, [i, j]: [usize; 2]| {
        let depth = (1.0 - i.min(339 - i) as f64 / 90.0).max(0.0);
        if blade == Blade::SCALAR && j == 0 {
            0.0
        } else {
            1.0 - 0.1 * depth * depth
        }
    };
    let across = |j: usize| (PI * j as f64 / 16.0).sin();
    for (row, frequency) in [(0.0, 0.8), (2.3, 1.5)] {
        let rate = frequency * PI / 16.0;
        let antenna = |[i, j]: [usize; 2]| if i == 100 { across(j) } else { 0.0 };
        let field = driven_wave(size, walls, antenna, rate, 3000);
        let largest = (100..240)
            .map(|i| field.at(Blade::SCALAR, [i, 8]).abs())
            .fold(0.0, f64::max);
        let place = |x: Vector2| v((x.x - 100.0) * 0.1, row + x.y * 0.1);
        for level in [0.03, 0.1, 0.3, 0.6, 0.9] {
            for (sign, color) in [(1.0, Color::Vector), (-1.0, Color::Motion)] {
                let pieces = contour(&field, sign * level * largest)
                    .into_iter()
                    .filter(|[a, b]| (100.0..220.0).contains(&a.x) && b.x < 220.0)
                    .map(|piece| piece.map(place));
                c.pieces(pieces, color);
            }
        }
        for y in [0.0, 1.6] {
            c.line(v(0.0, row + y), v(12.0, row + y), Color::Neutral);
        }
    }
    c
}

pub fn slits() -> Canvas {
    let mut c = Canvas::new(v(0.0, 1.2), v(15.0, 13.6), 28.0);
    let (wall, middle) = (50, 120);
    let walls = |blade, [i, j]: [usize; 2]| {
        let to_edge = i.min(189 - i).min(j).min(239 - j) as f64;
        let depth = (1.0 - to_edge / 30.0).max(0.0);
        let open = (106..110).contains(&j) || (130..134).contains(&j);
        if blade == Blade::SCALAR && i == wall && !open {
            0.0
        } else {
            1.0 - 0.2 * depth * depth
        }
    };
    let lamp = |[i, _]: [usize; 2]| if i == 35 { 1.0 } else { 0.0 };
    let field = driven_wave([190, 240], walls, lamp, TAU / 12.0, 480);
    let place = |x: Vector2| v((x.x - 32.0) * 0.12, (x.y - middle as f64) * 0.12 + 8.0);
    for (level, color) in [(0.05, Color::Vector), (-0.05, Color::Motion)] {
        let pieces = contour(&field, level * 3.0)
            .into_iter()
            .filter(|[a, _]| {
                (36.0..155.0).contains(&a.x) && (68.0..172.0).contains(&a.y)
            })
            .map(|piece| piece.map(place));
        c.pieces(pieces, color);
    }
    for (from, to) in [(68.0, 105.5), (109.5, 129.5), (133.5, 172.0)] {
        c.line(place(v(50.0, from)), place(v(50.0, to)), Color::Neutral);
    }
    let center = place(v(50.0, middle as f64));
    for degrees in [14.0_f64, -14.0] {
        let along = v(degrees.to_radians().cos(), degrees.to_radians().sin());
        c.dashed(center + along * 3.0, center + along * 12.6, Color::Bivector);
    }
    c
}
