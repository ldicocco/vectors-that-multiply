//! The figures of Volume 2.

use std::f64::consts::{PI, TAU};

use bladeworks::mechanics::{Inertia, RigidBody, leapfrog_step};
use bladeworks::plane::Vector2;
use bladeworks::space::{Bivector3, Rotor3};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;

fn leapfrog(state: Vector2, dt: f64) -> Vector2 {
    leapfrog_step(state, dt, |p| p, |q| -q.sin())
}

/// One step of an integrator for the pendulum.
type Step = fn(Vector2, f64) -> Vector2;

fn euler(state: Vector2, dt: f64) -> Vector2 {
    state + v(state.y, -state.x.sin()) * dt
}

fn axes(c: &mut Canvas, half_width: f64, half_height: f64) {
    c.arrow(v(-half_width, 0.0), v(half_width, 0.0), Color::Faint);
    c.arrow(v(0.0, -half_height), v(0.0, half_height), Color::Faint);
    c.label(v(half_width, -0.3), "q", Anchor::Center, Color::Neutral);
    c.label(
        v(0.15, half_height - 0.05),
        "p",
        Anchor::Left,
        Color::Neutral,
    );
}

pub fn phase_portrait() -> Canvas {
    let mut c = Canvas::new(v(-4.9, -3.0), v(9.8, 6.0), 48.0);
    axes(&mut c, 4.7, 2.8);
    let run = |start: Vector2, steps: usize| {
        std::iter::successors(Some(start), |&state| Some(leapfrog(state, 0.02)))
            .take(steps)
            .take_while(|state| state.x.abs() <= 4.3)
            .step_by(4)
    };
    // Swinging: closed curves. The periods are those of the example `ch15_pendulum`.
    for (release, period) in [(0.6, 6.43), (1.3, 7.05), (2.1, 8.62), (2.8, 12.42)] {
        let steps = (period / 0.02) as usize + 4;
        c.curve(run(v(release, 0.0), steps), Color::Vector);
    }
    // Turning over: open curves, in both directions.
    for speed in [2.2, 2.6] {
        let kinetic = |q: f64| (speed * speed - 2.0 * (1.0 - q.cos())).sqrt();
        for sign in [1.0, -1.0] {
            let start = v(-4.3 * sign, sign * kinetic(4.3));
            c.curve(run(start, 2000), Color::Motion);
        }
    }
    // The separatrix, p = ±2 cos(q/2).
    for sign in [1.0, -1.0] {
        let points = (-43..=43).map(|i| f64::from(i) / 10.0);
        c.curve(
            points.map(|q| v(q, sign * 2.0 * (q / 2.0).cos().abs())),
            Color::Neutral,
        );
    }
    // The flow I ∇H at a few states.
    for state in [v(0.0, 1.27), v(1.3, 0.0), v(-1.3, 0.0), v(0.0, -1.27)] {
        c.arrow(
            state,
            state + v(state.y, -state.x.sin()) * 0.55,
            Color::Bivector,
        );
    }
    c.dot(v(0.0, 0.0), Color::Neutral);
    c.dot(v(PI, 0.0), Color::Neutral);
    c.dot(v(-PI, 0.0), Color::Neutral);
    c
}

pub fn phase_areas() -> Canvas {
    let mut c = Canvas::new(v(-2.4, -2.2), v(9.8, 4.4), 48.0);
    let patch = (0..240)
        .map(|i| TAU * f64::from(i) / 240.0)
        .map(|angle| v(1.0 + 0.4 * angle.cos(), 0.4 * angle.sin()));

    let steppers: [(f64, &str, Step); 2] =
        [(0.0, "leapfrog", leapfrog), (4.9, "Euler", euler)];
    for (shift, title, step) in steppers {
        let s = v(shift, 0.0);
        c.arrow(s + v(-2.1, 0.0), s + v(2.2, 0.0), Color::Faint);
        c.arrow(s + v(0.0, -1.8), s + v(0.0, 1.9), Color::Faint);
        c.label(s + v(-1.9, 1.75), title, Anchor::Left, Color::Neutral);
        let mut outline: Vec<Vector2> = patch.clone().collect();
        for _ in 0..4 {
            c.area(outline.iter().map(|&state| s + state), Color::Bivector);
            for state in &mut outline {
                *state = (0..5).fold(*state, |state, _| step(state, 0.3));
            }
        }
    }
    c
}

pub fn tennis_racket() -> Canvas {
    let mut c = Canvas::new(v(-1.0, -1.6), v(12.4, 3.3), 44.0);
    let inertia = Inertia {
        yz: 1.0,
        zx: 2.0,
        xy: 3.0,
    };
    let start = RigidBody {
        inertia,
        attitude: Rotor3::IDENTITY,
        momentum: inertia.momentum(Bivector3::new(0.001, 1.0, 0.0)),
    };
    let rates: Vec<(f64, Bivector3)> =
        std::iter::successors(Some(start), |body| Some(body.free_step(0.02)))
            .take(3001)
            .enumerate()
            .step_by(8)
            .map(|(i, body)| (i as f64 * 0.02 / 6.0, body.rate()))
            .collect();
    c.arrow(v(0.0, 0.0), v(10.5, 0.0), Color::Faint);
    c.arrow(v(0.0, -1.4), v(0.0, 1.5), Color::Faint);
    c.label(v(10.6, 0.0), "time", Anchor::Left, Color::Neutral);
    type Part = fn(&Bivector3) -> f64;
    let parts: [(Part, Color, &str, f64); 3] = [
        (|rate| rate.zx, Color::Motion, "Ω₃₁ (middle)", 1.2),
        (|rate| rate.yz, Color::Vector, "Ω₂₃", 0.75),
        (|rate| rate.xy, Color::Bivector, "Ω₁₂", -0.62),
    ];
    for (part, color, _, _) in parts {
        c.curve(rates.iter().map(|(t, rate)| v(*t, part(rate))), color);
    }
    c.label(
        v(0.9, parts[0].3),
        parts[0].2,
        Anchor::Center,
        Color::Motion,
    );
    c.label(v(2.75, 0.85), parts[1].2, Anchor::Left, Color::Vector);
    c.label(v(1.9, -0.5), parts[2].2, Anchor::Right, Color::Bivector);
    c
}
