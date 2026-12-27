// harness: run
//! An electron on a line, by the equation of Dirac: every step at the speed of light.
//!
//! Run with: `cargo run --example ch15_electron`

use bladeworks::algebra::Sta;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, in_spacetime, time_and_place};
use bladeworks::spinor::{flow, phase, phase_plane};
use bladeworks::versor::Versor;
use std::f64::consts::TAU;

/// The size of a cell. A time step is as long as light needs to cross it.
const STEP: f64 = 0.05;

/// The number of cells. The line is closed to a ring.
const CELLS: usize = 1600;

/// The place of a cell. The middle of the line is zero.
fn place(cell: usize) -> f64 {
    (cell as f64 - CELLS as f64 / 2.0) * STEP
}

/// The state of an electron in every cell.
struct Electron {
    mass: f64,
    cells: Vec<Spacetime>,
}

// ANCHOR: packet
impl Electron {
    /// Many plane waves with momenta around a mean value, each with its own amplitude.
    /// At the time zero they are in step in the middle, and nowhere else.
    fn packet(mass: f64, momentum: f64, amplitude: impl Fn(f64) -> Spacetime) -> Self {
        // These waves fit into the ring. A width of 3 needs a range of momenta of 1/6.
        let waves = (-40..=40).map(|n| TAU * f64::from(n) / (CELLS as f64 * STEP));
        let waves = waves.map(|k| {
            let weight = (-9.0 * (k - momentum).powi(2)).exp();
            (k, amplitude(k) * weight)
        });
        let waves: Vec<_> = waves.collect();
        let state = |x: f64| waves.iter().map(|&(k, wave)| wave * phase(k * x)).sum();
        let cells = (0..CELLS).map(place).map(state).collect();
        Self { mass, cells }
    }
}
// ANCHOR_END: packet

// ANCHOR: step
impl Electron {
    fn step(&mut self) {
        self.mix(STEP / 2.0);
        self.fly();
        self.mix(STEP / 2.0);
    }

    /// One half moves a cell to the right, the other half a cell to the left.
    fn fly(&mut self) {
        let s1 = in_spacetime(Vector3::E1);
        let half = |sign: f64| {
            let part = |&psi: &Spacetime| (psi + s1 * psi * sign) * 0.5;
            self.cells.iter().map(part).collect::<Vec<_>>()
        };
        let [mut right, mut left] = [1.0, -1.0].map(half);
        right.rotate_right(1);
        left.rotate_left(1);
        self.cells = right.into_iter().zip(left).map(|(a, b)| a + b).collect();
    }

    /// The mass turns each half into the other.
    fn mix(&mut self, dt: f64) {
        let g0 = Spacetime::basis(0);
        let (sin, cos) = (self.mass * dt).sin_cos();
        for psi in &mut self.cells {
            *psi = *psi * cos - g0 * *psi * g0 * phase_plane() * sin;
        }
    }
}
// ANCHOR_END: step

impl Electron {
    /// The mean place, the width, and the mean velocity.
    fn observe(&self) -> [f64; 3] {
        let mut sums = [0.0; 4];
        for (x, &psi) in (0..CELLS).map(place).zip(&self.cells) {
            let (density, flow) = time_and_place(flow(psi));
            let parts = [density, density * x, density * x * x, flow.x];
            for (sum, part) in sums.iter_mut().zip(parts) {
                *sum += part;
            }
        }
        let [total, x, square, flow] = sums;
        let mean = x / total;
        let numbers = [mean, (square / total - mean * mean).sqrt(), flow / total];
        numbers.map(|x| (x * 100.0).round() / 100.0 + 0.0)
    }
}

fn main() {
    // ANCHOR: electrons
    // The energy is positive if the amplitude is a boost to the velocity of the wave.
    let boost = |k: f64| Versor::<Sta>::boost(Vector3::E1 * k.asinh()).into();
    let to_the_right = Spacetime::from(1.0) + in_spacetime(Vector3::E1);
    let mut electrons = [
        Electron::packet(1.0, 0.0, boost),
        Electron::packet(1.0, 0.75, boost),
        Electron::packet(0.0, 0.75, |_| to_the_right),
    ];
    // ANCHOR_END: electrons
    println!("        at rest        momentum 0.75   without mass");
    println!("time   place width     place width     place width");
    for time in (0..=25).step_by(5) {
        let [a, b, c] = [0, 1, 2].map(|k| {
            let [x, width, _] = electrons[k].observe();
            format!("{x:6.2} {width:5.2}")
        });
        println!("{time:4}   {a}    {b}    {c}");
        for electron in &mut electrons {
            for _ in 0..100 {
                electron.step();
            }
        }
    }

    // ANCHOR: trembling
    let mut electron = Electron::packet(1.0, 0.0, |_| to_the_right);
    println!("\nstarted to the right, with mass\ntime   place   velocity");
    for half in 0..=12 {
        let [x, _, velocity] = electron.observe();
        println!("{:4.1}  {x:6.2}     {velocity:5.2}", f64::from(half) / 2.0);
        for _ in 0..10 {
            electron.step();
        }
    }
    // ANCHOR_END: trembling
}
