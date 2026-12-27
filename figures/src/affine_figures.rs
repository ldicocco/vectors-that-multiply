//! The figures of Volume 1, Part V: points, lines, motions and spheres that need not go
//! through the origin.

use std::f64::consts::{FRAC_PI_2, TAU};

use bladeworks::algebra::{Cga3, Pga2, Pga3};
use bladeworks::plane::Vector2;
use bladeworks::space::Vector3;
use bladeworks::{Multivector, Versor};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, s};

type P2 = Multivector<Pga2>;
type P3 = Multivector<Pga3>;
type C3 = Multivector<Cga3>;

/// Where a point of the projective plane is drawn.
fn flat(point: P2) -> Vector2 {
    point.position().expect("a finite point").into()
}

fn solid(point: P3) -> Vector3 {
    point.position().expect("a finite point").into()
}

pub fn cross_and_join() -> Canvas {
    let mut c = Canvas::new(v(-0.4, -0.5), v(11.4, 3.7), 48.0);
    // Left: two lines cross in a point.
    let ends = [(v(0.0, 0.3), v(4.2, 2.4)), (v(0.4, 2.7), v(3.4, 0.0))];
    let [first, second] = ends.map(|(p, q)| P2::point(p).vee(P2::point(q)));
    for ((from, to), name) in ends.into_iter().zip(["ℓ", "m"]) {
        c.line(from, to, Color::Vector);
        c.label(to + v(0.12, 0.08), name, Anchor::Left, Color::Vector);
    }
    let crossing = flat(first.wedge(second));
    c.dot(crossing, Color::Bivector);
    c.label(
        crossing + v(0.22, 0.55),
        "ℓ ∧ m",
        Anchor::Center,
        Color::Bivector,
    );
    // Right: two points span a line; the distance of a third from it.
    let [p, q, x] = [v(6.2, 0.5), v(9.4, 1.4), v(7.2, 2.7)];
    let line = P2::point(p).vee(P2::point(q));
    let foot = flat(P2::point(x).onto(line).expect("a line"));
    let step = (q - p) * 0.3;
    c.line(p - step * 0.6, p, Color::Faint);
    c.line(q, q + step, Color::Faint);
    c.dashed(x, foot, Color::Neutral);
    c.arrow(p, q, Color::Vector);
    for (at, name, shift) in [
        (p, "P", v(0.0, -0.32)),
        (q, "Q", v(0.0, -0.32)),
        (x, "X", v(0.0, 0.3)),
    ] {
        c.dot(at, Color::Bivector);
        c.label(at + shift, name, Anchor::Center, Color::Bivector);
    }
    c.label(
        p + (q - p) * 0.7 + v(0.1, -0.35),
        "P ∨ Q",
        Anchor::Center,
        Color::Vector,
    );
    c.label(
        foot + (x - foot) * 0.5 + v(0.15, 0.05),
        "distance",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

pub fn center() -> Canvas {
    let mut c = Canvas::new(v(2.5, -0.7), v(5.4, 3.5), 68.0);
    let flag = [v(4.4, 0.0), v(4.4, 1.5), v(5.3, 1.15), v(4.4, 0.8)];
    // First a turn around the foot of the flag, then a shift.
    let turn = Versor::<Pga2>::rotation(flag[0], FRAC_PI_2);
    let shift = Versor::<Pga2>::translation([2.0, 1.4]);
    let motion = shift * turn;
    let moved = |p: Vector2| flat(motion.apply(P2::point(p)));
    let middle = flat(P2::from(motion).grade(2));
    for (points, color) in [(flag, Color::Faint), (flag.map(moved), Color::Vector)] {
        c.area(points[1..].iter().copied(), color);
        c.line(points[0], points[1], color);
    }
    let turned_flag = flag.map(|p| flat(turn.apply(P2::point(p))));
    c.area(turned_flag[1..].iter().copied(), Color::Faint);
    c.line(turned_flag[0], turned_flag[1], Color::Faint);
    c.arrow(turned_flag[0], moved(flag[0]), Color::Neutral);
    for p in [flag[0], flag[1]] {
        let part = |i: i32| {
            let angle = f64::from(i) / 40.0 * FRAC_PI_2;
            let turn = Versor::<Pga2>::rotation(middle, angle);
            flat(turn.apply(P2::point(p)))
        };
        c.curve((0..=40).map(part), Color::Motion);
        c.dashed(middle, p, Color::Faint);
        c.dashed(middle, moved(p), Color::Faint);
    }
    c.dot(middle, Color::Bivector);
    c.label(
        middle + v(-0.1, 0.3),
        "center",
        Anchor::Center,
        Color::Bivector,
    );
    c.label(
        flag[0] + v(0.0, -0.3),
        "before",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(
        moved(flag[0]) + v(0.15, -0.25),
        "after",
        Anchor::Left,
        Color::Vector,
    );
    c
}

pub fn bearings() -> Canvas {
    let mut c = Canvas::new(v(-0.5, -0.5), v(8.6, 4.9), 52.0);
    let mast = v(4.6, 3.1);
    // Three lines of sight that miss the mast, by much more than real ones do.
    let stations = [
        (v(0.2, 0.3), 0.055, "A"),
        (v(6.9, 0.1), 0.06, "B"),
        (v(0.7, 3.9), 0.05, "C"),
    ];
    let sights = stations.map(|(at, error, name)| {
        let direction = mast - at;
        let turned = direction + v(-direction.y, direction.x) * error;
        (at, turned, name)
    });
    let lines = sights.map(|(at, along, _)| P2::point(at).vee(P2::point(at + along)));
    let [a, b, d] = lines;
    let corners = [a.wedge(b), b.wedge(d), d.wedge(a)].map(flat);
    c.area(corners, Color::Bivector);
    for (at, along, name) in sights {
        c.line(at, at + along * 1.24, Color::Vector);
        c.dot(at, Color::Neutral);
        c.label(at + v(-0.05, -0.32), name, Anchor::Center, Color::Neutral);
    }
    for corner in corners {
        c.dot(corner, Color::Bivector);
    }
    c
}

pub fn screw() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -1.7), v(5.4, 5.0), 62.0);
    let camera = Camera::new();
    let axis = P3::point([0.0, 0.0, 0.0]).vee(P3::direction([0.0, 0.0, 1.0]));
    let see = |p: Vector3| camera.see(p);
    let motion = |t: f64| {
        let turn = Versor::<Pga3>::rotation(axis, 1.5 * TAU * t).expect("a line");
        Versor::<Pga3>::translation([0.0, 0.0, 2.3 * t]) * turn
    };
    let place = |t: f64, p: Vector3| see(solid(motion(t).apply(P3::point(p))));
    c.line(
        see(s(0.0, 0.0, -0.9)),
        see(s(0.0, 0.0, 3.0)),
        Color::Bivector,
    );
    let flag = [
        s(0.9, 0.0, 0.0),
        s(1.7, 0.0, 0.0),
        s(1.7, 0.0, 0.55),
        s(0.9, 0.0, 0.55),
    ];
    for corner in [flag[0], flag[1]] {
        let path = (0..=120).map(|i| place(f64::from(i) / 120.0, corner));
        c.curve(path, Color::Motion);
    }
    for i in 0..=6 {
        let t = f64::from(i) / 6.0;
        let color = match i {
            0 | 6 => Color::Vector,
            _ => Color::Faint,
        };
        c.area(flag.map(|p| place(t, p)), color);
    }
    c.arrow(
        see(s(0.0, 0.0, 3.0)),
        see(s(0.0, 0.0, 3.3)),
        Color::Bivector,
    );
    c.label(
        see(s(0.0, 0.0, 3.3)) + v(0.12, 0.0),
        "L",
        Anchor::Left,
        Color::Bivector,
    );
    c
}

pub fn paraboloid() -> Canvas {
    let mut c = Canvas::new(v(-3.0, -1.95), v(6.1, 4.9), 58.0);
    let camera = Camera::new();
    let see = |p: Vector3| camera.see(p);
    let (floor, scale) = (-0.5, 0.42);
    // The point below, and its image on the bowl z = x².
    let below = |x: f64, y: f64| s(x, y, floor);
    let above = |x: f64, y: f64| s(x, y, scale * (x * x + y * y));
    let round = |i: i32| TAU * f64::from(i) / 72.0;

    let sheet = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    c.area(sheet.map(|(x, y)| see(below(x, y))), Color::Faint);
    for height in [0.5, 1.0, 1.5, 2.0] {
        let ring = (0..=72)
            .map(round)
            .map(|a| above(height * a.cos(), height * a.sin()));
        c.curve(ring.map(see), Color::Neutral);
    }
    for i in 0..6 {
        let angle = TAU / 12.0 * f64::from(i);
        let rib = (-20..=20).map(|k| f64::from(k) / 10.0);
        let rib = rib.map(|r| above(r * angle.cos(), r * angle.sin()));
        c.curve(rib.map(see), Color::Faint);
    }
    // A circle on the floor, and the flat curve above it.
    let (center, radius) = (v(0.45, 0.55), 0.85);
    let circle = |i: i32| {
        let a = round(i);
        (center.x + radius * a.cos(), center.y + radius * a.sin())
    };
    let ring = |place: &dyn Fn(f64, f64) -> Vector3| -> Vec<Vector2> {
        (0..=72)
            .map(circle)
            .map(|(x, y)| see(place(x, y)))
            .collect()
    };
    c.area(ring(&above), Color::Bivector);
    c.curve(ring(&below), Color::Motion);
    for i in [0, 18, 36, 54] {
        let (x, y) = circle(i);
        c.dashed(see(below(x, y)), see(above(x, y)), Color::Neutral);
    }
    c
}

pub fn inversion() -> Canvas {
    let mut c = Canvas::new(v(-2.3, -2.2), v(7.4, 4.4), 54.0);
    let radius = 1.5;
    let mirror = Versor::mirror(C3::sphere([0.0; 3], radius)).expect("a sphere");
    let image = |p: Vector2| {
        let image = mirror.apply(C3::point([p.x, p.y, 0.0]));
        let [x, y, _] = image.position().expect("not the center");
        v(x, y)
    };
    let ring = |center: Vector2, radius: f64| {
        (0..=96).map(move |i| {
            let a = TAU * f64::from(i) / 96.0;
            center + v(a.cos(), a.sin()) * radius
        })
    };
    c.curve(ring(v(0.0, 0.0), radius), Color::Neutral);
    // Three walls and the balls they become.
    for x in [1.5, 2.25, 3.4] {
        let middle = radius * radius / (2.0 * x);
        c.line(v(x, -2.0), v(x, 2.0), Color::Vector);
        c.curve(ring(v(middle, 0.0), middle), Color::Motion);
    }
    for y in [0.0, 1.2] {
        let p = v(2.25, y);
        c.dashed(v(0.0, 0.0), p, Color::Faint);
        c.dot(p, Color::Vector);
        c.dot(image(p), Color::Motion);
    }
    c.dot(v(0.0, 0.0), Color::Neutral);
    c.label(
        v(2.25, 1.2) + v(0.12, 0.05),
        "𝐱",
        Anchor::Left,
        Color::Vector,
    );
    c.label(
        image(v(2.25, 1.2)) + v(-0.12, -0.05),
        "𝐱′",
        Anchor::Right,
        Color::Motion,
    );
    c
}
