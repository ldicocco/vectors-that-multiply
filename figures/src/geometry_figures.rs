//! The figures of Volume 1, Part IV: subspaces, linear maps and versors.

use std::f64::consts::TAU;

use bladeworks::algebra::{G2, G3};
use bladeworks::plane::Vector2;
use bladeworks::space::Vector3;
use bladeworks::subspace::reciprocal_frame;
use bladeworks::{Blade, LinearMap, Multivector, Versor};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::Camera;

const ORIGIN: Vector2 = v(0.0, 0.0);

/// The engine's vector as one that can be drawn.
fn flat(vector: Multivector<G2>) -> Vector2 {
    let [x, y] = [0, 1].map(|i| vector[Blade::vector(i)]);
    v(x, y)
}

fn solid(vector: Multivector<G3>) -> Vector3 {
    let [x, y, z] = [0, 1, 2].map(|i| vector[Blade::vector(i)]);
    Vector3::new(x, y, z)
}

fn along(from: Vector2, to: Vector2, t: f64) -> Vector2 {
    from + (to - from) * t
}

pub fn meet() -> Canvas {
    let mut c = Canvas::new(v(-3.1, -1.9), v(6.4, 4.2), 60.0);
    let camera = Camera::new();
    let [e1, e2, e3] = [0, 1, 2].map(Multivector::<G3>::basis);
    let floor = e1.wedge(e2);
    let wall = (e2 * 0.9 + e1 * 0.35).wedge(e3 + e1 * 0.45);
    let line = floor.vee(wall).normalized().expect("they cross");

    let see = |m: Multivector<G3>| camera.see(solid(m));
    let sheet = |c: &mut Canvas, across: Multivector<G3>, color| {
        let corners = [(-1.9, -1.0), (1.9, -1.0), (1.9, 1.0), (-1.9, 1.0)];
        c.area(corners.map(|(s, t)| see(line * s + across * t)), color);
    };
    // In each plane, the direction perpendicular to the common line.
    sheet(&mut c, line.contract(floor) * 1.7, Color::Bivector);
    let up = line.contract(wall).normalized().expect("not zero");
    sheet(&mut c, up * 1.7, Color::Neutral);
    c.arrow(see(line * -1.9), see(line * 2.5), Color::Vector);
    c.label(
        see(line * 2.5) + v(0.12, 0.0),
        "A ∨ B",
        Anchor::Left,
        Color::Vector,
    );
    let title = |c: &mut Canvas, across, name, color| {
        c.label(see(line * -1.5 + across), name, Anchor::Center, color);
    };
    title(&mut c, line.contract(floor) * -1.4, "A", Color::Bivector);
    title(&mut c, up * 1.4, "B", Color::Neutral);
    c
}

pub fn reciprocal() -> Canvas {
    let mut c = Canvas::new(v(-0.7, -1.15), v(7.0, 4.3), 58.0);
    let [e1, e2] = [0, 1].map(Multivector::<G2>::basis);
    let frame = [e1 * 1.5 + e2 * 0.2, e1 * 0.55 + e2 * 1.1];
    let reciprocal = reciprocal_frame(frame).expect("independent");
    let [a1, a2] = frame.map(flat);
    let [r1, _] = reciprocal.map(flat);

    // Rows of the lattice along the second edge.
    for i in 0..=3 {
        let foot = a1 * f64::from(i);
        c.line(foot - a2 * 0.8, foot + a2 * 2.25, Color::Faint);
        for j in 0..=2 {
            c.dot(foot + a2 * f64::from(j), Color::Neutral);
        }
    }
    // The distance between two rows is 1/|r1|, along r1.
    let step = r1 / r1.length_squared();
    let foot = a1 * 2.0 - a2 * 0.62;
    c.arrow(foot, foot + step, Color::Motion);
    c.label(
        foot + step * 0.5 + v(-0.12, -0.18),
        "distance",
        Anchor::Right,
        Color::Motion,
    );
    c.arrow(ORIGIN, a1, Color::Vector);
    c.arrow(ORIGIN, a2, Color::Vector);
    c.arrow(ORIGIN, r1, Color::Motion);
    c.label(a1 + v(-0.1, -0.25), "𝐚₁", Anchor::Center, Color::Vector);
    c.label(a2 + v(-0.15, 0.15), "𝐚₂", Anchor::Right, Color::Vector);
    c.label(r1 + v(0.1, -0.15), "𝐛₁", Anchor::Center, Color::Motion);
    c
}

/// A closed curve around the origin.
fn ring(radius: f64) -> impl Iterator<Item = Multivector<G2>> {
    let [e1, e2] = [0, 1].map(Multivector::<G2>::basis);
    (0..=72).map(move |i| {
        let angle = TAU * f64::from(i) / 72.0;
        (e1 * angle.cos() + e2 * angle.sin()) * radius
    })
}

pub fn square_and_circle() -> Canvas {
    let mut c = Canvas::new(v(-1.2, -1.2), v(10.4, 2.65), 50.0);
    let [e1, e2] = [0, 1].map(Multivector::<G2>::basis);
    let map = LinearMap::from_fn(|x: Multivector<G2>| {
        x + e1 * (0.5 * x.scalar_product(e1) + 0.8 * x.scalar_product(e2))
    });
    let identity = LinearMap::from_fn(|x: Multivector<G2>| x);
    for (shift, map, names) in [
        (ORIGIN, &identity, ["𝐚", "𝐛", "𝐚 ∧ 𝐛"]),
        (v(5.6, 0.0), &map, ["F(𝐚)", "F(𝐛)", "F(𝐚) ∧ F(𝐛)"]),
    ] {
        let at = |x: Multivector<G2>| shift + flat(map.apply(x));
        c.curve(ring(1.0).map(at), Color::Faint);
        c.area([e1 * 0.0, e1, e1 + e2, e2].map(at), Color::Bivector);
        c.arrow(shift, at(e1), Color::Vector);
        c.arrow(shift, at(e2), Color::Vector);
        c.label(
            at(e1) + v(0.05, -0.25),
            names[0],
            Anchor::Center,
            Color::Vector,
        );
        c.label(
            at(e2) + v(0.0, 0.25),
            names[1],
            Anchor::Center,
            Color::Vector,
        );
        c.label(
            at(e1 + e2 * 0.5) + v(0.12, 0.0),
            names[2],
            Anchor::Left,
            Color::Bivector,
        );
    }
    c.arrow(v(2.35, 0.0), v(3.35, 0.0), Color::Neutral);
    c.label(v(2.85, 0.25), "F", Anchor::Center, Color::Neutral);
    c
}

pub fn normals() -> Canvas {
    let mut c = Canvas::new(v(-1.6, -0.2), v(10.9, 2.0), 50.0);
    let [e1, e2] = [0, 1].map(Multivector::<G2>::basis);
    let stretch =
        LinearMap::from_fn(|x: Multivector<G2>| x + e1 * x.scalar_product(e1));
    let rim = |angle: f64| e1 * angle.cos() + e2 * angle.sin();
    let half =
        |c: &mut Canvas, shift: Vector2, map: &dyn Fn(Multivector<G2>) -> Vector2| {
            let points = (0..=48).map(|i| rim(f64::from(i) / 48.0 * TAU / 2.0));
            c.curve(points.map(|x| shift + map(x)), Color::Bivector);
        };
    let stretched = |x| flat(stretch.apply(x));
    half(&mut c, ORIGIN, &flat);
    half(&mut c, v(3.9, 0.0), &stretched);
    for i in 1..=5 {
        let x = rim(TAU / 2.0 * f64::from(i) / 6.0);
        let tangent = x * (e1 * e2);
        // On the circle, the normal is the position itself.
        c.arrow(flat(x), flat(x * 1.55), Color::Vector);
        let foot = v(3.9, 0.0) + stretched(x);
        let as_arrow = stretched(x).normalized().unwrap_or(ORIGIN) * 0.55;
        c.arrow(foot, foot + as_arrow, Color::Motion);
        // The normal of the tangent line's image.
        let line = stretch.apply(tangent);
        let normal = flat(line * (e2 * e1)).normalized().unwrap_or(ORIGIN) * 0.55;
        c.arrow(foot, foot + normal, Color::Vector);
    }
    let legend = [
        ("normal of the image", Color::Vector),
        ("image of the normal", Color::Motion),
    ];
    for (y, (text, color)) in [1.35, 1.0].into_iter().zip(legend) {
        c.label(v(6.6, y), text, Anchor::Left, color);
    }
    c
}

pub fn parallel_mirrors() -> Canvas {
    let mut c = Canvas::new(v(-1.9, -1.45), v(6.6, 3.1), 58.0);
    // Reflections in the lines x = 0 and x = 2.4.
    let [m, n] = [0.0, 2.4].map(|at| move |p: Vector2| v(2.0 * at - p.x, p.y));
    let flag = [v(-1.5, -0.7), v(-1.5, 0.8), v(-0.6, 0.45), v(-1.5, 0.1)];
    let images = [flag, flag.map(&m), flag.map(|p| n(m(p)))];
    for (x, name) in [(0.0, "first mirror"), (2.4, "second mirror")] {
        c.line(v(x, -0.95), v(x, 1.2), Color::Neutral);
        c.label(v(x, 1.45), name, Anchor::Center, Color::Neutral);
    }
    let colors = [Color::Vector, Color::Faint, Color::Vector];
    for (points, color) in images.into_iter().zip(colors) {
        c.area(points[1..].iter().copied(), color);
        c.line(points[0], points[1], color);
    }
    c.arrow(v(0.0, -0.85), v(2.4, -0.85), Color::Neutral);
    c.label(v(1.2, -0.65), "d", Anchor::Center, Color::Neutral);
    let (from, to) = (v(-1.5, -1.25), v(3.3, -1.25));
    c.arrow(from, to, Color::Motion);
    c.label(
        along(from, to, 0.16) + v(0.0, 0.2),
        "2d",
        Anchor::Center,
        Color::Motion,
    );
    c
}

pub fn corner() -> Canvas {
    let mut c = Canvas::new(v(-0.3, -0.25), v(10.2, 2.95), 50.0);
    let [e1, e2] = [0, 1].map(Multivector::<G2>::basis);
    for (shift, tilt) in [(v(0.0, 0.0), 0.0), (v(5.6, 0.0), 0.3)] {
        // The corner turns, the ray does not.
        let turn = Versor::exp(e1 * e2 * tilt);
        let [floor, wall] = [e1, e2].map(|e| flat(turn.apply(e)));
        let [across_floor, across_wall] =
            [e2, e1].map(|n| Versor::mirror(turn.apply(n)).expect("not zero"));
        c.line(shift, shift + floor * 3.0, Color::Neutral);
        c.line(shift, shift + wall * 2.6, Color::Neutral);
        let ray = (e1 * -0.75 + e2 * -0.66).normalized().expect("not zero");
        let hit = flat(turn.apply(e1)) * 1.5;
        let bounced = across_floor.apply(ray);
        // Where the bounced ray crosses the wall: no part along the floor is left.
        let speed = -flat(bounced).dot(floor);
        let second = hit + flat(bounced) * (1.5 / speed);
        let back = flat(across_wall.apply(bounced));
        c.arrow(shift + hit - flat(ray) * 2.4, shift + hit, Color::Vector);
        c.arrow(shift + hit, shift + second, Color::Faint);
        c.arrow(shift + second, shift + second + back * 2.0, Color::Motion);
    }
    c
}
