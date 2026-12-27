//! The figures of Volume 3, Part IV: spins and waves of electrons.

use std::f64::consts::{PI, TAU};

use bladeworks::plane::Vector2;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, circle};

/// Numbers from `low` to `high` at equal distances.
fn range(low: f64, high: f64) -> impl Iterator<Item = f64> + Clone {
    let steps = 120;
    (0..=steps).map(move |i| low + (high - low) * f64::from(i) / f64::from(steps))
}

pub fn magnets() -> Canvas {
    let mut c = Canvas::new(v(-0.75, -0.8), v(9.4, 1.65), 64.0);
    let block = |c: &mut Canvas, x: f64, axis: &str| {
        let corners = [(x, -0.45), (x + 1.0, -0.45), (x + 1.0, 0.45), (x, 0.45)];
        c.area(corners.map(|(x, y)| v(x, y)), Color::Neutral);
        c.label(v(x + 0.5, 0.0), axis, Anchor::Center, Color::Neutral);
    };
    c.arrow(v(-0.6, 0.0), v(0.35, 0.0), Color::Vector);
    for (x, axis, share) in [
        (0.4, "along 𝐞₃", "50 %"),
        (3.1, "along 𝐞₁", "25 %"),
        (5.8, "along 𝐞₃", "12.5 %"),
    ] {
        block(&mut c, x, axis);
        // The upper beam goes on, the lower one is stopped.
        c.line(v(x + 1.05, 0.12), v(x + 1.5, 0.32), Color::Vector);
        c.arrow(v(x + 1.5, 0.32), v(x + 2.6, 0.05), Color::Vector);
        c.arrow(v(x + 1.05, -0.12), v(x + 1.6, -0.45), Color::Motion);
        c.line(v(x + 1.62, -0.62), v(x + 1.62, -0.28), Color::Neutral);
        c.label(v(x + 1.6, 0.62), share, Anchor::Center, Color::Vector);
    }
    c
}

pub fn arrow() -> Canvas {
    let mut c = Canvas::new(v(-1.3, -1.1), v(2.6, 2.35), 110.0);
    let camera = Camera::new();
    let origin = v(0.0, 0.0);
    let globe = (0..=72).map(|k| f64::from(5 * k).to_radians());
    c.curve(globe.map(|a| v(a.cos(), a.sin())), Color::Faint);
    let ring = circle(Bivector3::E12, Vector3::E1, TAU);
    c.curve(ring.map(|x| camera.see(x)), Color::Faint);
    // The state turns `e3` by 70 degrees, first toward `e1`, and then around `e3`.
    let tilt = 70.0_f64.to_radians();
    let Some(way) = Rotor3::new(Bivector3::E12, 1.25) else {
        return c;
    };
    let along =
        |angle: f64| way.rotate(Vector3::E3 * angle.cos() + Vector3::E1 * angle.sin());
    let path = range(0.0, tilt).map(|angle| camera.see(along(angle)));
    c.curve(path, Color::Motion);
    for (axis, name) in [(Vector3::E1, "𝐞₁"), (Vector3::E2, "𝐞₂")] {
        c.arrow(origin, camera.see(axis), Color::Neutral);
        c.label(
            camera.see(axis * 1.17),
            name,
            Anchor::Center,
            Color::Neutral,
        );
    }
    c.arrow(origin, camera.see(Vector3::E3), Color::Vector);
    c.label(
        camera.see(Vector3::E3 * 1.13),
        "𝐞₃",
        Anchor::Center,
        Color::Vector,
    );
    let spin = along(tilt);
    c.arrow(origin, camera.see(spin), Color::Vector);
    c.label(
        camera.see(spin * 1.1) + v(0.0, 0.03),
        "𝐬",
        Anchor::Left,
        Color::Vector,
    );
    c.label(
        camera.see(along(tilt / 2.0) * 1.12),
        "𝜃",
        Anchor::Center,
        Color::Motion,
    );
    c
}

pub fn neutrons() -> Canvas {
    let mut c = Canvas::new(v(-0.75, -0.55), v(9.0, 2.3), 62.0);
    // One unit of the picture is a quarter turn.
    let place = |angle: f64, height: f64| v(angle / PI * 2.0, height * 1.35);
    c.arrow(place(0.0, 0.0), place(4.1 * PI, 0.0), Color::Neutral);
    c.arrow(place(0.0, 0.0), place(0.0, 1.22), Color::Neutral);
    let curve = range(0.0, 4.0 * PI).map(|a| place(a, (a / 4.0).cos().powi(2)));
    c.curve(curve, Color::Motion);
    let spin = range(0.0, 4.0 * PI).map(|a| place(a, 0.5 + 0.5 * a.cos()));
    c.curve(spin.step_by(1), Color::Faint);
    for turns in 0..=4 {
        let angle = PI * f64::from(turns);
        let at: Vector2 = place(angle, 0.0);
        c.line(at, at + v(0.0, 0.08), Color::Neutral);
        let text = format!("{}°", 180 * turns);
        c.label(at - v(0.0, 0.25), &text, Anchor::Center, Color::Neutral);
    }
    c.label(
        place(0.35 * PI, 1.12),
        "brightness",
        Anchor::Left,
        Color::Motion,
    );
    c.label(
        place(2.0 * PI, 1.12),
        "direction of the spin",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn flip() -> Canvas {
    let mut c = Canvas::new(v(-1.3, -1.35), v(6.95, 2.6), 100.0);
    let camera = Camera::new();
    // Left: the path of a spin that is turned over by a weak field in step with it.
    let globe = (0..=72).map(|k| f64::from(5 * k).to_radians());
    c.curve(globe.map(|a| v(a.cos(), a.sin())), Color::Faint);
    let (turns, weak) = (11.0, 1.0 / 22.0);
    let point = |angle: f64| {
        let tilt = angle * weak;
        let ring = Vector3::E1 * angle.cos() - Vector3::E2 * angle.sin();
        Vector3::E3 * tilt.cos() + ring * tilt.sin()
    };
    let path = (0..=1100).map(|i| point(TAU * turns * f64::from(i) / 1100.0));
    let path: Vec<_> = path.collect();
    for ends in path.windows(2) {
        let front = camera.is_in_front(ends[0]);
        let color = if front { Color::Motion } else { Color::Faint };
        c.line(camera.see(ends[0]), camera.see(ends[1]), color);
    }
    // Right: the share of the spins that are turned over, against the frequency.
    let place = |x: f64, y: f64| v(3.7 + x * 0.25, -0.95 + y * 1.8);
    c.arrow(place(-7.0, 0.0), place(7.2, 0.0), Color::Neutral);
    c.arrow(place(0.0, 0.0), place(0.0, 1.17), Color::Neutral);
    // Frequencies in units of the weak field.
    let share = |x: f64, time: f64| {
        let rate = x.hypot(1.0);
        ((rate * time / 2.0).sin() / rate).powi(2)
    };
    c.curve(
        range(-6.6, 6.6).map(|x| place(x, share(x, PI))),
        Color::Vector,
    );
    c.label(place(-7.0, -0.13), "too slow", Anchor::Left, Color::Neutral);
    c.label(place(7.0, -0.13), "too fast", Anchor::Right, Color::Neutral);
    c.label(place(0.0, -0.13), "in step", Anchor::Center, Color::Neutral);
    c
}

pub fn echo() -> Canvas {
    let mut c = Canvas::new(v(-1.25, -1.5), v(11.6, 2.75), 60.0);
    // Seven spins with different rates; what they show at four times is their rate
    // times this factor.
    let rates = [-3.0_f64, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0].map(|rate| rate * 0.3);
    let views = [
        ("after the first pulse", 0.0),
        ("later", 1.0),
        ("after the half turn", -1.0),
        ("later again", 0.0),
    ];
    for (x, (text, factor)) in [0.0, 2.95, 5.9, 8.85].into_iter().zip(views) {
        let center = v(x, 0.0);
        let ring = (0..=72).map(|k| f64::from(5 * k).to_radians());
        c.curve(ring.map(|a| center + v(a.cos(), a.sin())), Color::Faint);
        for rate in rates {
            let color = if rate > 0.0 {
                Color::Motion
            } else {
                Color::Vector
            };
            let (sin, cos) = (rate * factor).sin_cos();
            c.arrow(center, center + v(cos, sin), color);
        }
        c.label(center - v(0.0, 1.25), text, Anchor::Center, Color::Neutral);
    }
    c
}

pub fn phases() -> Canvas {
    let mut c = Canvas::new(v(-0.5, -0.95), v(9.3, 4.1), 66.0);
    // One spacetime diagram for an electron at rest, and one for a moving electron.
    let left = |x: f64, t: f64| v(1.6 + x, t);
    let right = |x: f64, t: f64| v(6.0 + x, t);
    for t in [0.0, 0.5, 1.0, 1.5, 2.0, 2.5] {
        c.line(left(-1.4, t), left(1.4, t), Color::Faint);
    }
    c.arrow(left(0.0, -0.4), left(0.0, 2.9), Color::Vector);
    for t in [0.0, 0.5, 1.0, 1.5, 2.0, 2.5] {
        c.dot(left(0.0, t), Color::Motion);
    }
    c.label(left(0.0, -0.7), "at rest", Anchor::Center, Color::Neutral);
    // Equal phases of a moving electron: `t cosh α - x sinh α` is a multiple of ½.
    let speed = 0.6_f64;
    let (time, space) = (1.25, 1.25 * speed);
    for n in -2..=6 {
        let own = f64::from(n) * 0.5;
        let front = |x: f64| (own + space * x) / time;
        // Only the part inside of the picture.
        let inside = range(-1.7, 2.6).filter(|&x| (-0.35..=2.85).contains(&front(x)));
        let line: Vec<_> = inside.map(|x| right(x, front(x))).collect();
        c.curve(line, Color::Faint);
        if (0..=4).contains(&n) {
            c.dot(right(own * space, own * time), Color::Motion);
        }
    }
    let end = 2.35;
    c.arrow(
        right(-0.3 * space, -0.3 * time),
        right(end * space, end * time),
        Color::Vector,
    );
    // The wavelength is the distance between two lines at the same time.
    let wave = 0.5 / space;
    let y = 0.0;
    c.arrow(right(-wave / 2.0, y), right(-wave, y), Color::Bivector);
    c.arrow(right(-wave / 2.0, y), right(0.0, y), Color::Bivector);
    c.label(right(-wave - 0.1, y), "λ", Anchor::Right, Color::Bivector);
    c.label(right(0.3, -0.7), "moving", Anchor::Center, Color::Neutral);
    c
}

pub fn packet() -> Canvas {
    let mut c = Canvas::new(v(-0.5, -0.75), v(9.4, 4.1), 66.0);
    // Left: a way of small steps, each at the speed of light.
    let steps = [
        1.0, 1.0, -1.0, 1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0,
    ];
    let size = 0.22;
    let mut at = v(1.0, 0.0);
    c.dot(at, Color::Motion);
    for step in steps {
        let next = at + v(step * size, size);
        let color = if step > 0.0 {
            Color::Motion
        } else {
            Color::Vector
        };
        c.line(at, next, color);
        at = next;
    }
    c.dot(at, Color::Motion);
    c.dashed(v(1.0, 0.0), v(3.86, 2.86), Color::Neutral);
    c.dashed(v(1.0, 0.0), v(-0.4, 1.4), Color::Neutral);
    c.label(v(1.7, -0.45), "one way", Anchor::Center, Color::Neutral);
    // Right: the density of a packet with the mean momentum 0.75, at six times.
    let place = |x: f64, t: f64| v(5.6 + x * 0.115, t * 0.115);
    let density = |x: f64, time: f64| {
        let mut parts = [[0.0; 2]; 2];
        for k in range(-0.25, 1.75) {
            let weight = (-9.0 * (k - 0.75).powi(2)).exp();
            let (half, energy) = (k.asinh() / 2.0, k.hypot(1.0));
            let (sin, cos) = (k * x - energy * time).sin_cos();
            for (part, size) in parts.iter_mut().zip([half.cosh(), half.sinh()]) {
                part[0] += weight * size * cos;
                part[1] += weight * size * sin;
            }
        }
        parts.as_flattened().iter().map(|x| x * x).sum::<f64>()
    };
    let highest = density(0.0, 0.0);
    for time in [25.0, 20.0, 15.0, 10.0, 5.0, 0.0] {
        let height = |x: f64| 4.6 * density(x, time) / highest;
        let line = range(-8.0, 26.0).map(|x| place(x, time + height(x)));
        c.curve(line, Color::Vector);
        c.dot(place(0.596 * time, time), Color::Motion);
    }
    c.dashed(place(0.0, 0.0), place(26.0, 26.0), Color::Neutral);
    c.label(v(6.6, -0.45), "the density", Anchor::Center, Color::Neutral);
    c
}

pub fn energies() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -2.35), v(5.6, 4.75), 58.0);
    c.arrow(v(-2.4, 0.0), v(2.5, 0.0), Color::Neutral);
    c.arrow(v(0.0, -2.2), v(0.0, 2.25), Color::Neutral);
    for sign in [1.0, -1.0] {
        let color = if sign > 0.0 {
            Color::Vector
        } else {
            Color::Bivector
        };
        let branch = range(-2.0, 2.0).map(|p| v(p, sign * 0.7 * (p / 0.7).hypot(1.0)));
        c.curve(branch, color);
        c.dashed(v(-2.1, -2.1 * sign), v(2.1, 2.1 * sign), Color::Neutral);
    }
    c.label(v(2.62, 0.0), "𝐩", Anchor::Left, Color::Neutral);
    c.label(v(0.15, 2.2), "E", Anchor::Left, Color::Neutral);
    c.label(v(-0.12, 0.45), "m", Anchor::Right, Color::Vector);
    c.label(v(-0.12, -0.42), "−m", Anchor::Right, Color::Bivector);
    c
}
