//! The figures of Volume 1, Part VI: derivatives, curves, fields and the satellite.

use std::f64::consts::TAU;

use bladeworks::algebra::G2;
use bladeworks::calculus::Moment;
use bladeworks::orbit::Orbit;
use bladeworks::plane::Vector2;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use bladeworks::{Blade, Dual, Multivector};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, circle};

pub fn differences() -> Canvas {
    let mut c = Canvas::new(v(-2.0, -1.0), v(12.6, 6.1), 42.0);
    // Only additions, multiplications and divisions, so that the rounding errors are the
    // same on every machine.
    let f = |x: f64| 1.0 / (1.0 + x * x);
    let exact = -0.16;
    // One unit to the right is a step ten times smaller; one unit up is an error 1000
    // times larger, from 10⁻¹⁵ at the bottom.
    let place = |step: usize, error: f64| {
        let digits = -error.abs().max(1e-15).log10();
        v(0.8 * step as f64, (15.0 - digits) / 3.0)
    };
    c.arrow(v(0.0, 0.0), v(0.0, 4.9), Color::Faint);
    c.arrow(v(0.0, 0.0), v(9.6, 0.0), Color::Faint);
    for (y, name) in [(1.0, "10⁻¹²"), (2.0, "10⁻⁹"), (3.0, "10⁻⁶"), (4.0, "10⁻³")]
    {
        c.line(v(-0.08, y), v(9.3, y), Color::Faint);
        c.label(v(-0.2, y), name, Anchor::Right, Color::Neutral);
    }
    for (x, name) in [(2, "10⁻²"), (5, "10⁻⁵"), (8, "10⁻⁸"), (11, "10⁻¹¹")]
    {
        c.label(
            v(0.8 * f64::from(x), -0.35),
            name,
            Anchor::Center,
            Color::Neutral,
        );
    }
    c.label(v(9.7, -0.0), "step", Anchor::Left, Color::Neutral);
    c.label(v(0.0, 4.9), "error", Anchor::Right, Color::Neutral);
    let steps = || {
        std::iter::successors(Some(0.1), |h| Some(h * 0.1))
            .take(11)
            .zip(1..)
    };
    let one_sided = steps().map(|(h, i)| place(i, (f(2.0 + h) - f(2.0)) / h - exact));
    let two_sided =
        steps().map(|(h, i)| place(i, (f(2.0 + h) - f(2.0 - h)) / (2.0 * h) - exact));
    c.curve(one_sided, Color::Vector);
    c.curve(two_sided, Color::Motion);
    c.line(v(0.0, 0.0), v(9.3, 0.0), Color::Bivector);
    c.label(v(2.7, 3.9), "one-sided", Anchor::Left, Color::Vector);
    c.label(v(1.0, 1.35), "two-sided", Anchor::Left, Color::Motion);
    c.label(
        v(4.5, 0.28),
        "dual numbers",
        Anchor::Center,
        Color::Bivector,
    );
    c
}

pub fn track() -> Canvas {
    let mut c = Canvas::new(v(-2.8, -2.7), v(10.2, 5.3), 50.0);
    // Exaggerated: the radius is 4 and the gentle beginning is 3 long.
    let (radius, length) = (4.0, 3.0);
    type Number = Dual<Dual>;
    let zero = Number::from(0.0);
    let bend = |x: f64| {
        let curve =
            |x: Number| [x, x * x * x / Number::from(6.0 * radius * length), zero];
        Moment::of(curve, x)
            .curvature()
            .map_or(0.0, Bivector3::area)
    };
    // Walk along the tracks: the curvature turns the direction.
    let walk = |bend: &dyn Fn(f64) -> f64| -> Vec<Vector2> {
        let step = 0.02;
        let mut at = v(0.0, 0.0);
        let mut angle: f64 = 0.0;
        (0..230)
            .map(|i| {
                let before = at;
                angle += step * bend(step * f64::from(i));
                at += v(angle.cos(), angle.sin()) * step;
                before
            })
            .collect()
    };
    let abrupt = walk(&|_| 1.0 / radius);
    let gentle = walk(&|s| {
        if s < length {
            bend(s).min(1.0 / radius)
        } else {
            1.0 / radius
        }
    });
    c.line(v(-2.5, 0.0), v(0.0, 0.0), Color::Neutral);
    c.curve(abrupt, Color::Motion);
    c.curve(gentle, Color::Vector);
    c.dot(v(0.0, 0.0), Color::Neutral);
    // The curvature along the way, below.
    let base = -2.3;
    c.arrow(v(-2.5, base), v(5.2, base), Color::Faint);
    c.label(v(5.3, base), "distance", Anchor::Left, Color::Neutral);
    let top = base + 1.1;
    c.curve(
        [v(-2.5, base), v(0.0, base), v(0.0, top), v(4.7, top)],
        Color::Motion,
    );
    c.curve([v(0.0, base), v(length, top), v(4.7, top)], Color::Vector);
    c.label(
        v(-0.12, base + 0.6),
        "curvature",
        Anchor::Right,
        Color::Neutral,
    );
    c.label(v(2.2, 1.35), "abrupt", Anchor::Right, Color::Motion);
    c.label(v(3.75, 0.3), "gentle", Anchor::Left, Color::Vector);
    c
}

pub fn fields() -> Canvas {
    let mut c = Canvas::new(v(-2.0, -2.4), v(13.6, 4.5), 46.0);
    type M = Multivector<G2>;
    /// A name, the flow at a point, and how fast a small wheel turns.
    type Field<'a> = (&'a str, &'a dyn Fn(M) -> M, f64);
    let [e1, e2] = [0, 1].map(M::basis);
    let plane = e1 * e2;
    let flat = |x: M| {
        let [x, y] = [0, 1].map(|i| x[Blade::vector(i)]);
        v(x, y)
    };
    let fields: [Field; 3] = [
        ("disk", &|x| x * plane * 0.35, 1.0),
        ("whirlpool", &|x| x * plane * (0.42 / x.norm_squared()), 0.0),
        (
            "river",
            &|x| e1 * (0.35 * (x[Blade::vector(1)] + 1.8)),
            -0.5,
        ),
    ];
    for (i, (name, field, spin)) in (0..).zip(fields) {
        let shift = v(4.7 * f64::from(i), 0.0);
        for (x, y) in (-2..=2).flat_map(|x| (-2..=2).map(move |y| (x, y))) {
            let at = (e1 * f64::from(x) + e2 * f64::from(y)) * 0.75;
            let flow = field(at + e1 * 1e-9);
            if (x, y) != (0, 0) && flow.norm_squared() > 1e-6 {
                let (from, to) = (flat(at - flow * 0.5), flat(at + flow * 0.5));
                c.arrow(shift + from, shift + to, Color::Vector);
            }
        }
        // A small floating wheel, before and after a while.
        let hub = shift + v(0.0, -0.0);
        let wheel = if spin == 0.0 {
            shift + v(1.12, 0.38)
        } else {
            hub
        };
        for angle in [0.0, 0.25, 0.5, 0.75].map(|part| part * TAU) {
            let spoke = v(angle.cos(), angle.sin()) * 0.26;
            c.line(wheel, wheel + spoke, Color::Motion);
        }
        if spin != 0.0 {
            let (from, to) = if spin > 0.0 { (0.3, 2.6) } else { (2.6, 1.0) };
            c.turn(wheel, 0.38, from, to, Color::Bivector);
        }
        c.label(shift + v(0.0, -2.15), name, Anchor::Center, Color::Neutral);
    }
    c
}

/// A circular orbit tilted like that of Chapter 23, in units of the Earth's radius. It
/// crosses the equator northward at `east` degrees.
fn orbit_at(height: f64, east: f64) -> Orbit {
    let tilt = Rotor3::exp(Bivector3::E23 * 51.6_f64.to_radians());
    let turn = Rotor3::exp(Bivector3::E12 * east.to_radians());
    Orbit::new(turn * tilt, 1.0 + height, 0.0, 1.0).expect("a circle")
}

pub fn orbit() -> Canvas {
    let mut c = Canvas::new(v(-2.1, -1.7), v(4.3, 3.8), 80.0);
    let camera = Camera::new();
    let see = |p: Vector3| camera.see(p);
    let orbit = orbit_at(0.55, 75.0);
    let state = |part: f64| orbit.at(part * orbit.period()).expect("a circle");
    let path: Vec<Vector3> = (0..=192)
        .map(|i| state(f64::from(i) / 192.0).position)
        .collect();
    c.area(path.iter().map(|&p| see(p)), Color::Bivector);
    // The ball of the Earth, with some circles of latitude, seen from the front.
    let rim = (0..=96).map(|i| {
        let a = TAU * f64::from(i) / 96.0;
        v(a.cos(), a.sin())
    });
    c.area(rim, Color::Neutral);
    for north in [-0.8, -0.4, 0.0, 0.4, 0.8_f64] {
        let start = Vector3::new(north.cos(), 0.0, 0.0);
        let shift = Vector3::E3 * north.sin();
        let ring = circle(Bivector3::E12, start, TAU).map(|p| p + shift);
        let front: Vec<_> = ring.filter(|&p| camera.is_in_front(p)).collect();
        // The ring starts somewhere in the front: join its two ends there.
        let gap = front
            .windows(2)
            .position(|pair| (pair[1] - pair[0]).length() > 0.3)
            .map_or(0, |i| i + 1);
        let (end, begin) = front.split_at(gap);
        c.curve(begin.iter().chain(end).map(|&p| see(p)), Color::Faint);
    }
    // The part of the orbit in front of the Earth.
    for piece in path.split(|&p| !camera.is_in_front(p)) {
        c.curve(piece.iter().map(|&p| see(p)), Color::Bivector);
    }
    let now = state(0.2);
    let ahead = now.position + now.velocity.normalized().expect("it moves") * 0.7;
    c.dashed(see(now.position), see(now.position / 1.55), Color::Motion);
    c.arrow(see(now.position), see(ahead), Color::Vector);
    c.dot(see(now.position), Color::Motion);
    c.arrow(see(Vector3::E3), see(Vector3::E3 * 1.6), Color::Neutral);
    c.label(see(ahead) + v(0.1, 0.05), "𝐯", Anchor::Left, Color::Vector);
    c.label(v(-0.35, -1.22), "𝐱 ∧ 𝐯", Anchor::Center, Color::Bivector);
    c
}

pub fn ground_track() -> Canvas {
    let mut c = Canvas::new(v(-6.6, -3.5), v(13.2, 6.9), 44.0);
    // One unit is 30 degrees.
    for i in -6..=6 {
        let x = f64::from(i);
        c.line(v(x, -3.0), v(x, 3.0), Color::Faint);
    }
    for i in -3..=3 {
        let y = f64::from(i);
        c.line(v(-6.0, y), v(6.0, y), Color::Faint);
    }
    c.line(v(-6.0, 0.0), v(6.0, 0.0), Color::Neutral);
    for (x, name) in [
        (-6.0, "180° W"),
        (-3.0, "90° W"),
        (0.0, "0°"),
        (3.0, "90° E"),
    ] {
        c.label(v(x, -3.25), name, Anchor::Center, Color::Neutral);
    }
    let orbit = orbit_at(400.0 / 6371.0, 7.0);
    // How far the Earth turns during one revolution of the satellite.
    let drift = 92.4 / 1436.07 * 12.0;
    let rounds = [(0, Color::Motion), (1, Color::Vector), (2, Color::Bivector)];
    for (round, color) in rounds {
        let mut piece: Vec<Vector2> = Vec::new();
        for i in 0..=240 {
            let part = f64::from(round) + f64::from(i) / 240.0;
            let p = orbit.at(part * orbit.period()).expect("a circle").position;
            let turned = p.y.atan2(p.x) / TAU * 12.0 - drift * part;
            let east = (turned + 6.0).rem_euclid(12.0) - 6.0;
            let north = (p.z / p.length()).asin() / TAU * 12.0;
            // At the edge of the map, begin a new curve on the other side.
            if piece.last().is_some_and(|last| (last.x - east).abs() > 6.0) {
                c.curve(piece.drain(..), color);
            }
            piece.push(v(east, north));
        }
        c.curve(piece, color);
    }
    let delta = v(31.0 / 30.0, 31.0 / 30.0);
    c.dot(delta, Color::Neutral);
    c.label(delta + v(0.15, -0.2), "delta", Anchor::Left, Color::Neutral);
    c
}
