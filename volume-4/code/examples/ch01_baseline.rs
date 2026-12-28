// harness: run
//! Four tasks with the engine of Volume 1: the work in them, and the time on request.
//!
//! Run with: `cargo run --example ch01_baseline`, and for the times with
//! `cargo run --release --example ch01_baseline times`

use std::hint::black_box;

use bladeworks::algebra::{self, Algebra, Cga3, Pga3, blades};
use bladeworks::generated::compose;
use bladeworks::random::Random;
use bladeworks::symbolic::{MOTOR, to_layout};
use bladeworks::{Blade, Multivector, Scalar, table};
use volume_4::counting::{Counted, count};
use volume_4::timing;

/// An element of an algebra with numbers of the type `T`.
type M<A, T> = Multivector<A, T>;

/// Random elements with the blades of some grades.
fn elements<A: Algebra, T: Scalar>(
    random: &mut Random,
    grades: &[u32],
    number: impl Fn(f64) -> T,
) -> Vec<M<A, T>> {
    let chosen: Vec<Blade> = blades::<A>()
        .into_iter()
        .filter(|blade| grades.contains(&blade.grade()))
        .collect();
    let mut element = || {
        let terms = chosen
            .iter()
            .map(|&b| (b, number(random.between(-0.6, 0.6))));
        terms.collect()
    };
    (0..1000).map(|_| element()).collect()
}

/// What the four tasks work on, a thousand of each.
struct Inputs<T: Scalar> {
    motors: Vec<M<Pga3, T>>,
    points: Vec<M<Pga3, T>>,
    planes: Vec<M<Pga3, T>>,
    lines: Vec<M<Pga3, T>>,
    spheres: Vec<M<Cga3, T>>,
}

impl<T: Scalar> Inputs<T> {
    fn new(number: impl Fn(f64) -> T + Copy) -> Self {
        let mut random = Random::new(2);
        Self {
            motors: elements(&mut random, &[0, 2, 4], number),
            points: elements(&mut random, &[3], number),
            planes: elements(&mut random, &[1], number),
            lines: elements(&mut random, &[2], number),
            spheres: elements(&mut random, &[1], number),
        }
    }
}

// ANCHOR: tasks
/// A task with its name.
type Task<T> = (&'static str, fn(&Inputs<T>));

/// The four tasks, each of them a thousand times.
impl<T: Scalar> Inputs<T> {
    const TASKS: [Task<T>; 4] = [
        ("compose two motors", Self::compose),
        ("move a point", Self::move_points),
        ("meet a line in a plane", Self::meet),
        ("meet three spheres", Self::meet_spheres),
    ];

    fn compose(&self) {
        let pairs = self.motors.iter().zip(self.motors.iter().rev());
        finish(pairs.map(|(&a, &b)| a * b))
    }

    fn move_points(&self) {
        let motor = self.motors[0];
        let points = self.points.iter();
        finish(points.map(|&point| motor * point * motor.reverse()))
    }

    fn meet(&self) {
        let pairs = self.planes.iter().zip(&self.lines);
        finish(pairs.map(|(&plane, &line)| plane.wedge(line)))
    }

    fn meet_spheres(&self) {
        let triples = self.spheres.iter().zip(self.spheres.iter().cycle().skip(1));
        let triples = triples.zip(self.spheres.iter().rev());
        finish(triples.map(|((&a, &b), &c)| a.wedge(b).wedge(c)))
    }
}

/// Computes all results. The compiler must not drop them, although nobody reads them.
fn finish<R>(results: impl Iterator<Item = R>) {
    results.for_each(|result| {
        black_box(result);
    });
}
// ANCHOR_END: tasks

// ANCHOR: list
/// All pairs of blades of two motors whose product is not zero: the places of the two
/// factors and of the result, and the sign.
fn motor_pairs() -> Vec<(usize, usize, usize, f64)> {
    let even = || blades::<Pga3>().into_iter().filter(|b| b.grade() % 2 == 0);
    even()
        .flat_map(|a| even().map(move |b| (a, b)))
        .map(|(a, b)| (a, b, table::blade_product::<Pga3>(a, b)))
        .filter(|(_, _, (sign, _))| *sign != 0)
        .map(|(a, b, (sign, c))| (a.index(), b.index(), c.index(), f64::from(sign)))
        .collect()
}
// ANCHOR_END: list

fn main() {
    let counted = Inputs::new(Counted);
    println!("for one item              pairs of blades   multiplications");
    // ANCHOR: counts
    let pairs = [16 * 16, 2 * 16 * 16, 16 * 16, 2 * 32 * 32];
    for ((name, task), pairs) in Inputs::TASKS.into_iter().zip(pairs) {
        let ((), count) = count(|| task(&counted));
        println!("{name:25} {pairs:15} {:17}", count.multiplications / 1000);
    }
    // ANCHOR_END: counts
    println!(
        "\npairs of blades in the product of two motors: {}",
        motor_pairs().len()
    );

    if timing::wanted() {
        times();
    }
}

fn times() {
    let inputs = Inputs::new(|x| x);
    eprintln!("\nthe engine, for one item");
    for (name, task) in Inputs::TASKS {
        eprintln!(
            "{name:25} {}",
            timing::measure(1000, || task(black_box(&inputs)))
        );
    }

    // ANCHOR: steps
    // The product of two motors, with less and less to decide.
    let motors: Vec<[f64; 16]> = inputs
        .motors
        .iter()
        .map(|m| std::array::from_fn(|i| m[Blade::from_bits(i as u32)]))
        .collect();
    let signs: [[f64; 16]; 16] = std::array::from_fn(|a| {
        std::array::from_fn(|b| {
            let [a, b] = [a, b].map(|bits| Blade::from_bits(bits as u32));
            f64::from(algebra::blade_product::<Pga3>(a, b).0)
        })
    });
    let all_pairs = |x: &[f64; 16], y: &[f64; 16]| {
        let mut sum = [0.0; 16];
        for (a, (x, signs)) in x.iter().zip(&signs).enumerate() {
            for (b, (y, sign)) in y.iter().zip(signs).enumerate() {
                sum[a ^ b] += sign * x * y;
            }
        }
        sum
    };
    let list = motor_pairs();
    let listed = |x: &[f64; 16], y: &[f64; 16]| {
        let mut sum = [0.0; 16];
        for &(a, b, c, sign) in &list {
            sum[c] += sign * x[a] * y[b];
        }
        sum
    };
    // ANCHOR_END: steps
    // Both must find the same. A test of the library compares `compose` with the
    // engine.
    let differences = motors.iter().zip(motors.iter().rev()).flat_map(|(x, y)| {
        let results = all_pairs(x, y).into_iter().zip(listed(x, y));
        results.map(|(a, b)| (a - b).abs())
    });
    let largest = differences.fold(0.0, f64::max);
    eprintln!("\nlargest difference between the two loops: {largest:.0e}");
    let short: Vec<[f64; 8]> = inputs
        .motors
        .iter()
        .map(|m| {
            let numbers = to_layout(*m, MOTOR);
            std::array::from_fn(|i| numbers[i])
        })
        .collect();

    fn run<const N: usize>(
        motors: &[[f64; N]],
        product: impl Fn(&[f64; N], &[f64; N]) -> [f64; N],
    ) {
        let pairs = motors.iter().zip(motors.iter().rev());
        finish(pairs.map(|(a, b)| product(a, b)));
    }
    eprintln!("\nthe product of two motors");
    let line = |name: &str, time| eprintln!("{name:25} {time}");
    line(
        "all 256 pairs, no test",
        timing::measure(1000, || run(&motors, all_pairs)),
    );
    line(
        "a list of 48 pairs",
        timing::measure(1000, || run(&motors, listed)),
    );
    line(
        "48 products, written out",
        timing::measure(1000, || run(&short, compose)),
    );
}
