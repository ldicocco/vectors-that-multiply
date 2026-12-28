//! The figures of Volume 2, Parts II to IV: paths, symmetries, constraints, vibrations
//! and the space of states.

use std::f64::consts::{FRAC_PI_3, PI, TAU};

use bladeworks::mechanics::{Inertia, Motion};
use bladeworks::plane::{Rotor2, Vector2};
use bladeworks::satellite::Satellite;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;
use crate::space_figures::{Camera, circle, s};

/// The path of a ball after more and more rounds of `ch09_find_the_path`.
pub fn paths() -> Canvas {
    const INNER: usize = 19;
    let scale = |(i, height): (usize, f64)| v(i as f64 * 0.3, height * 3.0);
    let mut c = Canvas::new(v(-0.5, -0.6), v(8.6, 4.8), 62.0);
    c.line(v(0.0, 0.0), v(6.0, 0.0), Color::Faint);

    let dt = 1.0 / (INNER + 1) as f64;
    let round = |path: &[f64]| -> Vec<f64> {
        let mut next = path.to_vec();
        for (i, three) in path.windows(3).enumerate() {
            let slope = (2.0 * three[1] - three[0] - three[2]) / dt - 9.81 * dt;
            next[i + 1] -= 0.45 * dt * slope;
        }
        next
    };
    let mut path = vec![0.0; INNER + 2];
    let mut done = 0;
    for rounds in [30, 100, 200, 1_000] {
        path = (done..rounds).fold(path, |path, _| round(&path));
        done = rounds;
        let points: Vec<Vector2> =
            path.iter().copied().enumerate().map(scale).collect();
        let color = if rounds == 1_000 {
            Color::Vector
        } else {
            Color::Neutral
        };
        if let Some(&top) = points.get(INNER / 2 + 1) {
            let text = format!("{rounds} rounds");
            c.label(top + v(0.0, 0.16), &text, Anchor::Center, color);
        }
        c.curve(points.iter().copied(), color);
        for &point in &points {
            c.dot(point, color);
        }
    }
    c.label(v(6.2, 0.0), "time", Anchor::Left, Color::Neutral);
    c
}

/// The plane of an orbit around a flattened planet turns about the vertical.
pub fn node() -> Canvas {
    let mut c = Canvas::new(v(-3.4, -2.5), v(6.8, 5.2), 58.0);
    let camera = Camera::new();
    let equator = circle(Bivector3::E12, s(2.6, 0.0, 0.0), TAU);
    c.curve(equator.map(|x| camera.see(x)), Color::Faint);
    // The outline of a flattened ball, seen from the camera.
    let outline = (0..=72).map(|i| {
        let (sin, cos) = (TAU * f64::from(i) / 72.0).sin_cos();
        v(1.05 * cos, 0.92 * sin)
    });
    c.area(outline, Color::Neutral);
    let tilt = Rotor3::exp(Bivector3::E23 * FRAC_PI_3 * 0.86);
    let colors = [Color::Bivector, Color::Neutral, Color::Faint];
    for (step, color) in colors.into_iter().enumerate().rev() {
        // The plane turns backward: the faint orbit is the first one.
        let turned = Rotor3::exp(Bivector3::E12 * (0.35 * step as f64 + 0.45));
        let place = |x: Vector3| (turned * tilt).rotate(x);
        let orbit: Vec<Vector3> = circle(Bivector3::E12, s(2.4, 0.0, 0.0), TAU)
            .map(place)
            .collect();
        // What lies behind the planet is hidden.
        let visible = |x: &Vector3| {
            let y = camera.see(*x);
            camera.is_in_front(*x) || (y.x / 1.05).powi(2) + (y.y / 0.92).powi(2) > 1.0
        };
        for part in orbit.split(|x| !visible(x)) {
            c.curve(part.iter().map(|&x| camera.see(x)), color);
        }
        c.dot(camera.see(place(s(2.4, 0.0, 0.0))), Color::Motion);
    }
    c.arrow(
        camera.see(s(0.0, 0.0, 1.0)),
        camera.see(s(0.0, 0.0, 2.3)),
        Color::Neutral,
    );
    let above = camera.see(s(0.0, 0.0, 2.3)) + v(0.2, 0.0);
    c.label(above, "𝐞₃", Anchor::Left, Color::Neutral);
    c
}

/// A weight on a rod, let go from the horizontal: weight and force of the rod.
pub fn rod() -> Canvas {
    let mut c = Canvas::new(v(-0.7, -4.8), v(4.8, 5.2), 58.0);
    let length = 3.0;
    let at = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        v(sin, -cos)
    };
    c.curve(
        (0..=30).map(|i| at(3.0 * f64::from(i)) * length),
        Color::Faint,
    );
    for degrees in [90.0_f64, 60.0, 30.0, 0.0] {
        let place = at(degrees) * length;
        c.line(v(0.0, 0.0), place, Color::Neutral);
        let weight = 0.6;
        c.arrow(place, place + v(0.0, -weight), Color::Vector);
        // From the horizontal, the force is three times the part of the weight along
        // it.
        let pull = 3.0 * weight * degrees.to_radians().cos();
        if pull > 0.01 {
            c.arrow(place, place - at(degrees) * pull, Color::Motion);
        }
        c.dot(place, Color::Neutral);
    }
    c.dot(v(0.0, 0.0), Color::Neutral);
    c
}

/// The angles of two coupled pendulums, one above the other.
pub fn beats() -> Canvas {
    let mut c = Canvas::new(v(-1.7, -2.4), v(12.6, 4.9), 40.0);
    let (slow, fast) = (9.81_f64.sqrt(), 11.81_f64.sqrt());
    let swing =
        |time: f64, sign: f64| 0.5 * ((slow * time).cos() + sign * (fast * time).cos());
    for (height, sign, name) in [(1.2, 1.0, "first"), (-1.2, -1.0, "second")] {
        c.line(v(0.0, height), v(10.4, height), Color::Faint);
        c.curve(
            (0..=1_040).map(|i| {
                let time = f64::from(i) / 40.0;
                v(time * 0.4, height + swing(time, sign))
            }),
            Color::Vector,
        );
        c.label(v(-0.2, height), name, Anchor::Right, Color::Neutral);
    }
    c.label(v(10.5, 0.0), "time", Anchor::Right, Color::Neutral);
    c
}

/// The three vibrations of a water molecule, with the shapes of `ch14_molecule`.
pub fn water() -> Canvas {
    let mut c = Canvas::new(v(-1.9, -1.9), v(11.6, 3.1), 50.0);
    let (across, along) = (52.25_f64.to_radians()).sin_cos();
    let rest = [
        v(0.0, 0.0),
        v(-1.3 * across, -1.3 * along),
        v(1.3 * across, -1.3 * along),
    ];
    let modes = [
        ("1580", [v(0.0, 0.13), v(0.89, -1.0), v(-0.89, -1.0)]),
        ("3700", [v(0.0, -0.10), v(1.0, 0.79), v(-1.0, 0.79)]),
        ("3754", [v(-0.13, 0.0), v(1.0, 0.77), v(1.0, -0.77)]),
    ];
    for (column, (name, shape)) in (0_u32..).zip(modes) {
        let shift = v(3.9 * f64::from(column), 0.0);
        let [oxygen, first, second] = rest.map(|x| x + shift);
        c.line(oxygen, first, Color::Neutral);
        c.line(oxygen, second, Color::Neutral);
        for (place, motion) in [oxygen, first, second].into_iter().zip(shape) {
            c.dot(place, Color::Neutral);
            // The oxygen moves so little that its arrow is drawn three times as long.
            let length = if motion.length() < 0.5 { 1.8 } else { 0.6 };
            c.arrow(place, place + motion * length, Color::Motion);
        }
        c.label(shift + v(0.0, 0.75), name, Anchor::Center, Color::Neutral);
    }
    c
}

/// Leapfrog with large steps for a weight on a spring: the states lie on an ellipse,
/// the exact motion on a circle.
pub fn shadow() -> Canvas {
    let mut c = Canvas::new(v(-3.0, -2.6), v(6.0, 5.2), 58.0);
    let (radius, h) = (2.2, 1.1);
    let circle = (0..=96).map(|i| {
        let (sin, cos) = (TAU * f64::from(i) / 96.0).sin_cos();
        v(radius * cos, radius * sin)
    });
    c.curve(circle, Color::Faint);
    // p² + (1 - h²/4) q² is constant.
    let flat = (1.0 - h * h / 4.0_f64).sqrt();
    let ellipse = (0..=96).map(|i| {
        let (sin, cos) = (TAU * f64::from(i) / 96.0).sin_cos();
        v(radius * cos, radius * flat * sin)
    });
    c.curve(ellipse, Color::Bivector);
    let start = Motion {
        position: radius,
        velocity: 0.0,
    };
    let steps = std::iter::successors(Some(start), |state: &Motion<f64>| {
        Some(state.leapfrog(h, |q| -q))
    });
    for state in steps.take(60) {
        c.dot(v(state.position, state.velocity), Color::Vector);
    }
    c.arrow(v(-2.8, 0.0), v(2.8, 0.0), Color::Neutral);
    c.arrow(v(0.0, -2.5), v(0.0, 2.5), Color::Neutral);
    c.label(v(2.8, -0.35), "q", Anchor::Center, Color::Neutral);
    c.label(v(0.25, 2.35), "p", Anchor::Center, Color::Neutral);
    c
}

/// The marks of several stars in the slice `x = 0`, for three energies
/// (`ch19_section`).
pub fn section() -> Canvas {
    let mut c = Canvas::new(v(-1.8, -2.5), v(13.9, 4.8), 50.0);
    let force =
        |Vector2 { x, y }: Vector2| Vector2::new(-x - 2.0 * x * y, y * y - y - x * x);
    let at_slice = |energy: f64, y: f64, speed: f64| {
        let rest = 2.0 * energy - y * y + 2.0 * y * y * y / 3.0 - speed * speed;
        (rest >= 0.0).then(|| Motion {
            position: v(0.0, y),
            velocity: v(rest.sqrt(), speed),
        })
    };
    // The formulas contain no sines, so that the figure is the same on every computer.
    let marks = |start: Motion<Vector2>| {
        let next = |state: &Motion<Vector2>| Some(state.leapfrog(0.05, force));
        let states = std::iter::successors(Some(start), next);
        let pairs = states.clone().zip(states.skip(1));
        pairs.filter_map(|(a, b)| {
            let share = a.position.x / (a.position.x - b.position.x);
            let mark = a + (b + a * -1.0) * share;
            (a.position.x < 0.0 && b.position.x >= 0.0)
                .then(|| v(mark.position.y, mark.velocity.y))
        })
    };
    let colors = [
        Color::Vector,
        Color::Bivector,
        Color::Neutral,
        Color::Motion,
    ];
    for (panel, part) in (0_u32..).zip([12.0, 8.0, 6.1]) {
        let shift = v(4.4 * f64::from(panel), 0.0);
        let scale = 3.0;
        let starts = [
            (-0.25, 0.0),
            (-0.1, 0.0),
            (0.05, 0.0),
            (0.2, 0.0),
            (0.38, 0.0),
            (0.0, 0.18),
            (0.0, -0.18),
            (0.0, 0.3),
        ];
        for (i, (y, speed)) in starts.into_iter().enumerate() {
            let Some(start) = at_slice(1.0 / part, y, speed) else {
                continue;
            };
            let points = marks(start).take(260).map(|m| shift + m * scale);
            c.specks(points, colors[i % colors.len()]);
        }
        let name = format!("energy 1/{part}");
        c.label(shift + v(0.4, -2.25), &name, Anchor::Center, Color::Neutral);
    }
    c
}

/// Paths of balls thrown from one point with the same speed, and surfaces of equal
/// action, which cross them at right angles.
pub fn fronts() -> Canvas {
    let mut c = Canvas::new(v(-4.6, -1.3), v(9.2, 5.0), 56.0);
    // In units with speed 1 and gravity 1/2 at the start: `p · dx = v² dt`.
    let (speed, gravity) = (2.6, 1.0);
    let path = |angle: f64, time: f64| {
        let (sin, cos) = angle.sin_cos();
        v(
            speed * cos * time,
            speed * sin * time - gravity * time * time / 2.0,
        )
    };
    let angles = || (1..24).map(|i| TAU * f64::from(i) / 48.0);
    for angle in angles().step_by(2) {
        let points = (0..=120).map(|i| path(angle, 0.05 * f64::from(i)));
        c.curve(points.take_while(|p| p.y > -1.2), Color::Vector);
    }
    // The action along a path: the integral of v² = v₀² - 2 g y over the time.
    let action = |angle: f64, time: f64| {
        let rise =
            speed * angle.sin() * time * time / 2.0 - gravity * time.powi(3) / 6.0;
        speed * speed * time - 2.0 * gravity * rise
    };
    for level in [1.5, 3.0, 4.5] {
        let front = angles().filter_map(|angle| {
            // The action grows along the path: halve the interval.
            let (mut low, mut high) = (0.0, 4.0);
            for _ in 0..40 {
                let middle = (low + high) / 2.0;
                if action(angle, middle) < level {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            // A path that has touched its neighbors no longer belongs to the front.
            let touches = speed / (gravity * angle.sin());
            (low < touches).then(|| path(angle, low))
        });
        c.curve(front, Color::Motion);
    }
    c.dot(v(0.0, 0.0), Color::Neutral);
    c
}

pub fn satellite() -> Canvas {
    let mut c = Canvas::new(v(-3.3, -3.3), v(14.0, 6.9), 42.0);
    let inertia = Inertia {
        yz: 0.2,
        zx: 1.0,
        xy: 1.1,
    };
    // One orbit in 24 parts, for two rates of pitch at the release.
    for (center, rate, title) in [
        (v(0.0, 0.0), 1.2, "1.2 times the rate of the orbit"),
        (v(7.4, 0.0), 1.7, "1.7 times the rate of the orbit"),
    ] {
        let radius = 2.5;
        let ring = (0..=96).map(|i| {
            center + Rotor2::new(TAU * f64::from(i) / 96.0).rotate(v(radius, 0.0))
        });
        c.curve(ring, Color::Faint);
        let earth = (0..=48).map(|i| {
            center + Rotor2::new(TAU * f64::from(i) / 48.0).rotate(v(0.9, 0.0))
        });
        c.area(earth, Color::Faint);
        let start = Satellite::released(inertia, 1.0, Bivector3::E12 * rate);
        let steps = std::iter::successors(Some(start), |at| Some(at.step(TAU / 960.0)));
        for at in steps.step_by(40).take(24) {
            let axis = at.body.attitude.rotate(Vector3::E1);
            let half = v(axis.x, axis.y) * 0.36;
            let place = center + v(at.time.cos(), at.time.sin()) * radius;
            c.line(place - half, place + half, Color::Vector);
            c.dot(place + half, Color::Vector);
        }
        c.label(center + v(0.0, 3.2), title, Anchor::Center, Color::Neutral);
        c.label(center, "Earth", Anchor::Center, Color::Neutral);
    }
    c
}

pub fn variation() -> Canvas {
    let mut c = Canvas::new(v(-0.7, -0.9), v(12.4, 4.9), 48.0);
    // A ball that is thrown up and is back after one unit of time, with g = 9.81.
    let path = |t: f64| 4.905 * t * (1.0 - t);
    let bump = |t: f64| (PI * t).sin() * 0.35;
    let place = |t: f64, height: f64| v(4.6 * t, 2.2 * height);
    c.line(v(0.0, 0.0), v(5.0, 0.0), Color::Faint);
    c.label(v(5.0, -0.3), "time", Anchor::Center, Color::Neutral);
    for share in [-1.0, -0.5, 0.5, 1.0, 0.0] {
        let color = if share == 0.0 {
            Color::Vector
        } else {
            Color::Neutral
        };
        let times = (0..=60).map(|i| f64::from(i) / 60.0);
        c.curve(times.map(|t| place(t, path(t) + share * bump(t))), color);
    }
    for t in [0.0, 1.0] {
        c.dot(place(t, 0.0), Color::Vector);
    }
    c.label(place(0.5, 1.68), "ε = 1", Anchor::Center, Color::Neutral);
    c.label(place(0.5, 0.72), "ε = −1", Anchor::Center, Color::Neutral);

    // The action of these paths, as a sum over short pieces.
    let action = |share: f64| -> f64 {
        const PIECES: u32 = 200;
        let dt = 1.0 / f64::from(PIECES);
        let height = |i: u32| {
            let t = f64::from(i) * dt;
            path(t) + share * bump(t)
        };
        (0..PIECES)
            .map(|i| {
                let (from, to) = (height(i), height(i + 1));
                let speed = (to - from) / dt;
                (speed * speed / 2.0 - 9.81 * (from + to) / 2.0) * dt
            })
            .sum()
    };
    let origin = v(9.0, 0.6);
    let point =
        |share: f64| origin + v(1.6 * share, 5.0 * (action(share) - action(0.0)));
    c.line(origin - v(2.4, 0.6), origin + v(2.4, -0.6), Color::Faint);
    c.line(origin - v(0.0, 0.6), origin + v(0.0, 3.0), Color::Faint);
    c.curve(
        (-28..=28).map(|i| point(f64::from(i) / 20.0)),
        Color::Bivector,
    );
    c.dashed(origin - v(1.2, 0.0), origin + v(1.2, 0.0), Color::Motion);
    c.dot(origin, Color::Bivector);
    c.label(origin + v(2.4, -0.9), "ε", Anchor::Center, Color::Neutral);
    c.label(
        origin + v(0.0, 3.2),
        "action",
        Anchor::Center,
        Color::Neutral,
    );
    c
}
