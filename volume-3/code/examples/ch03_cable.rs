// harness: run
//! The field in a cable, from the potential on a grid.
//!
//! Run with: `cargo run --example ch03_cable`

use bladeworks::Blade;
use bladeworks::grid::GridField;
use std::f64::consts::TAU;

type Field = GridField<f64, 2>;

const POINT: Blade = Blade::SCALAR;

// ANCHOR: cable
/// The cross section of a cable: at some points, the potential is given by the metal.
struct Cable {
    points: usize,
    /// 1 on the inner conductor, 0 on the outer one, `None` in between.
    metal: fn([f64; 2]) -> Option<f64>,
}

/// A square tube with a square rod inside, half as wide.
fn square([x, y]: [f64; 2]) -> Option<f64> {
    match x.abs().max(y.abs()) {
        r if r <= 0.5 => Some(1.0),
        r if r >= 1.0 => Some(0.0),
        _ => None,
    }
}

/// The same with circles.
fn round([x, y]: [f64; 2]) -> Option<f64> {
    match x * x + y * y {
        r2 if r2 <= 0.25 => Some(1.0),
        r2 if r2 >= 1.0 => Some(0.0),
        _ => None,
    }
}
// ANCHOR_END: cable

// ANCHOR: free
impl Cable {
    /// The potential of the metal at a point of the grid, which reaches from -1 to 1.
    fn metal(&self, point: [usize; 2]) -> Option<f64> {
        let middle = (self.points / 2) as f64;
        (self.metal)(point.map(|i| (i as f64 - middle) / middle))
    }

    /// A field with the given number at every point, and zero in the metal.
    fn free(&self, value: impl Fn([usize; 2]) -> f64) -> Field {
        Field::from_fn([self.points; 2], [POINT], |_, point| {
            match self.metal(point) {
                Some(_) => 0.0,
                None => value(point),
            }
        })
    }

    /// The potential of the metal, and zero in between.
    fn start(&self) -> Field {
        Field::from_fn([self.points; 2], [POINT], |_, point| {
            self.metal(point).unwrap_or(0.0)
        })
    }
}
// ANCHOR_END: free

// ANCHOR: relax
impl Cable {
    /// What `∇²φ` leaves over at the points between the metal.
    fn error(&self, potential: &Field) -> Field {
        let laplacian = potential.nabla().nabla();
        self.free(|point| laplacian.at(POINT, point))
    }

    /// Replaces every value by the average of its four neighbors, again and again.
    fn relax(&self, tolerance: f64) -> (Field, u32) {
        let mut potential = self.start();
        let mut error = self.error(&potential);
        let goal = error.dot(&error) * tolerance * tolerance;
        let mut steps = 0;
        while error.dot(&error) > goal {
            potential.add_scaled(&error, 0.25);
            error = self.error(&potential);
            steps += 1;
        }
        (potential, steps)
    }
}
// ANCHOR_END: relax

// ANCHOR: conjugate
impl Cable {
    /// The same equation, solved by conjugate gradients.
    fn solve(&self, tolerance: f64) -> Option<(Field, usize)> {
        let mut potential = self.start();
        let map = |free: &Field| {
            let mut result = Field::zero(free.size());
            result.add_scaled(&self.error(free), -1.0);
            result
        };
        let (free, steps) = Field::solve(map, &self.error(&potential), tolerance)?;
        potential.add_scaled(&free, 1.0);
        Some((potential, steps))
    }
}
// ANCHOR_END: conjugate

// ANCHOR: charge
/// The charge of the inner conductor, per length: all the field lines that leave it.
fn charge(potential: &Field) -> f64 {
    let divergence = potential.outer().inner();
    let [n, m] = potential.size();
    let rod = (0..n).flat_map(|i| (0..m).map(move |j| [i, j]));
    rod.filter(|&point| potential.at(POINT, point) == 1.0)
        .map(|point| -divergence.at(POINT, point))
        .sum()
}
// ANCHOR_END: charge

fn main() -> Result<(), &'static str> {
    let failed = "the solver did not reach its goal";
    // ANCHOR: race
    println!("points     relaxation   conjugate gradients");
    for points in [16, 32, 64, 128] {
        let cable = Cable {
            points,
            metal: square,
        };
        let (a, slow) = cable.relax(1e-6);
        let (b, fast) = cable.solve(1e-6).ok_or(failed)?;
        assert!((charge(&a) - charge(&b)).abs() < 1e-3);
        println!("{points:4}²   {slow:7} steps   {fast:13} steps");
    }
    // ANCHOR_END: race

    // ANCHOR: capacity
    println!("\n           square    round    (formula)   impedance of the square");
    for points in [16, 32, 64, 128, 256] {
        let [Some(square), Some(round)] = [square, round].map(|metal| {
            let (potential, _) = Cable { points, metal }.solve(1e-9)?;
            Some(charge(&potential))
        }) else {
            return Err(failed);
        };
        let exact = TAU / 2f64.ln();
        let impedance = 376.73 / square;
        println!(
            "{points:4}²   {square:9.4} {round:8.3} {exact:10.3}   {impedance:12.2} Ω"
        );
    }
    // ANCHOR_END: capacity
    Ok(())
}
