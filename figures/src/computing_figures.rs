//! The figures of Volume 4, Part I and the cameras: tables, layouts, signs,
//! projections.

use bladeworks::algebra::{Pga3, blades};
use bladeworks::plane::Vector2;
use bladeworks::table::blade_product;

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;

/// The pairs of blades that a product has to visit, and those that count.
pub fn pairs() -> Canvas {
    let mut c = Canvas::new(v(-1.3, -0.3), v(32.0, 18.4), 17.0);
    // Ordered by grade, so that the grades form blocks.
    let mut order = blades::<Pga3>();
    order.sort_by_key(|blade| blade.grade());
    let cell = |row: usize, column: usize| {
        let (x, y) = (column as f64, 15.0 - row as f64);
        [v(x + 0.06, y + 0.06), v(x + 0.94, y + 0.94)]
    };
    let mut groups = [Vec::new(), Vec::new(), Vec::new()];
    for (row, &a) in order.iter().enumerate() {
        for (column, &b) in order.iter().enumerate() {
            let vanishes = blade_product::<Pga3>(a, b).0 == 0;
            let even = a.grade() % 2 == 0 && b.grade() % 2 == 0;
            let group = match (vanishes, even) {
                (true, _) => 0,
                (false, false) => 1,
                (false, true) => 2,
            };
            groups[group].push(cell(row, column));
        }
    }
    let [zero, other, needed] = groups;
    let notes = [
        (needed, Color::Motion, 0.75, "needed for two motors"),
        (other, Color::Neutral, 0.3, "needed for other elements only"),
        (zero, Color::Faint, 0.35, "always zero"),
    ];
    for (place, (cells, color, opacity, text)) in (0..).zip(notes) {
        let y = 10.0 - 1.7 * f64::from(place);
        let count = cells.len();
        c.cells(cells, color, opacity);
        c.cells([[v(17.0, y - 0.44), v(17.88, y + 0.44)]], color, opacity);
        let text = format!("{text}: {count}");
        c.label(v(18.3, y), &text, Anchor::Left, Color::Neutral);
    }
    let mut start = 0.0;
    for (grade, size) in (0..).zip([1.0, 4.0, 6.0, 4.0, 1.0]) {
        let middle = start + size / 2.0;
        let text = format!("{grade}");
        c.label(v(middle, 16.6), &text, Anchor::Center, Color::Neutral);
        c.label(
            v(-0.6, 16.0 - middle),
            &text,
            Anchor::Center,
            Color::Neutral,
        );
        start += size;
    }
    c.label(v(8.0, 17.6), "grades", Anchor::Center, Color::Neutral);
    c
}

/// Three ways to store points in memory.
pub fn layouts() -> Canvas {
    let mut c = Canvas::new(v(-0.2, -0.3), v(25.6, 7.9), 25.0);
    let colors = [Color::Vector, Color::Bivector, Color::Motion];
    // For each place in memory: which coordinate (0, 1, 2) of which point is there?
    let list: Vec<(usize, usize)> =
        (0..8).flat_map(|p| (0..3).map(move |k| (k, p))).collect();
    let rows: Vec<_> = (0..3).flat_map(|k| (0..8).map(move |p| (k, p))).collect();
    let blocks: Vec<_> = [0, 4]
        .into_iter()
        .flat_map(|first| {
            (0..3).flat_map(move |k| (first..first + 4).map(move |p| (k, p)))
        })
        .collect();
    for (y, text, places) in [
        (5.2, "points one after the other", list),
        (2.6, "three rows", rows),
        (0.0, "blocks, here of four points", blocks),
    ] {
        c.label(v(0.0, y + 1.55), text, Anchor::Left, Color::Neutral);
        for (x, (k, point)) in (0..).map(f64::from).zip(places) {
            let color = colors[k];
            c.cells([[v(x + 0.05, y), v(x + 0.95, y + 0.9)]], color, 0.18);
            let name = ["𝑥", "𝑦", "𝑧"][k];
            let digit = char::from_u32(0x2080 + point as u32).unwrap_or('?');
            let text = format!("{name}{digit}");
            c.label(v(x + 0.5, y + 0.45), &text, Anchor::Center, color);
        }
    }
    c
}

/// Plain floats next to three lines.
pub fn orientation() -> Canvas {
    const CELLS: u32 = 128;
    let mut c = Canvas::new(v(-0.05, -0.05), v(3.5, 1.1), 200.0);
    let step = f64::EPSILON / 2.0;
    let lines = [
        [(0.5, 0.5), (12.0, 12.0), (24.0, 24.0)],
        [(0.5, 0.5), (8.8, 8.8), (12.1, 12.1)],
        [(0.5, 0.5), (17.3, 17.3), (24.1, 24.1)],
    ];
    for (left, [p, q, r]) in [0.0, 1.2, 2.4].into_iter().zip(lines) {
        let [b, d] = [q, r].map(|(x, y)| v(x, y));
        let sign = |i: u32, j: u32| {
            let a = v(p.0 + f64::from(i) * step, p.1 + f64::from(j) * step);
            (b - a).wedge(d - a).xy
        };
        let size = 1.0 / f64::from(CELLS);
        let corner =
            |i: u32, j: u32| v(left + f64::from(i) * size, f64::from(j) * size);
        for (color, positive) in [(Color::Vector, true), (Color::Motion, false)] {
            // Neighbors in a row with the same answer become one rectangle.
            let mut cells: Vec<[Vector2; 2]> = Vec::new();
            for j in 0..CELLS {
                let chosen = |i: u32| {
                    let area = sign(i, j);
                    i < CELLS && if positive { area > 0.0 } else { area < 0.0 }
                };
                let starts = (0..CELLS)
                    .filter(|&i| chosen(i) && !i.checked_sub(1).is_some_and(chosen));
                cells.extend(starts.map(|i| {
                    let end = (i..).find(|&i| !chosen(i)).unwrap_or(CELLS);
                    [corner(i, j), corner(end, j + 1)]
                }));
            }
            c.cells(cells, color, 0.6);
        }
        c.dashed(corner(0, 0), corner(CELLS, CELLS), Color::Neutral);
        let frame = [(0, 0), (CELLS, 0), (CELLS, CELLS), (0, CELLS), (0, 0)];
        c.curve(frame.map(|(i, j)| corner(i, j)), Color::Faint);
    }
    c
}

/// A camera as a point and a plane, and why parallel lines meet in the image.
pub fn pinhole() -> Canvas {
    let mut c = Canvas::new(v(-0.7, -1.75), v(10.4, 3.6), 62.0);
    // Seen from the side: the center, the image plane, a point.
    let center = v(0.0, 0.0);
    let image = 1.5;
    c.line(v(image, -1.35), v(image, 1.35), Color::Neutral);
    c.label(v(image, 1.6), "𝜋", Anchor::Center, Color::Neutral);
    for (point, name, shadow) in [(v(4.0, 1.45), "𝑋", "𝑋′"), (v(3.2, -1.2), "𝑌", "𝑌′")]
    {
        let place = point * (image / point.x);
        c.line(center, point, Color::Motion);
        c.dot(point, Color::Vector);
        c.dot(place, Color::Bivector);
        c.label(point + v(0.15, 0.0), name, Anchor::Left, Color::Vector);
        let above = v(-0.12, 0.2 * place.y.signum());
        c.label(place + above, shadow, Anchor::Right, Color::Bivector);
    }
    c.dot(center, Color::Neutral);
    c.label(v(-0.15, 0.0), "𝐶", Anchor::Right, Color::Neutral);
    // Seen by the camera: the edges of a road, with posts at equal distances.
    let horizon = 0.75;
    let see = |x: f64, z: f64| v(7.3 + 1.6 * x / z, horizon - 1.9 / z);
    let frame = [
        (5.2, -1.35),
        (9.4, -1.35),
        (9.4, 1.35),
        (5.2, 1.35),
        (5.2, -1.35),
    ];
    c.curve(frame.map(|(x, y)| v(x, y)), Color::Faint);
    c.dashed(v(5.2, horizon), v(9.4, horizon), Color::Neutral);
    for x in [-1.0, 1.0] {
        c.line(see(x, 0.95), v(7.3, horizon), Color::Vector);
    }
    for z in 1..=9 {
        let z = f64::from(z);
        c.line(see(-1.0, z), see(1.0, z), Color::Faint);
    }
    c.dot(v(7.3, horizon), Color::Bivector);
    let text = "a point at infinity";
    c.label(
        v(7.3, horizon + 0.27),
        text,
        Anchor::Center,
        Color::Bivector,
    );
    c
}
