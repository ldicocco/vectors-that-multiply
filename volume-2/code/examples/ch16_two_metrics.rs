// harness: run
//! Hamilton's equations in two algebras with different metrics, and a test for steps.
//!
//! Run with: `cargo run --example ch16_two_metrics`

use bladeworks::dual::partials;
use bladeworks::mechanics::rk4_step;
use bladeworks::phase::PhaseSpace;
use bladeworks::{Algebra, Dual, LinearMap, Multivector, Real, algebra};

// ANCHOR: algebras
algebra! {
    /// Positions and momenta as perpendicular unit vectors.
    Euclidean: [e1 = 1, e2 = 1, e3 = 1, e4 = 1]
}

algebra! {
    /// Two positive and two negative squares.
    Balanced: [e1 = 1, e2 = 1, e3 = -1, e4 = -1]
}

type Space<A> = PhaseSpace<A, 4>;

fn euclidean() -> Option<Space<Euclidean>> {
    PhaseSpace::new([0, 1, 2, 3].map(Multivector::basis))
}

/// The axes have the square 0, and the product of a position with its momentum is 1.
fn balanced() -> Option<Space<Balanced>> {
    let [e1, e2, e3, e4] = [0, 1, 2, 3].map(Multivector::basis);
    let half = 0.5_f64.sqrt();
    PhaseSpace::new([e1 + e3, e2 + e4, e1 - e3, e2 - e4].map(|axis| axis * half))
}
// ANCHOR_END: algebras

// ANCHOR: energy
/// Two pendulums that are joined by a spring.
fn energy<T: Real>([a, b, p, q]: [T; 4]) -> T {
    let half = T::from(0.5);
    let stretch = a - b;
    half * (p * p + q * q) - a.cos() - b.cos() + half * stretch * stretch
}

/// The slopes of its potential part.
fn slopes<T: Real>([a, b]: [T; 2]) -> [T; 2] {
    [a.sin() + a - b, b.sin() + b - a]
}
// ANCHOR_END: energy

// ANCHOR: follow
/// The coordinates after ten units of time, by Hamilton's equations in this space.
fn follow<A: Algebra>(space: &Space<A>, start: [f64; 4]) -> [f64; 4] {
    let state = (0..10_000).fold(space.state(start), |state, _| {
        rk4_step(state, 0.001, |state| space.flow(energy, state))
    });
    space.coordinates(state)
}
// ANCHOR_END: follow

// ANCHOR: test
/// The change of `J` under the map that a step does to small differences.
fn change_of_planes<A: Algebra>(
    space: &Space<A>,
    step: impl Fn([Dual; 4]) -> [Dual; 4],
    at: [f64; 4],
) -> Multivector<A> {
    // The derivatives of all new coordinates by all old ones.
    let rows: [[f64; 4]; 4] = std::array::from_fn(|i| partials(|x| step(x)[i], at));
    let map = LinearMap::from_fn(|direction| {
        let d = space.coordinates(direction);
        space.state(rows.map(|row| row.iter().zip(d).map(|(r, d)| r * d).sum()))
    });
    map.apply(space.planes()) - space.planes()
}

/// Euler's method.
fn euler<T: Real>([a, b, p, q]: [T; 4], dt: T) -> [T; 4] {
    let [f, g] = slopes([a, b]);
    [a + p * dt, b + q * dt, p - f * dt, q - g * dt]
}

/// A kick followed by a drift.
fn kick_drift<T: Real>([a, b, p, q]: [T; 4], dt: T) -> [T; 4] {
    let [f, g] = slopes([a, b]);
    let (p, q) = (p - f * dt, q - g * dt);
    [a + p * dt, b + q * dt, p, q]
}
// ANCHOR_END: test

fn main() -> Result<(), &'static str> {
    // ANCHOR: report
    let (euclidean, balanced) = (euclidean(), balanced());
    let (one, other) = euclidean.zip(balanced).ok_or("not a basis")?;
    let start = [1.0, 0.0, 0.0, 0.5];
    println!("perpendicular axes: J = {:.2}", one.planes());
    println!("balanced algebra:   J = {:.2}", other.planes());
    let show = |x: [f64; 4]| x.map(|x| format!("{x:8.5}")).join(" ");
    println!("\nafter 10 units of time");
    println!("perpendicular: {}", show(follow(&one, start)));
    println!("balanced:      {}", show(follow(&other, start)));

    println!("\nchange of J in one step of 0.1");
    let dt = Dual::from(0.1);
    let changes = [
        ("Euler", change_of_planes(&one, |x| euler(x, dt), start)),
        (
            "kick, drift",
            change_of_planes(&one, |x| kick_drift(x, dt), start),
        ),
    ];
    for (name, change) in changes {
        // Rounding removes what is only an error in the last digits.
        let change = change.map(|_, x| (x * 1e9).round() / 1e9 + 0.0);
        println!("{name:<12} {change:.4}");
    }
    // ANCHOR_END: report
    Ok(())
}
