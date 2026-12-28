//! Many equations with few unknowns, solved as well as possible (Volume 4, Chapter 9).

// ANCHOR: squares
/// Linear equations `a₀x₀ + a₁x₁ + … = b` for the same unknowns, usually more than can
/// be fulfilled. The solution makes the sum of the squared errors as small as possible.
#[derive(Clone, Debug, PartialEq)]
pub struct LeastSquares {
    /// `AᵀA`, row by row. Only this much of the equations is needed.
    matrix: Vec<Vec<f64>>,
    /// `Aᵀb`.
    right: Vec<f64>,
    /// The sum of the squares of all `b`.
    squares: f64,
}

impl LeastSquares {
    /// No equations yet.
    pub fn new(unknowns: usize) -> Self {
        Self {
            matrix: vec![vec![0.0; unknowns]; unknowns],
            right: vec![0.0; unknowns],
            squares: 0.0,
        }
    }

    /// Adds an equation, given by the factors of the unknowns that occur in it.
    ///
    /// # Panics
    ///
    /// Panics if there is no such unknown.
    pub fn add(&mut self, terms: &[(usize, f64)], value: f64) {
        self.squares += value * value;
        for &(i, a) in terms {
            self.right[i] += a * value;
            for &(j, b) in terms {
                self.matrix[i][j] += a * b;
            }
        }
    }

    /// The best solution, or `None` if the equations leave something open.
    ///
    /// A positive `damping` keeps the solution small, by adding the equations
    /// `√damping · xᵢ = 0`.
    pub fn solve(&self, damping: f64) -> Option<Vec<f64>> {
        let lower = self.lower(damping)?;
        let mut solution = forward(&lower, &self.right);
        // Backward through the rows, with `Lᵀ`.
        for i in (0..solution.len()).rev() {
            solution[i] /= lower[i][i];
            let x = solution[i];
            for (y, l) in solution.iter_mut().zip(&lower[i][..i]) {
                *y -= l * x;
            }
        }
        Some(solution)
    }

    /// Cholesky's method: the matrix as `L Lᵀ`, with zeros above the diagonal of `L`.
    fn lower(&self, damping: f64) -> Option<Vec<Vec<f64>>> {
        let mut lower: Vec<Vec<f64>> = Vec::with_capacity(self.matrix.len());
        for (i, row) in self.matrix.iter().enumerate() {
            let mut new = Vec::with_capacity(i + 1);
            for (above, &a) in lower.iter().zip(row) {
                let known: f64 = dot(&new, above);
                new.push((a - known) / above[new.len()]);
            }
            let square = row[i] + damping - dot(&new, &new);
            // What is left of a dependent unknown is only rounding.
            if square <= 1e-14 * (row[i] + damping) || square.is_nan() {
                return None;
            }
            new.push(square.sqrt());
            lower.push(new);
        }
        Some(lower)
    }
}

/// Solves `L y = b`, row by row.
fn forward(lower: &[Vec<f64>], right: &[f64]) -> Vec<f64> {
    let mut solution = Vec::with_capacity(right.len());
    for (i, (row, value)) in lower.iter().zip(right).enumerate() {
        solution.push((value - dot(row, &solution)) / row[i]);
    }
    solution
}

/// The sum of the products, as far as both lists go.
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}
// ANCHOR_END: squares

// ANCHOR: variances
impl LeastSquares {
    /// How uncertain the unknowns are: their variances, if the value of every equation
    /// has an independent error with the variance 1.
    pub fn variances(&self) -> Option<Vec<f64>> {
        // The diagonal of the inverse of `AᵀA = L Lᵀ`: the squared columns of `L⁻¹`.
        let lower = self.lower(0.0)?;
        let variance = |i: usize| {
            let mut right = vec![0.0; lower.len()];
            right[i] = 1.0;
            let column = forward(&lower, &right);
            dot(&column, &column)
        };
        Some((0..lower.len()).map(variance).collect())
    }
}
// ANCHOR_END: variances

// ANCHOR: scaled
impl LeastSquares {
    /// The sum of the squared errors, if all unknowns are zero.
    pub fn squares(&self) -> f64 {
        self.squares
    }

    /// How the sum of the squared errors changes with each unknown, if all of them are
    /// zero.
    pub fn slopes(&self) -> Vec<f64> {
        self.right.iter().map(|value| -2.0 * value).collect()
    }

    /// The same equations, with a preference for small solutions: every unknown is held
    /// as if the equations had determined it better by a certain `share`.
    pub fn held(&self, share: f64) -> Self {
        let mut held = self.clone();
        for (i, row) in held.matrix.iter_mut().enumerate() {
            row[i] *= 1.0 + share;
        }
        held
    }
}
// ANCHOR_END: scaled

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::random::Random;

    #[test]
    fn variances_are_those_of_many_attempts() {
        let mut random = Random::new(72);
        let rows: [[f64; 2]; 5] = std::array::from_fn(|_| {
            [random.between(-2.0, 2.0), random.between(-2.0, 2.0)]
        });
        let mut solve = || {
            let mut equations = LeastSquares::new(2);
            for [a, b] in rows {
                equations.add(&[(0, a), (1, b)], random.normal());
            }
            equations
        };
        let expected = solve().variances().expect("independent");
        let runs = 20_000;
        let mut squares = [0.0; 2];
        for _ in 0..runs {
            let solution = solve().solve(0.0).expect("independent");
            for (sum, x) in squares.iter_mut().zip(solution) {
                *sum += x * x / f64::from(runs);
            }
        }
        for (measured, expected) in squares.iter().zip(expected) {
            assert!((measured / expected - 1.0).abs() < 0.05);
        }
    }

    #[test]
    fn exact_equations_have_their_solution() {
        let mut random = Random::new(70);
        for size in 1..9 {
            let exact: Vec<f64> =
                (0..size).map(|_| random.between(-3.0, 3.0)).collect();
            let mut equations = LeastSquares::new(size);
            for _ in 0..size + 3 {
                let factors: Vec<(usize, f64)> =
                    (0..size).map(|i| (i, random.between(-1.0, 1.0))).collect();
                let value = factors.iter().map(|&(i, a)| a * exact[i]).sum();
                equations.add(&factors, value);
            }
            let found = equations.solve(0.0).expect("enough equations");
            for (x, y) in found.iter().zip(&exact) {
                assert_close!(*x, *y);
            }
        }
    }

    #[test]
    fn a_line_through_three_points_is_a_compromise() {
        // y = m x + n through (0, 0), (1, 1) and (2, 1).
        let mut equations = LeastSquares::new(2);
        for (x, y) in [(0.0, 0.0), (1.0, 1.0), (2.0, 1.0)] {
            equations.add(&[(0, x), (1, 1.0)], y);
        }
        let found = equations.solve(0.0).expect("two unknowns, three points");
        assert_close!(found[0], 0.5);
        assert_close!(found[1], 1.0 / 6.0);
    }

    #[test]
    fn damping_decides_what_the_equations_leave_open() {
        let mut equations = LeastSquares::new(2);
        equations.add(&[(0, 1.0), (1, 1.0)], 2.0);
        assert_eq!(equations.solve(0.0), None);
        let found = equations.solve(1e-9).expect("damped");
        assert!((found[0] - 1.0).abs() < 1e-6 && (found[1] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn slopes_belong_to_the_sum_of_the_squares() {
        let mut equations = LeastSquares::new(1);
        equations.add(&[(0, 2.0)], 3.0);
        assert_eq!(equations.squares(), 9.0);
        // (2x - 3)² has the slope -12 at x = 0.
        assert_eq!(equations.slopes(), [-12.0]);
        // Held by a share of 1, the unknown goes half of its way.
        let held = equations.held(1.0).solve(0.0).expect("determined");
        assert_close!(held[0], 0.75);
    }
}
