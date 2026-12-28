// harness: run
//! A flash of light hits a sheet: the books of energy and momentum.
//!
//! Run with: `cargo run --example ch17_balance`

use bladeworks::Blade;
use bladeworks::grid::GridField;

/// The electric field sits on the points, and the magnetic field on the edges between.
const E: Blade = Blade::SCALAR;
const B: Blade = Blade::vector(0);

const CELLS: usize = 1600;
const DX: f64 = 0.05;
const DT: f64 = DX / 2.0;
/// The first point of the sheet.
const SHEET: usize = CELLS / 2;

// ANCHOR: state
/// A flash that moves along a line, a sheet that conducts, and what the sheet has got.
struct Flash {
    field: GridField<f64, 1>,
    conductivity: Vec<f64>,
    energy: f64,
    momentum: f64,
}
// ANCHOR_END: state

impl Flash {
    fn new(conductivity: Vec<f64>) -> Self {
        // The magnetic field is half a cell further and half a step earlier.
        let shape = |x: f64| (-((x + 15.0) / 3.0).powi(2)).exp() * (2.0 * x).cos();
        let field = GridField::from_fn([CELLS], [E, B], |blade, [i]| {
            let x = (i as f64 - SHEET as f64) * DX;
            shape(if blade == E { x } else { x + (DX + DT) / 2.0 })
        });
        Self {
            field,
            conductivity,
            energy: 0.0,
            momentum: 0.0,
        }
    }

    // ANCHOR: step
    fn step(&mut self) {
        let before = self.field.clone();
        self.field.leap(1, DT / DX);
        self.field.leap(0, DT / DX);
        for (k, conductivity) in self.conductivity.iter().enumerate() {
            let i = SHEET + k;
            // The current `J = σE` weakens the field. `E` is the mean value of the
            // step.
            let old = before.at(E, [i]);
            let new = self.field.at_mut(E, [i]);
            let share = conductivity * DT / 2.0;
            *new = (*new - share * old) / (1.0 + share);
            let e = (old + *new) / 2.0;
            let b = (self.field.at(B, [i - 1]) + self.field.at(B, [i])) / 2.0;
            // The field does the work `E·J` and gives the momentum `J × B`.
            self.energy += conductivity * e * e * DX * DT;
            self.momentum += conductivity * e * b * DX * DT;
        }
    }
    // ANCHOR_END: step

    // ANCHOR: field
    /// The energy and the momentum that are in the field, in a part of the line.
    fn in_field(&self, cells: std::ops::Range<usize>) -> [f64; 2] {
        // The magnetic field at the time of the electric one: between two half steps.
        let mut next = self.field.clone();
        next.leap(1, DT / DX);
        let parts = cells.map(|i| {
            let e = self.field.at(E, [i]);
            let left = (i + CELLS - 1) % CELLS;
            let b = |j| (self.field.at(B, [j]) + next.at(B, [j])) / 2.0;
            let square = self.field.at(B, [i]) * next.at(B, [i]);
            [(e * e + square) / 2.0, e * (b(left) + b(i)) / 2.0]
        });
        parts.fold([0.0; 2], |[u, p], [du, dp]| [u + du * DX, p + dp * DX])
    }
    // ANCHOR_END: field
}

/// A rounded number, without a minus in front of a zero.
fn rounded(x: f64) -> f64 {
    (x * 1e3).round() / 1e3 + 0.0
}

fn main() {
    // ANCHOR: film
    // A thin film that lets a part of the light through.
    let mut flash = Flash::new(vec![2.0 / DX]);
    let unit = flash.in_field(0..CELLS);
    println!("           energy                      momentum");
    println!("time   field   film     sum       field    film     sum");
    for time in (0..=25).step_by(5) {
        let [u, p] = flash.in_field(0..CELLS);
        let [u, p] = [u / unit[0], p / unit[1]];
        let [a, b] = [flash.energy / unit[0], flash.momentum / unit[1]];
        let sums = [u + a, p + b];
        let [u, a, p, b] = [u, a, p, b].map(rounded);
        println!(
            "{time:4}  {u:6.3} {a:6.3} {:8.5}     {p:6.3}  {b:6.3} {:8.5}",
            sums[0], sums[1]
        );
        for _ in 0..(5.0 / DT) as u32 {
            flash.step();
        }
    }
    // ANCHOR_END: film

    // ANCHOR: sheets
    println!("\nsheet    back  absorbed  through   momentum   absorbed + 2 back");
    let black = (0..400)
        .map(|k| (f64::from(k) * DX / 10.0).powi(2) * 0.8)
        .collect();
    let sheets = [
        ("film", vec![2.0 / DX]),
        ("mirror", vec![1e6]),
        ("black", black),
    ];
    for (name, conductivity) in sheets {
        let mut flash = Flash::new(conductivity);
        for _ in 0..(45.0 / DT) as u32 {
            flash.step();
        }
        let [back, _] = flash.in_field(0..SHEET);
        let [through, _] = flash.in_field(SHEET..CELLS);
        let [back, absorbed, through, momentum] =
            [back, flash.energy, through, flash.momentum].map(|x| x / unit[0]);
        println!(
            "{name:7} {back:5.3}     {absorbed:5.3}    {through:5.3}      {momentum:5.3}               {:5.3}",
            absorbed + 2.0 * back
        );
    }
    // ANCHOR_END: sheets
}
