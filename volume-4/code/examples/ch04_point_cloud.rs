// harness: run
//! A laser scan is moved by one motion, in different ways.
//!
//! Run with: `cargo run --example ch04_point_cloud`, and for the times with
//! `cargo run --release --example ch04_point_cloud times`

use std::hint::black_box;

use bladeworks::algebra::Pga3;
use bladeworks::batch::Points;
use bladeworks::generated::compose;
use bladeworks::random::Random;
use bladeworks::rigid::{Line, Motor, Point};
use bladeworks::space::{Bivector3, Even3, Rotor3, Vector3};
use bladeworks::{Approx, Multivector, Scalar, Versor};
use volume_4::timing;

// ANCHOR: scan
/// What a scanner in a hall of 40 m by 20 m by 8 m sees: points on the floor and on two
/// walls, with an error of up to 2 mm.
fn scan(count: usize) -> Vec<Vector3> {
    let mut random = Random::new(6);
    let mut point = |i: usize| {
        let [u, v] = [40.0, 20.0].map(|size| random.between(0.0, size));
        let noise = random.between(-0.002, 0.002);
        match i % 3 {
            0 => Vector3::new(u, v, noise),
            1 => Vector3::new(u, 20.0 + noise, 0.4 * v),
            _ => Vector3::new(40.0 + noise, v, 0.2 * u),
        }
    };
    (0..count).map(&mut point).collect()
}
// ANCHOR_END: scan

// ANCHOR: blocks
/// Eight points: rows again, but short ones.
#[derive(Clone, Copy)]
struct Block<T, const N: usize = 8> {
    x: [T; N],
    y: [T; N],
    z: [T; N],
}

impl<T: Scalar, const N: usize> Block<T, N> {
    fn transform(&mut self, rows: &[[T; 4]; 3]) {
        let points = self.x.iter_mut().zip(&mut self.y).zip(&mut self.z);
        for ((x, y), z) in points {
            let (p, q, r) = (*x, *y, *z);
            [*x, *y, *z] = rows.map(|[a, b, c, d]| a * p + b * q + c * r + d);
        }
    }

    /// The same, one new row after the other.
    fn transform_by_rows(&mut self, rows: &[[T; 4]; 3]) {
        let [x, y, z] = rows.map(|[a, b, c, d]| {
            std::array::from_fn(|i| a * self.x[i] + b * self.y[i] + c * self.z[i] + d)
        });
        *self = Self { x, y, z };
    }
}
// ANCHOR_END: blocks

fn blocks<T: Scalar>(points: &[[T; 3]]) -> Vec<Block<T>> {
    let chunks = points.chunks(8).map(|chunk| {
        // Missing points at the end are filled up with copies of the last one.
        let at = |i: usize| chunk[i.min(chunk.len() - 1)];
        let row = |k: usize| std::array::from_fn(|i| at(i)[k]);
        Block {
            x: row(0),
            y: row(1),
            z: row(2),
        }
    });
    chunks.collect()
}

fn single(v: Vector3) -> [f32; 3] {
    <[f64; 3]>::from(v).map(|x| x as f32)
}

fn single_rows(rows: [[f64; 4]; 3]) -> [[f32; 4]; 3] {
    rows.map(|row| row.map(|x| x as f32))
}

fn main() -> Result<(), &'static str> {
    // The scanner stood at (12, 5) and looked in the direction of 100°.
    let turn = Rotor3::exp(Bivector3::new(0.01, -0.02, 100_f64.to_radians()));
    let motion = Motor::from_parts(turn, Vector3::new(12.0, 5.0, 1.7));
    let points = scan(if timing::wanted() { 100_000 } else { 3000 });
    let rows = motion.to_matrix();

    // ANCHOR: compare
    let exact: Vec<Vector3> = points
        .iter()
        .map(|&p| motion.apply(Point::from(p)).vector)
        .collect();
    let farthest = |moved: &mut dyn Iterator<Item = Vector3>| {
        let errors = moved.zip(&exact).map(|(a, b)| a.deviation(b));
        errors.fold(0.0, f64::max)
    };
    // ANCHOR_END: compare
    let versor = Versor::from(motion);
    let by_engine = points.iter().filter_map(|&p| {
        let moved = versor.apply(Multivector::<Pga3>::point(p));
        moved.position().map(Vector3::from)
    });
    let mut batch: Points = points.iter().map(|&p| p.into()).collect();
    batch.transform(&rows);
    let mut batch32: Points<f32> = points.iter().map(|&p| single(p)).collect();
    batch32.transform(&single_rows(rows));
    let wide = |[x, y, z]: [f32; 3]| Vector3::new(x.into(), y.into(), z.into());

    println!("largest difference to typed motors, in m");
    let size = |error: f64| {
        if error < 1e-12 {
            "below 1e-12"
        } else {
            "large"
        }
    };
    println!(
        "engine                 {}",
        size(farthest(&mut by_engine.into_iter()))
    );
    println!(
        "matrix, f64            {}",
        size(farthest(&mut batch.iter().map(Vector3::from)))
    );
    println!(
        "matrix, f32            {:.0e}",
        farthest(&mut batch32.iter().map(wide))
    );

    drift().ok_or("the axis is a line")?;
    if timing::wanted() {
        times(&points, motion);
    }
    Ok(())
}

// ANCHOR: drift
/// A robot joint makes many small steps. How far is the product of all of them from a
/// motion, and what does it make of a meter?
fn drift() -> Option<()> {
    let axis = Line::through(Vector3::new(1.0, 0.0, 0.0), Vector3::E3);
    // A full turn needs exactly 1000 steps.
    let step = Motor::rotation(axis, std::f64::consts::TAU / 1000.0)?;
    let double = step.coefficients();
    let single = double.map(|x| x as f32);
    println!("\nsteps      |M|² - 1, f32    |M|² - 1, f64    length of a meter, f32");
    let (mut a, mut b) = (Motor::IDENTITY.coefficients(), [0.0_f32; 8]);
    b[0] = 1.0;
    let excess = |m: [f64; 8]| m[..4].iter().map(|x| x * x).sum::<f64>() - 1.0;
    for count in 1..=1_000_000 {
        a = compose(&double, &a);
        b = compose(&single, &b);
        if [1000, 10_000, 100_000, 1_000_000].contains(&count) {
            let (long, short) = (excess(a), excess(b.map(f64::from)));
            // A sandwich with a motor of the wrong size stretches everything.
            let [s, yz, zx, xy, ..] = b.map(f64::from);
            let turn = Even3::from(s) + Bivector3::new(yz, zx, xy).into();
            let meter = (turn * Vector3::E1 * turn.reverse()).vector.length();
            println!("{count:7} {short:16.1e} {long:16.0e} {meter:25.6}");
        }
    }
    Some(())
}
// ANCHOR_END: drift

fn times(points: &[Vector3], motion: Motor) {
    let count = points.len();
    let rows = motion.to_matrix();
    let show = |name: &str, time| eprintln!("{name:30} {time}");
    eprintln!("\n{count} points, for one point");

    let versor = Versor::from(motion);
    let mut elements: Vec<_> = points
        .iter()
        .map(|&p| Multivector::<Pga3>::point(p))
        .collect();
    show(
        "engine",
        timing::measure(count, || {
            elements.iter_mut().for_each(|p| *p = versor.apply(*p));
            black_box(&elements);
        }),
    );
    let mut typed: Vec<Point> = points.iter().map(|&p| p.into()).collect();
    show(
        "typed motor",
        timing::measure(count, || {
            typed.iter_mut().for_each(|p| *p = motion.apply(*p));
            black_box(&typed);
        }),
    );
    let mut plain: Vec<[f64; 3]> = points.iter().map(|&p| p.into()).collect();
    show(
        "matrix, points in a row",
        timing::measure(count, || {
            for p in &mut plain {
                let [x, y, z] = *p;
                *p = rows.map(|[a, b, c, d]| a * x + b * y + c * z + d);
            }
            black_box(&plain);
        }),
    );
    let mut batch: Points = plain.iter().copied().collect();
    show(
        "matrix, three rows",
        timing::measure(count, || {
            batch.transform(black_box(&rows));
            black_box(&batch);
        }),
    );
    let mut boxes = blocks(&plain);
    show(
        "matrix, blocks of 8",
        timing::measure(count, || {
            boxes.iter_mut().for_each(|b| b.transform(&rows));
            black_box(&boxes);
        }),
    );
    show(
        "matrix, blocks of 8, by rows",
        timing::measure(count, || {
            boxes.iter_mut().for_each(|b| b.transform_by_rows(&rows));
            black_box(&boxes);
        }),
    );
    let small: Vec<[f32; 3]> = points.iter().map(|&p| single(p)).collect();
    let rows = single_rows(rows);
    let mut batch: Points<f32> = small.iter().copied().collect();
    show(
        "matrix, three rows, f32",
        timing::measure(count, || {
            batch.transform(black_box(&rows));
            black_box(&batch);
        }),
    );
    let mut boxes = blocks(&small);
    show(
        "matrix, blocks of 8, f32",
        timing::measure(count, || {
            boxes.iter_mut().for_each(|b| b.transform(&rows));
            black_box(&boxes);
        }),
    );
}
