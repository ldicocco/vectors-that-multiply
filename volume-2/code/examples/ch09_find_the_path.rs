// harness: run
//! Finding a motion by improving a path, without an equation of motion.
//!
//! Run with: `cargo run --example ch09_find_the_path`

use bladeworks::Real;
use bladeworks::dual::{partials, second_partials};
use bladeworks::lagrange::{Lagrangian, solve};

// ANCHOR: action
/// Points between the two ends of a path.
const INNER: usize = 19;

/// A trip with fixed ends, for a system with one coordinate.
struct Trip<S> {
    system: S,
    ends: [f64; 2],
    duration: f64,
}

impl<S: Lagrangian<1>> Trip<S> {
    /// The time between two points of a path.
    fn dt(&self) -> f64 {
        self.duration / (INNER + 1) as f64
    }

    /// The score of a path: `L`, added up over the time.
    fn action<T: Real>(&self, inner: [T; INNER]) -> T {
        let [first, last] = self.ends.map(T::from);
        let dt = T::from(self.dt());
        let points = std::iter::once(first).chain(inner);
        let next = inner.into_iter().chain([last]);
        points.zip(next).fold(T::ZERO, |sum, (q, next)| {
            sum + self.system.value([q], [(next - q) / dt]) * dt
        })
    }
}
// ANCHOR_END: action

// ANCHOR: search
impl<S: Lagrangian<1>> Trip<S> {
    /// The straight line from one end to the other.
    fn straight(&self) -> [f64; INNER] {
        let [first, last] = self.ends;
        let share = |i| (i + 1) as f64 / (INNER + 1) as f64;
        std::array::from_fn(|i| first + (last - first) * share(i))
    }

    /// One round: every point moves a little toward a smaller sum.
    fn downhill(&self, path: [f64; INNER]) -> [f64; INNER] {
        let slopes = partials(|path| self.action(path), path);
        // Steps of this size do not overshoot.
        let size = 0.45 * self.dt();
        std::array::from_fn(|i| path[i] - size * slopes[i])
    }
}
// ANCHOR_END: search

// ANCHOR: systems
/// A ball of 1 kg, described by its height.
struct Ball;

impl Lagrangian<1> for Ball {
    fn value<T: Real>(&self, [height]: [T; 1], [speed]: [T; 1]) -> T {
        speed * speed / T::from(2.0) - T::from(9.81) * height
    }
}

/// A weight on a spring that swings with the frequency 1.
struct Spring;

impl Lagrangian<1> for Spring {
    fn value<T: Real>(&self, [q]: [T; 1], [speed]: [T; 1]) -> T {
        (speed * speed - q * q) / T::from(2.0)
    }
}
// ANCHOR_END: systems

// ANCHOR: newton
impl<S: Lagrangian<1>> Trip<S> {
    /// One step of Newton's method toward a path on which all slopes are zero.
    fn toward_level(&self, path: [f64; INNER]) -> Option<[f64; INNER]> {
        let slopes = partials(|path| self.action(path), path);
        let curvature = second_partials(|path| self.action(path), path);
        let step = solve(curvature, slopes)?;
        Some(std::array::from_fn(|i| path[i] - step[i]))
    }
}
// ANCHOR_END: newton

/// The path after a number of rounds.
fn after<S: Lagrangian<1>>(trip: &Trip<S>, rounds: u32) -> [f64; INNER] {
    (0..rounds).fold(trip.straight(), |path, _| trip.downhill(path))
}

/// The largest distance between a path and a function of the time.
fn deviation<S>(trip: &Trip<S>, path: [f64; INNER], exact: impl Fn(f64) -> f64) -> f64 {
    let dt = trip.duration / (INNER + 1) as f64;
    path.iter()
        .zip(1_u32..)
        .map(|(q, i)| (q - exact(f64::from(i) * dt)).abs())
        .fold(0.0, f64::max)
}

fn main() -> Result<(), &'static str> {
    // ANCHOR: ball
    // The ball is back in the hand after one second.
    let throw = Trip {
        system: Ball,
        ends: [0.0, 0.0],
        duration: 1.0,
    };
    let parabola = |t: f64| 9.81 / 2.0 * t * (1.0 - t);
    println!("rounds    action   largest distance from the parabola");
    for rounds in [0, 100, 300, 1_000, 3_000] {
        let path = after(&throw, rounds);
        let far = deviation(&throw, path, parabola);
        println!("{rounds:6}   {:7.4}   {far:.6} m", throw.action(path) + 0.0);
    }
    // ANCHOR_END: ball

    // ANCHOR: spring
    println!("\naction of a weight on a spring, from 0 to 1");
    println!("rounds    in 2 units of time    in 4 units of time");
    let [short, long] = [2.0, 4.0].map(|duration| Trip {
        system: Spring,
        ends: [0.0, 1.0],
        duration,
    });
    for rounds in [0, 1_000, 2_000, 3_000] {
        let [a, b] = [&short, &long].map(|trip| trip.action(after(trip, rounds)));
        println!("{rounds:6}    {a:18.4}    {b:18.1e}");
    }
    // ANCHOR_END: spring

    // ANCHOR: level
    let path = long.toward_level(long.straight()).ok_or("no level path")?;
    let far = deviation(&long, path, |t| t.sin() / 4f64.sin());
    println!(
        "\none step of Newton's method: action {:.4}",
        long.action(path)
    );
    println!("largest distance from the true motion: {far:.4}");
    // ANCHOR_END: level
    Ok(())
}
