//! The figures of Volume 3, Part III: spacetime.
//!
//! In a spacetime diagram the time points up, and one direction of space to the right.

use std::f64::consts::TAU;
use std::iter::successors;

use bladeworks::Versor;
use bladeworks::fields::join;
use bladeworks::plane::Vector2;
use bladeworks::space::{Bivector3, Vector3};
use bladeworks::spacetime::{Spacetime, Traveler, time_and_place};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, circle};

/// The place on the paper of an event with a time and a place.
fn event(time: f64, x: f64) -> Vector2 {
    v(x, time)
}

/// The velocity in spacetime for a rapidity: a unit vector of the diagram.
fn unit(rapidity: f64) -> Vector2 {
    event(rapidity.cosh(), rapidity.sinh())
}

/// The direction of space that is perpendicular to it: the mirror image at a light ray.
fn across(rapidity: f64) -> Vector2 {
    event(rapidity.sinh(), rapidity.cosh())
}

/// Numbers from `low` to `high` at equal distances.
fn range(low: f64, high: f64) -> impl Iterator<Item = f64> + Clone {
    let steps = 60;
    (0..=steps).map(move |i| low + (high - low) * f64::from(i) / f64::from(steps))
}

/// The two rays of light through a point, `length` long on both sides.
fn light(c: &mut Canvas, at: Vector2, length: f64) {
    for ray in [v(1.0, 1.0), v(1.0, -1.0)] {
        c.dashed(at - ray * length, at + ray * length, Color::Neutral);
    }
}

pub fn light_clock() -> Canvas {
    let mut c = Canvas::new(v(-0.75, -0.65), v(5.6, 1.95), 84.0);
    let mirror = |c: &mut Canvas, x: f64, color: Color| {
        for y in [0.0, 1.0] {
            c.line(v(x - 0.28, y), v(x + 0.28, y), color);
        }
    };
    mirror(&mut c, 0.0, Color::Neutral);
    c.arrow(v(-0.05, 0.0), v(-0.05, 1.0), Color::Motion);
    c.arrow(v(0.05, 1.0), v(0.05, 0.0), Color::Motion);
    c.label(v(0.2, 0.5), "τ/2", Anchor::Left, Color::Motion);
    c.label(
        v(0.0, -0.4),
        "carried along",
        Anchor::Center,
        Color::Neutral,
    );

    // At the speed 0.6, light needs 5/4 of the time to reach the other mirror.
    let (start, half) = (2.7, 0.75);
    for (x, color) in [
        (start, Color::Neutral),
        (start + half, Color::Neutral),
        (start + 2.0 * half, Color::Neutral),
    ] {
        mirror(&mut c, x, color);
    }
    let [a, b, d] = [(0.0, 0.0), (1.0, 1.0), (2.0, 0.0)];
    let at = |(k, y): (f64, f64)| v(start + k * half, y);
    c.arrow(at(a), at(b), Color::Motion);
    c.arrow(at(b), at(d), Color::Motion);
    c.dashed(at((1.0, 0.0)), at(b), Color::Neutral);
    c.label(at((0.38, 0.62)), "t/2", Anchor::Right, Color::Motion);
    c.label(at((1.06, 0.4)), "τ/2", Anchor::Left, Color::Neutral);
    c.arrow(at((0.0, -0.14)), at((1.0, -0.14)), Color::Vector);
    c.label(at((0.5, -0.27)), "x/2", Anchor::Center, Color::Vector);
    c.label(
        at((1.55, -0.4)),
        "passing by",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn separations() -> Canvas {
    let mut c = Canvas::new(v(-2.75, -2.3), v(5.5, 4.75), 74.0);
    light(&mut c, v(0.0, 0.0), 2.2);
    let edge = 2.2_f64.acosh();
    for sign in [1.0, -1.0] {
        c.curve(range(-edge, edge).map(|a| unit(a) * sign), Color::Vector);
        c.curve(
            range(-edge, edge).map(|a| across(a) * sign),
            Color::Bivector,
        );
    }
    let origin = v(0.0, 0.0);
    for rapidity in [0.0, 0.75, -1.1] {
        c.arrow(origin, unit(rapidity), Color::Vector);
    }
    for rapidity in [0.0, 0.75, -1.1] {
        c.arrow(origin, across(rapidity), Color::Bivector);
    }
    c.dot(origin, Color::Neutral);
    c.label(
        v(0.0, 1.95),
        "a clock can travel",
        Anchor::Center,
        Color::Vector,
    );
    c.label(
        v(0.0, -1.7),
        "a clock can travel",
        Anchor::Center,
        Color::Vector,
    );
    c.label(v(1.2, 0.16), "nothing can", Anchor::Left, Color::Bivector);
    c.label(v(-1.2, 0.16), "nothing can", Anchor::Right, Color::Bivector);
    c.label(v(2.25, 2.33), "light can", Anchor::Center, Color::Neutral);
    c
}

pub fn twins() -> Canvas {
    let mut c = Canvas::new(v(-1.2, -0.7), v(7.2, 11.4), 34.0);
    let (start, end) = (event(0.0, 0.0), event(10.0, 0.0));
    let turn = event(5.0, 4.0);
    c.dashed(start, start + v(5.4, 5.4), Color::Neutral);
    c.label(v(5.5, 5.6), "light", Anchor::Center, Color::Neutral);
    c.line(start, end, Color::Vector);
    c.line(start, turn, Color::Motion);
    c.line(turn, end, Color::Motion);
    for year in 0..=10 {
        let at = event(f64::from(year), 0.0);
        c.dot(at, Color::Vector);
        c.label(
            at - v(0.3, 0.0),
            &year.to_string(),
            Anchor::Right,
            Color::Vector,
        );
    }
    // The traveler's years: a third of the way each, on both halves.
    for (year, part) in (1..=5).map(|year| (year, f64::from(year) / 3.0)) {
        let at = if part <= 1.0 {
            start + (turn - start) * part
        } else {
            turn + (end - turn) * (part - 1.0)
        };
        c.dot(at, Color::Motion);
        // The labels keep away from the ray of light.
        let (side, anchor) = if part < 1.0 {
            (v(-0.3, 0.0), Anchor::Right)
        } else {
            (v(0.3, 0.0), Anchor::Left)
        };
        c.label(at + side, &year.to_string(), anchor, Color::Motion);
    }
    c.label(end + v(0.3, 0.15), "6", Anchor::Left, Color::Motion);
    c
}

pub fn split() -> Canvas {
    let mut c = Canvas::new(v(-1.1, -0.55), v(6.6, 4.2), 72.0);
    let rapidity = 0.5;
    let (u, e) = (unit(rapidity), across(rapidity));
    let (time, distance) = (2.0, 1.0);
    let x = u * time + e * distance;
    let origin = v(0.0, 0.0);
    c.dashed(origin, v(3.45, 3.45), Color::Neutral);
    c.label(v(3.6, 3.5), "light", Anchor::Left, Color::Neutral);
    // The observer's worldline, and everything that is simultaneous for the observer.
    c.line(u * -0.35, u * 2.75, Color::Vector);
    c.line(e * -0.6, e * 3.2, Color::Bivector);
    c.dashed(u * time - e * 0.4, u * time + e * 1.3, Color::Bivector);
    c.dashed(x, e * distance, Color::Vector);
    c.arrow(origin, u, Color::Vector);
    c.arrow(origin, x, Color::Motion);
    c.dot(u * time, Color::Vector);
    c.label(u + v(-0.15, 0.0), "u", Anchor::Right, Color::Vector);
    c.label(u * time + v(-0.15, 0.12), "t", Anchor::Right, Color::Vector);
    c.label(x + v(0.0, 0.2), "x", Anchor::Center, Color::Motion);
    c.label(
        e * distance + v(0.1, -0.2),
        "simultaneous with the origin",
        Anchor::Left,
        Color::Bivector,
    );
    c.label(
        u * 2.75 + v(0.12, 0.1),
        "the observer",
        Anchor::Left,
        Color::Vector,
    );
    c
}

pub fn classics() -> Canvas {
    let mut c = Canvas::new(v(-0.75, -0.6), v(4.3, 3.1), 120.0);
    let rapidity = 0.6_f64.atanh();
    let (u, e) = (unit(rapidity), across(rapidity));
    let origin = v(0.0, 0.0);
    // The rod: every point between the worldlines of its two ends.
    let back = |time: f64| u * (time / u.y);
    let front = |time: f64| e + u * ((time - e.y) / u.y);
    c.area(
        [back(-0.4), back(2.25), front(2.25), front(-0.4)],
        Color::Neutral,
    );
    // The unit hyperbolas.
    c.curve(range(0.0, 1.45).map(unit), Color::Faint);
    c.curve(range(0.0, 1.45).map(across), Color::Faint);
    c.dashed(origin, v(2.35, 2.35), Color::Neutral);
    // Our axes, and those of the observer who moves.
    c.arrow(origin, v(0.0, 1.0), Color::Vector);
    c.arrow(origin, v(1.0, 0.0), Color::Vector);
    c.line(v(0.0, 1.0), v(0.0, 2.3), Color::Vector);
    c.line(v(1.0, 0.0), v(3.0, 0.0), Color::Vector);
    c.arrow(origin, u, Color::Motion);
    c.arrow(origin, e, Color::Motion);
    // One second of the moving clock, on ours; and the other way round.
    c.dashed(u, v(0.0, u.y), Color::Vector);
    c.dot(v(0.0, u.y), Color::Vector);
    c.label(v(-0.08, u.y), "1.25", Anchor::Right, Color::Vector);
    c.label(v(-0.08, 1.0), "1", Anchor::Right, Color::Vector);
    c.dashed(u, v(0.0, 0.8), Color::Motion);
    c.dot(v(0.0, 0.8), Color::Motion);
    c.label(v(-0.08, 0.8), "0.8", Anchor::Right, Color::Motion);
    c.dot(v(0.8, 0.0), Color::Vector);
    c.label(v(0.78, -0.16), "0.8", Anchor::Center, Color::Vector);
    c.label(v(1.02, -0.16), "1", Anchor::Center, Color::Vector);
    c.label(u + v(0.02, 0.17), "𝑢", Anchor::Center, Color::Motion);
    c.label(e + v(0.12, -0.08), "front end", Anchor::Left, Color::Motion);
    c.label(v(0.13, 0.5), "γ₀", Anchor::Center, Color::Vector);
    c.label(v(0.45, -0.16), "γ₁", Anchor::Center, Color::Vector);
    c.label(v(2.45, 2.35), "light", Anchor::Left, Color::Neutral);
    c
}

pub fn stretch() -> Canvas {
    let mut c = Canvas::new(v(-0.3, -0.2), v(4.6, 2.2), 112.0);
    for (corner, rapidity) in [(v(0.0, 0.0), 0.0), (v(2.2, 0.0), 0.6)] {
        let (time, place) = (unit(rapidity), across(rapidity));
        // Light forward and backward, stretched by e^α and by e^-α.
        let (forward, backward) = (time + place, time - place);
        for part in [0.25, 0.5, 0.75] {
            c.line(
                corner + time * part,
                corner + time * part + place,
                Color::Faint,
            );
            c.line(
                corner + place * part,
                corner + place * part + time,
                Color::Faint,
            );
        }
        c.area(
            [corner, corner + place, corner + forward, corner + time],
            Color::Bivector,
        );
        c.arrow(corner, corner + forward, Color::Motion);
        c.arrow(corner + place, corner + place + backward, Color::Motion);
        c.arrow(corner, corner + time, Color::Vector);
        c.arrow(corner, corner + place, Color::Vector);
    }
    c
}

pub fn sky() -> Canvas {
    let mut c = Canvas::new(v(-1.5, -1.65), v(9.8, 3.1), 62.0);
    for (x, speed) in [(0.0, 0.0_f64), (3.4, 0.5), (6.8, 0.9)] {
        let center = v(x, 0.0);
        let shrink = ((1.0 - speed) / (1.0 + speed)).sqrt();
        let circle = (0..=72).map(|k| f64::from(5 * k).to_radians());
        c.curve(circle.map(|a| center + v(a.cos(), a.sin())), Color::Faint);
        for k in 0..24 {
            let angle = f64::from(15 * k + 7).to_radians();
            let seen = 2.0 * (shrink * (angle / 2.0).tan()).atan();
            let star = v(seen.cos(), seen.sin());
            c.line(center + star * 0.12, center + star, Color::Motion);
            c.dot(center + star, Color::Vector);
        }
        if speed > 0.0 {
            let start = center + v(-0.5, -1.25);
            c.arrow(start, start + v(speed, 0.0), Color::Neutral);
        }
        let text = if speed == 0.0 {
            "at rest".into()
        } else {
            format!("speed {speed}")
        };
        c.label(
            center + v(0.0, -1.48),
            &text,
            Anchor::Center,
            Color::Neutral,
        );
    }
    c
}

pub fn rocket() -> Canvas {
    let mut c = Canvas::new(v(-0.35, -0.45), v(5.1, 3.9), 84.0);
    let origin = v(0.0, 0.0);
    c.dashed(origin, v(3.3, 3.3), Color::Neutral);
    c.label(v(0.2, 0.62), "horizon", Anchor::Center, Color::Neutral);
    // The Earth stays at the distance 1 from the corner of the horizon.
    c.line(v(1.0, -0.2), v(1.0, 3.3), Color::Vector);
    c.label(v(0.95, -0.35), "Earth", Anchor::Center, Color::Vector);
    c.curve(range(0.0, 1.9).map(across), Color::Motion);
    for tick in 0..=6 {
        c.dot(across(f64::from(tick) * 0.3), Color::Motion);
    }
    c.label(
        across(1.8) + v(0.12, 0.0),
        "ship",
        Anchor::Left,
        Color::Motion,
    );
    // A message sent at the time `t` reaches the ship where `x - t` is `1 - t`.
    for sent in [0.55_f64, 0.78] {
        let arrival = across(-(1.0 - sent).ln());
        c.arrow(v(1.0, sent), arrival, Color::Bivector);
    }
    c.arrow(v(1.0, 1.3), v(2.9, 3.2), Color::Bivector);
    c.label(v(0.9, 1.3), "too late", Anchor::Right, Color::Bivector);
    c
}

pub fn decay() -> Canvas {
    let mut c = Canvas::new(v(-0.95, -0.2), v(2.4, 1.8), 190.0);
    // Energies as multiples of the mass of the pion.
    let (pion, muon) = (1.0, 105.658 / 139.570);
    let energy = (1.0 + muon * muon) / 2.0;
    let size = 1.0 - energy;
    let origin = v(0.0, 0.0);
    c.arrow(v(-0.8, 0.0), v(0.85, 0.0), Color::Neutral);
    c.arrow(v(0.0, -0.1), v(0.0, 1.5), Color::Neutral);
    c.label(v(0.9, 0.0), "momentum", Anchor::Left, Color::Neutral);
    c.label(v(0.06, 1.48), "energy", Anchor::Left, Color::Neutral);
    for (mass, x) in [(muon, 0.75), (pion, 0.75)] {
        let end = f64::asinh(x / mass);
        c.curve(range(-end, end).map(|a| unit(a) * mass), Color::Faint);
    }
    for side in [1.0, -1.0] {
        c.dashed(origin, v(0.8 * side, 0.8), Color::Neutral);
    }
    let (whole, part) = (event(pion, 0.0), event(energy, -size));
    c.arrow(origin, whole, Color::Vector);
    c.arrow(origin, part, Color::Motion);
    c.arrow(part, whole, Color::Bivector);
    c.label(
        whole + v(0.05, 0.07),
        "𝑝, the pion",
        Anchor::Left,
        Color::Vector,
    );
    c.label(v(-0.26, 0.16), "𝑝₁, the muon", Anchor::Right, Color::Motion);
    c.label(
        v(-0.14, 0.97),
        "𝑝₂, the neutrino",
        Anchor::Right,
        Color::Bivector,
    );
    c.label(v(0.78, 0.7), "light", Anchor::Left, Color::Neutral);
    c
}

pub fn gyroscope() -> Canvas {
    let mut c = Canvas::new(v(-1.5, -1.55), v(3.8, 2.75), 92.0);
    let at = |angle: f64| v(angle.cos(), angle.sin());
    c.curve(
        (0..=72).map(|k| at(f64::from(5 * k).to_radians())),
        Color::Faint,
    );
    // At the speed 0.6 the axis turns back by 90 degrees in one round.
    for k in 0..=11 {
        let angle = f64::from(30 * k).to_radians();
        c.dot(at(angle), Color::Vector);
        c.arrow(
            at(angle),
            at(angle) + at(-angle / 4.0) * 0.42,
            Color::Motion,
        );
    }
    let start = at(0.0);
    c.dashed(start, start + v(0.0, -0.42), Color::Motion);
    c.label(
        start + v(0.45, 0.13),
        "start",
        Anchor::Center,
        Color::Motion,
    );
    c.label(
        start + v(0.1, -0.35),
        "after one round",
        Anchor::Left,
        Color::Motion,
    );
    c.turn(v(0.0, 0.0), 0.35, 0.3, 5.2, Color::Vector);
    c
}

pub fn pancake() -> Canvas {
    let mut c = Canvas::new(v(-1.75, -1.75), v(7.4, 3.5), 72.0);
    for (x, rapidity) in [(0.0, 0.0_f64), (3.9, 0.9_f64.atanh())] {
        let center = v(x, 0.0);
        for k in 0..16 {
            let angle = (22.5 * f64::from(k) + 11.25).to_radians();
            // For somebody who moves with the charge, the lines are equally spaced. For
            // us, all lengths along the motion are shorter.
            let line = v(angle.cos() / rapidity.cosh(), angle.sin());
            if let Some(direction) = line.normalized() {
                c.arrow(
                    center + direction * 0.12,
                    center + direction * 1.5,
                    Color::Vector,
                );
            }
        }
        c.dot(center, Color::Motion);
    }
    c.arrow(v(3.45, 0.0), v(4.5, 0.0), Color::Motion);
    c
}

pub fn invariants() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -1.35), v(6.2, 2.8), 82.0);
    let origin = v(0.0, 0.0);
    c.arrow(v(0.0, -1.2), v(0.0, 1.25), Color::Neutral);
    c.line(v(-2.4, 0.0), origin, Color::Bivector);
    c.arrow(origin, v(2.4, 0.0), Color::Vector);
    c.dot(origin, Color::Motion);
    c.label(v(2.5, 0.0), "𝐄² − 𝐁²", Anchor::Left, Color::Neutral);
    c.label(v(0.1, 1.2), "𝐄 · 𝐁", Anchor::Left, Color::Neutral);
    c.label(
        v(1.3, -0.2),
        "electric for somebody",
        Anchor::Center,
        Color::Vector,
    );
    c.label(
        v(-1.3, -0.2),
        "magnetic for somebody",
        Anchor::Center,
        Color::Bivector,
    );
    c.label(v(0.1, 0.18), "light", Anchor::Left, Color::Motion);
    for x in [-1.35, 1.35] {
        c.label(
            v(x, 0.75),
            "both, for everybody",
            Anchor::Center,
            Color::Neutral,
        );
        c.label(
            v(x, -0.85),
            "both, for everybody",
            Anchor::Center,
            Color::Neutral,
        );
    }
    c
}

pub fn drift() -> Canvas {
    let mut c = Canvas::new(v(-0.6, -1.55), v(8.8, 2.55), 62.0);
    // An electric field upward, and a magnetic field toward the viewer.
    let field = join(Vector3::E2 * 0.1, Vector3::E3);
    // One unit of the picture is a tenth of the unit of length.
    for (speed, height, color) in [
        (0.0, 0.0, Color::Vector),
        (0.1, -0.4, Color::Motion),
        (0.16, -0.8, Color::Bivector),
    ] {
        let start = Traveler {
            place: Spacetime::zero(),
            frame: Versor::boost(Vector3::E1 * f64::atanh(speed)),
        };
        let path =
            successors(Some(start), |ion| Some(ion.step(0.05, |_| field.into())));
        let path = path.map(|ion| time_and_place(ion.place).1);
        let points = path.map(|x| v(x.x * 4.0, x.y * 4.0 + height));
        c.curve(points.take_while(|p| p.x < 7.4).step_by(3), color);
        c.dot(v(0.0, height), color);
        let label = format!("{speed}");
        c.label(v(7.5, height), &label, Anchor::Left, color);
    }
    c.arrow(v(-0.35, 0.1), v(-0.35, 0.8), Color::Neutral);
    c.label(v(-0.23, 0.72), "𝐄", Anchor::Left, Color::Neutral);
    c
}

pub fn belt() -> Canvas {
    let mut c = Canvas::new(v(-3.6, -1.95), v(7.2, 4.0), 74.0);
    let camera = Camera::new();
    let earth = 6.371e6 / 299_792_458.0;
    let field = |place: Vector3| {
        let strength = 3.12e-5 * 9.579e7 * earth;
        let r = place.length();
        let south = -Vector3::E3 * strength;
        let field = (place * (3.0 * place.dot(south) / (r * r)) - south) / r.powi(3);
        join(Vector3::default(), field)
    };
    // The Earth.
    let globe = (0..=72).map(|k| f64::from(5 * k).to_radians());
    c.area(globe.map(|a| v(a.cos(), a.sin())), Color::Vector);
    let equator = circle(Bivector3::E12, Vector3::E1, TAU);
    c.pieces(
        equator
            .collect::<Vec<_>>()
            .windows(2)
            .filter(|ends| camera.is_in_front(ends[0]))
            .map(|ends| [camera.see(ends[0]), camera.see(ends[1])]),
        Color::Neutral,
    );
    // Lines of the magnetic field: `r = 2.8 cos² λ`.
    for longitude in [0.0_f64, 60.0, 120.0, 180.0, 240.0, 300.0] {
        let (sin, cos) = longitude.to_radians().sin_cos();
        let line = range(-0.925, 0.925).map(|latitude| {
            let outward = Vector3::E1 * cos + Vector3::E2 * sin;
            let up = Vector3::E3 * latitude.sin();
            (outward * latitude.cos() + up) * (2.8 * latitude.cos().powi(2))
        });
        c.curve(line.map(|x| camera.see(x)), Color::Faint);
    }
    // A proton with 40 MeV.
    let gamma: f64 = 1.0 + 40.0 / 938.272;
    let direction = (Vector3::E2 + Vector3::E3) / 2.0_f64.sqrt();
    let start = Traveler {
        place: Spacetime::zero() + Spacetime::basis(1) * 2.75,
        frame: Versor::boost(direction * gamma.acosh()),
    };
    let rate = |x: Spacetime| Spacetime::from(field(time_and_place(x).1));
    let path = successors(Some(start), |proton| Some(proton.step(0.08, rate)));
    let path = path.map(|proton| time_and_place(proton.place).1);
    c.curve(
        path.take(2600).step_by(2).map(|x| camera.see(x)),
        Color::Motion,
    );
    c
}

pub fn trap() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -1.85), v(10.6, 3.7), 62.0);
    // Left: a cut through the electrodes, which are surfaces of equal potential.
    let shape = |s: f64, size: f64| (size * s.cosh(), size * s.sinh());
    for sign in [1.0, -1.0] {
        let cap = range(-1.25, 1.25).map(|s| {
            let (long, short) = shape(s, 0.85);
            v(short * 2.0_f64.sqrt(), sign * long)
        });
        c.curve(cap, Color::Motion);
        let ring = range(-0.95, 0.95).map(|s| {
            let (long, short) = shape(s, 0.85);
            v(sign * long * 2.0_f64.sqrt(), short)
        });
        c.curve(ring, Color::Bivector);
    }
    for x in [-0.55, 0.0, 0.55] {
        c.arrow(v(x, -0.5), v(x, 0.5), Color::Vector);
    }
    c.label(v(0.72, 0.42), "𝐁", Anchor::Left, Color::Vector);
    c.label(v(0.0, 1.15), "+", Anchor::Center, Color::Motion);
    c.label(v(0.0, -1.15), "+", Anchor::Center, Color::Motion);
    c.label(v(1.55, 0.0), "−", Anchor::Center, Color::Bivector);
    c.label(v(-1.55, 0.0), "−", Anchor::Center, Color::Bivector);
    // Right: the way of the charge, seen along the axis and from the side.
    let place = |t: f64| {
        let (fast, slow) = (TAU * 18.0 * t, TAU * t);
        let across = v(fast.cos(), -fast.sin()) * 0.22 + v(slow.cos(), -slow.sin());
        (across, (TAU * 5.0 * t).sin())
    };
    let times = || (0..=1800).map(|i| f64::from(i) / 1800.0);
    let front = v(4.0, 0.0);
    c.curve(times().map(|t| front + place(t).0), Color::Vector);
    c.dot(front, Color::Neutral);
    let side = v(6.75, 0.0);
    let from_the_side = times().map(|t| {
        let (across, along) = place(t);
        side + v(across.x * 0.85, along)
    });
    c.curve(from_the_side, Color::Vector);
    for (at, text) in [(front, "along the axis"), (side, "from the side")] {
        c.label(at - v(0.0, 1.6), text, Anchor::Center, Color::Neutral);
    }
    c
}

pub fn beat() -> Canvas {
    let mut c = Canvas::new(v(-1.45, -1.55), v(10.4, 2.95), 64.0);
    // One circle at the beginning, one after a hundred turns, and one after 200.
    for (x, turns) in [(0.0, 0.0), (3.75, 100.0), (7.5, 200.0)] {
        let center = v(x, 0.0);
        let ring = range(0.0, TAU).map(|a| center + v(a.cos(), a.sin()) * 0.8);
        c.curve(ring, Color::Faint);
        let ahead = TAU * turns * 0.001_159_65;
        for k in 0..5 {
            let angle = TAU * f64::from(k) / 5.0 + 0.3;
            let at = center + v(angle.cos(), angle.sin()) * 0.8;
            // Clockwise around the circle, and the spin a bit more.
            let direction = angle - TAU / 4.0;
            let arrow = |a: f64| v(a.cos(), a.sin()) * 0.55;
            c.arrow(at, at + arrow(direction), Color::Vector);
            c.arrow(at, at + arrow(direction - ahead), Color::Motion);
        }
        let text = format!("turn {turns}");
        c.label(center - v(0.0, 1.42), &text, Anchor::Center, Color::Neutral);
    }
    c
}
