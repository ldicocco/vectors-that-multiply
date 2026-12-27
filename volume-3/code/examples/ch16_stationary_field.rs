// harness: run
//! The action of the electromagnetic field, near a solution and near something else.
//!
//! Run with: `cargo run --example ch16_stationary_field`

use bladeworks::Real;
use bladeworks::algebra::Sta;
use bladeworks::blade::Blade;
use bladeworks::calculus::{constant, value_at, vector_derivative};
use bladeworks::dual::Dual;
use bladeworks::multivector::Multivector;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, event};
use std::f64::consts::{PI, TAU};

/// An element with coefficients that know their derivatives.
type Moving = Multivector<Sta, Dual>;

// ANCHOR: density
/// The density `½⟨F²⟩ - A·J` at an event.
fn density(
    potential: impl Fn(Moving) -> Moving,
    current: Spacetime,
    at: Spacetime,
) -> f64 {
    let field = vector_derivative(&potential, at).grade(2);
    let a = value_at(&potential, at);
    (field * field).scalar() / 2.0 - (a * current).scalar()
}
// ANCHOR_END: density

// ANCHOR: action
/// The number of points in each of the four directions.
const POINTS: u32 = 8;

/// The integral of a density over a box: one second, and a cube of the same size.
fn integral(density: impl Fn(Spacetime) -> f64) -> f64 {
    let points = (0..POINTS.pow(4)).map(|n| {
        let part = |k| f64::from(n / POINTS.pow(k) % POINTS) + 0.5;
        let [t, x, y, z] = [0, 1, 2, 3].map(|k| part(k) / f64::from(POINTS));
        event(t, Vector3::new(x, y, z))
    });
    points.map(density).sum::<f64>() / f64::from(POINTS.pow(4))
}
// ANCHOR_END: action

/// A coordinate of an event.
fn coordinate(x: Moving, k: u32) -> Dual {
    x[Blade::vector(k)]
}

// ANCHOR: potentials
/// Light that moves along `e3` and swings along `e1`.
fn light(x: Moving) -> Moving {
    let phase = (coordinate(x, 0) - coordinate(x, 3)) * TAU.into();
    constant(Spacetime::basis(1)) * phase.cos()
}

/// The field of sheets of current that flow up and down along `e2`.
fn sheets(x: Moving) -> Moving {
    constant(Spacetime::basis(2)) * (coordinate(x, 1) * TAU.into()).cos()
}
// ANCHOR_END: potentials

// ANCHOR: disturbances
/// A bump that is zero on the whole surface of the box.
fn bump(x: Moving) -> Dual {
    let factors = (0..4).map(|k| (coordinate(x, k) * PI.into()).sin());
    factors.fold(Dual::from(1.0), |product, s| product * s * s)
}

/// A disturbance in a fixed direction.
fn push(x: Moving) -> Moving {
    let direction = event(0.3, Vector3::new(0.5, 1.0, -0.4));
    constant(direction) * bump(x)
}
// ANCHOR_END: disturbances

/// The gradient of the bump: a change of the potential that changes no field.
fn gauge(x: Moving) -> Moving {
    let slope = |k: u32| {
        let sin = |j: u32| (coordinate(x, j) * PI.into()).sin();
        let own = (coordinate(x, k) * TAU.into()).sin() * PI.into();
        let others = (0..4).filter(|&j| j != k);
        others.fold(own, |product, j| product * sin(j) * sin(j))
    };
    let up = |k: u32| Spacetime::basis(k) * if k == 0 { 1.0 } else { -1.0 };
    (0..4).map(|k| constant(up(k)) * slope(k)).sum()
}

fn main() {
    // ANCHOR: test
    // The current that belongs to the sheets is `∇²A`.
    let source = |x: Spacetime| {
        let wave = (TAU * x[Blade::vector(1)]).cos();
        Spacetime::basis(2) * (TAU * TAU * wave)
    };
    type Potential = fn(Moving) -> Moving;
    let action = |potential: Potential, share: f64, h: Potential, size: f64| {
        let disturbed = |x| potential(x) + h(x) * Dual::from(size);
        integral(|x| density(disturbed, source(x) * share, x))
    };
    println!("change of the action, divided by the square of the disturbance");
    println!("size      light     sheets   current 10% off    gauge");
    for size in [0.1, 0.01, 0.001] {
        let change = |a: Potential, share: f64, h: Potential| {
            (action(a, share, h, size) - action(a, share, h, 0.0)) / (size * size)
        };
        let a = change(light, 0.0, push);
        let b = change(sheets, 1.0, push);
        let c = change(sheets, 0.9, push);
        let d = change(sheets, 1.0, gauge).abs();
        println!("{size:5}   {a:8.3}   {b:8.3}   {c:15.3}   {d:6.3}");
    }
    // ANCHOR_END: test
}
