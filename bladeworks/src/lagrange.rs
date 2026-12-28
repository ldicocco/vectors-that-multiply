//! Mechanics from a Lagrangian, for any coordinates (Volume 2, Chapter 9).

use crate::dual::{Dual, partials, second_partials};
use crate::mechanics::{Many, Motion};
use crate::scalar::Real;

// ANCHOR: lagrangian
/// A system with `N` coordinates, described by one function.
pub trait Lagrangian<const N: usize> {
    /// The kinetic minus the potential energy, for coordinates `q` and their rates `v`.
    fn value<T: Real>(&self, q: [T; N], v: [T; N]) -> T;
}

/// The coordinates of a system and their rates.
pub type Coordinates<const N: usize> = Motion<Many<f64, N>>;
// ANCHOR_END: lagrangian

// ANCHOR: momenta
/// The momentum of each coordinate, `∂L/∂v`.
pub fn momenta<const N: usize>(
    system: &impl Lagrangian<N>,
    at: Coordinates<N>,
) -> [f64; N] {
    let q = at.position.0.map(Dual::constant);
    partials(|v| system.value(q, v), at.velocity.0)
}

/// The energy `p · v - L`, which is constant if `L` does not depend on the time.
pub fn energy<const N: usize>(system: &impl Lagrangian<N>, at: Coordinates<N>) -> f64 {
    let (q, v) = (at.position.0, at.velocity.0);
    let products = momenta(system, at).into_iter().zip(v).map(|(p, v)| p * v);
    products.sum::<f64>() - system.value(q, v)
}
// ANCHOR_END: momenta

// ANCHOR: accelerations
/// The accelerations that the Euler–Lagrange equation demands.
///
/// `None` if the kinetic energy does not react to some change of the velocities.
pub fn accelerations<const N: usize>(
    system: &impl Lagrangian<N>,
    at: Coordinates<N>,
) -> Option<[f64; N]> {
    let (q, v) = (at.position.0, at.velocity.0);
    let slopes = partials(|q| system.value(q, v.map(Dual::constant)), q);
    // The momenta change along the motion, even while v stays the same.
    let moving = std::array::from_fn(|i| {
        Dual::constant(Dual {
            value: q[i],
            slope: v[i],
        })
    });
    let drift: [f64; N] = std::array::from_fn(|i| {
        let mut v = v.map(Dual::from);
        v[i].slope = Dual::constant(1.0);
        system.value(moving, v).slope.slope
    });
    // d/dt ∂L/∂v = mass · a + drift, and this must be ∂L/∂q.
    let fixed = q.map(Dual::from);
    let mass = second_partials(|v| system.value(fixed, v), v);
    solve(mass, std::array::from_fn(|i| slopes[i] - drift[i]))
}
// ANCHOR_END: accelerations

// ANCHOR: solve
/// Solves `matrix · x = right`, or `None` if there is no single solution, up to
/// rounding errors.
pub fn solve<const N: usize>(
    mut matrix: [[f64; N]; N],
    mut right: [f64; N],
) -> Option<[f64; N]> {
    let sizes: [f64; N] = std::array::from_fn(|column| {
        let entries = matrix.iter().map(|row| row[column].abs());
        entries.fold(0.0, f64::max)
    });
    for column in 0..N {
        // The largest entry of the column keeps rounding errors small.
        let size = |row: usize| matrix[row][column].abs();
        let best = (column..N).max_by(|&a, &b| size(a).total_cmp(&size(b)))?;
        // What is left of a column that depends on the others is a rounding error.
        if size(best) <= 1e-14 * sizes[column] {
            return None;
        }
        matrix.swap(column, best);
        right.swap(column, best);
        let pivot = matrix[column];
        // Subtract this row from the others until the rest of the column is zero.
        for row in (0..N).filter(|&row| row != column) {
            let factor = matrix[row][column] / pivot[column];
            for (entry, above) in matrix[row].iter_mut().zip(pivot) {
                *entry -= factor * above;
            }
            right[row] -= factor * right[column];
        }
    }
    Some(std::array::from_fn(|i| right[i] / matrix[i][i]))
}
// ANCHOR_END: solve

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::mechanics::rk4_step;
    use crate::plane::Vector2;
    use crate::random::Random;

    /// A planet in polar coordinates: distance and angle.
    struct Planet;

    impl Lagrangian<2> for Planet {
        fn value<T: Real>(&self, [r, _]: [T; 2], [speed, turn]: [T; 2]) -> T {
            T::from(0.5) * (speed * speed + r * r * turn * turn) + T::ONE / r
        }
    }

    /// Two rods of length 1 with masses 1 at their ends, hanging from each other.
    struct DoublePendulum;

    impl Lagrangian<2> for DoublePendulum {
        fn value<T: Real>(&self, [a, b]: [T; 2], [u, v]: [T; 2]) -> T {
            let kinetic = u * u + T::from(0.5) * v * v + u * v * (a - b).cos();
            kinetic + T::from(2.0) * a.cos() + b.cos()
        }
    }

    fn state<const N: usize>(position: [f64; N], velocity: [f64; N]) -> Coordinates<N> {
        Motion {
            position: Many(position),
            velocity: Many(velocity),
        }
    }

    #[test]
    fn a_planet_feels_the_centrifugal_term_by_itself() {
        let at = state([2.0, 0.3], [0.1, 0.4]);
        let [radial, angular] = accelerations(&Planet, at).expect("a mass");
        assert_close!(radial, 2.0 * 0.4 * 0.4 - 0.25);
        assert_close!(angular, -2.0 * 0.1 * 0.4 / 2.0);
        // The momentum of the angle is the angular momentum.
        assert_close!(momenta(&Planet, at)[1], 4.0 * 0.4);
        assert_close!(energy(&Planet, at), 0.5 * (0.01 + 4.0 * 0.16) - 0.5);
    }

    #[test]
    fn accelerations_of_a_double_pendulum_match_the_textbook() {
        let mut random = Random::new(130);
        for _ in 0..50 {
            let [a, b, u, v] = std::array::from_fn(|_| random.between(-3.0, 3.0));
            let found = accelerations(&DoublePendulum, state([a, b], [u, v]));
            let (sin, cos) = (a - b).sin_cos();
            // 2 a″ + cos b″ = -sin v² - 2 sin a, cos a″ + b″ = sin u² - sin b.
            let right = [-sin * v * v - 2.0 * a.sin(), sin * u * u - b.sin()];
            let expected = solve([[2.0, cos], [cos, 1.0]], right);
            let (found, expected) = found.zip(expected).expect("masses");
            assert_close!(found[0], expected[0]);
            assert_close!(found[1], expected[1]);
        }
    }

    #[test]
    fn the_energy_is_constant() {
        let start = state([2.0, 1.0], [0.0, 0.0]);
        let rate = |at: Coordinates<2>| Motion {
            position: at.velocity,
            velocity: Many(accelerations(&DoublePendulum, at).expect("masses")),
        };
        let end = (0..5_000).fold(start, |at, _| rk4_step(at, 0.002, rate));
        let change = energy(&DoublePendulum, end) - energy(&DoublePendulum, start);
        assert!(change.abs() < 1e-9, "{change}");
    }

    #[test]
    fn linear_systems_are_solved_or_refused() {
        let mut random = Random::new(131);
        for _ in 0..50 {
            let matrix: [[f64; 4]; 4] = std::array::from_fn(|_| {
                std::array::from_fn(|_| random.between(-1.0, 1.0))
            });
            let x: [f64; 4] = std::array::from_fn(|_| random.between(-1.0, 1.0));
            let right = matrix.map(|row| row.iter().zip(x).map(|(a, x)| a * x).sum());
            let found = solve(matrix, right).expect("a random matrix");
            for (found, x) in found.into_iter().zip(x) {
                assert!((found - x).abs() < 1e-9);
            }
        }
        // The first entry is zero: rows must change places.
        let swapped = solve([[0.0, 1.0], [2.0, 0.0]], [3.0, 4.0]);
        assert_eq!(swapped, Some([2.0, 3.0]));
        assert_eq!(solve([[1.0, 2.0], [2.0, 4.0]], [1.0, 1.0]), None);
    }

    #[test]
    fn rounding_does_not_hide_a_dependent_equation() {
        // The last row is the sum of the others.
        let matrix = [[0.1, 0.2, 0.3], [0.7, 0.1, 0.4], [0.8, 0.3, 0.7]];
        assert_eq!(solve(matrix, [1.0, 2.0, 4.0]), None);
        // Small numbers are no reason to give up.
        let small = solve([[1e-200, 0.0], [0.0, 2e-200]], [1e-200, 1e-200]);
        assert_close!(small.map(Vector2::from), Some([1.0, 0.5].into()));
    }
}
