//! Small vibrations of a system near its position of rest (Volume 2, Chapter 14).

use std::array;

use crate::dual::{Dual, second_partials};

// ANCHOR: turn
/// Turns the matrix by a rotation in the plane of the coordinates `p` and `q`, so that
/// the entry that couples them disappears. `axes` collects all rotations.
fn uncouple<const N: usize>(
    matrix: &mut [[f64; N]; N],
    axes: &mut [[f64; N]; N],
    p: usize,
    q: usize,
) {
    let angle = 0.5 * (2.0 * matrix[p][q]).atan2(matrix[p][p] - matrix[q][q]);
    let (sin, cos) = angle.sin_cos();
    let turn = |a: f64, b: f64| (cos * a + sin * b, cos * b - sin * a);
    for row in matrix.iter_mut() {
        (row[p], row[q]) = turn(row[p], row[q]);
    }
    for rows in [matrix, axes] {
        for i in 0..N {
            (rows[p][i], rows[q][i]) = turn(rows[p][i], rows[q][i]);
        }
    }
}

/// The directions in which a symmetric matrix is only a stretch, and the factors, with
/// the smallest first: Jacobi's method.
pub fn principal_directions<const N: usize>(
    mut matrix: [[f64; N]; N],
) -> [(f64, [f64; N]); N] {
    let mut axes = array::from_fn(|i| array::from_fn(|j| f64::from(u8::from(i == j))));
    // Each sweep squares the size of the rest, once it is small.
    for _ in 0..30 {
        for p in 0..N {
            for q in p + 1..N {
                uncouple(&mut matrix, &mut axes, p, q);
            }
        }
    }
    let mut found = array::from_fn(|i| (matrix[i][i], axes[i]));
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}
// ANCHOR_END: turn

// ANCHOR: modes
/// A pattern of motion in which all coordinates swing with the same frequency.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode<const N: usize> {
    /// The square of the frequency in radians per unit of time. Negative if the system
    /// falls away from the position instead of swinging around it.
    pub square: f64,
    /// How far each coordinate swings, up to a common factor.
    pub shape: [f64; N],
}

/// The modes of a system at a position of rest, with the slowest first.
pub fn modes<const N: usize>(
    masses: [f64; N],
    potential: impl Fn([Dual<Dual>; N]) -> Dual<Dual>,
    rest: [f64; N],
) -> [Mode<N>; N] {
    let stiffness = second_partials(potential, rest);
    let root = masses.map(f64::sqrt);
    let scaled = |i: usize, j: usize| stiffness[i][j] / (root[i] * root[j]);
    let matrix = array::from_fn(|i| array::from_fn(|j| scaled(i, j)));
    principal_directions(matrix).map(|(square, direction)| Mode {
        square,
        shape: array::from_fn(|i| direction[i] / root[i]),
    })
}
// ANCHOR_END: modes

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;

    #[test]
    fn directions_are_perpendicular_and_stretched() {
        let mut random = Random::new(170);
        for _ in 0..50 {
            let entries: [[f64; 6]; 6] =
                array::from_fn(|_| array::from_fn(|_| random.between(-1.0, 1.0)));
            let matrix: [[f64; 6]; 6] =
                array::from_fn(|i| array::from_fn(|j| entries[i][j] + entries[j][i]));
            let found = principal_directions(matrix);
            for (n, (factor, axis)) in found.iter().enumerate() {
                for (row, x) in matrix.iter().zip(axis) {
                    let image: f64 = row.iter().zip(axis).map(|(m, x)| m * x).sum();
                    assert!((image - factor * x).abs() < 1e-10);
                }
                for (m, (_, other)) in found.iter().enumerate() {
                    let dot: f64 = axis.iter().zip(other).map(|(a, b)| a * b).sum();
                    assert!((dot - f64::from(u8::from(m == n))).abs() < 1e-12);
                }
            }
            assert!(found.windows(2).all(|pair| pair[0].0 <= pair[1].0));
        }
    }

    #[test]
    fn three_weights_on_a_line_match_the_formula() {
        let spring = |a: Dual<Dual>, b: Dual<Dual>| {
            let stretch = b - a - Dual::constant(Dual::constant(1.0));
            stretch * stretch * Dual::constant(Dual::constant(0.5 * 7.0))
        };
        let potential = |[a, b, c]: [Dual<Dual>; 3]| spring(a, b) + spring(b, c);
        let (outer, inner) = (16.0, 12.0);
        let found = modes([outer, inner, outer], potential, [-1.0, 0.0, 1.0]);
        let expected = [0.0, 7.0 / outer, 7.0 / outer * (1.0 + 2.0 * outer / inner)];
        for (mode, square) in found.iter().zip(expected) {
            assert!((mode.square - square).abs() < 1e-12);
        }
        // The slowest is a translation, and in the next one the center stands still.
        let [a, b, c] = found[0].shape;
        assert!((a - b).abs() < 1e-12 && (b - c).abs() < 1e-12);
        assert!(found[1].shape[1].abs() < 1e-12);
    }
}
