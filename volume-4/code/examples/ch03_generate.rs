// harness: run
//! What the generator found out about the products, and the four tasks of Chapter 1
//! again.
//!
//! Run with: `cargo run --example ch03_generate`, and for the times with
//! `cargo run --release --example ch03_generate times`

use std::hint::black_box;

use bladeworks::algebra::{Cga3, Pga3};
use bladeworks::random::Random;
use bladeworks::rigid::{Line, Meet, Motor, Plane, Point};
use bladeworks::space::{Rotor3, Vector3};
use bladeworks::symbolic::{self, POINT, Polynomial, SPHERE, from_layout};
use bladeworks::{Multivector, generated};
use volume_4::counting::{Counted, count};
use volume_4::timing;

fn main() {
    // ANCHOR: formulas
    // The first number of the moved point, and what is multiplied with the old one.
    let raw = &symbolic::sandwich(POINT)[0];
    let unit = &symbolic::unit_sandwich(POINT)[0];
    println!("x' for any motor:   {} terms", raw.len());
    println!("x' for length 1:    {} terms", unit.len());
    println!("{unit}");
    // ANCHOR_END: formulas

    println!("\nfunction              terms");
    for function in symbolic::products() {
        let terms: usize = function.results.iter().map(|p| p.len()).sum();
        println!("{:20} {terms:6}", function.name);
    }

    // ANCHOR: costs
    // Two for every term, but one for those with the weight x3 of the point, which is
    // 1.
    let nothing = Polynomial::default();
    let expanded = |formula: &Polynomial| {
        formula.len() + formula.replace(&[('x', 3)], &nothing).len()
    };
    let expanded: usize = symbolic::sandwich(POINT)[..3].iter().map(expanded).sum();
    let mut random = Random::new(4);
    let mut number = || Counted(random.between(-1.0, 1.0));
    let motor: [Counted; 8] = std::array::from_fn(|_| number());
    let [x, y, z]: [Counted; 3] = std::array::from_fn(|_| number());
    let (rows, matrix) = count(|| generated::point_matrix(&motor));
    // The last row belongs to the weight, which does not change.
    let [rows @ .., _] = rows;
    let (_, point) = count(|| rows.map(|[a, b, c, d]| a * x + b * y + c * z + d));
    println!("\nmultiplications to move a point of weight 1 with a motor");
    println!("all terms written out         {expanded:4}");
    println!("the matrix                    {:4}", matrix.multiplications);
    println!("each point after that         {:4}", point.multiplications);
    // ANCHOR_END: costs

    if timing::wanted() {
        times();
    }
}

/// Computes all results. The compiler must not drop them, although nobody reads them.
fn finish<R>(results: impl Iterator<Item = R>) {
    results.for_each(|result| {
        black_box(result);
    });
}

fn times() {
    let mut random = Random::new(5);
    let motors: Vec<Motor> = (0..1000)
        .map(|_| {
            let rotor = Rotor3::exp(random.vector3().plane() * 0.3);
            Motor::from_parts(rotor, random.vector3())
        })
        .collect();
    let points: Vec<Point> = (0..1000).map(|_| random.vector3().into()).collect();
    let planes: Vec<Plane> = (0..1000)
        .map(|_| Plane::new(random.vector3(), random.between(-5.0, 5.0)))
        .collect();
    let lines: Vec<Line> = (0..1000)
        .map(|_| Line::through(random.vector3(), random.vector3()))
        .collect();
    let spheres: Vec<[f64; 5]> = (0..1000)
        .map(|_| std::array::from_fn(|_| random.between(-1.0, 1.0)))
        .collect();
    let numbers: Vec<[f64; 8]> = motors.iter().map(|m| m.coefficients()).collect();
    let flat = |point: &Point| {
        let Vector3 { x, y, z } = point.vector;
        [x, y, z, point.weight]
    };
    let flat_points: Vec<[f64; 4]> = points.iter().map(flat).collect();
    let flat_planes: Vec<[f64; 4]> = planes
        .iter()
        .map(|p| [p.normal.x, p.normal.y, p.normal.z, p.offset])
        .collect();
    let flat_lines: Vec<[f64; 6]> = lines
        .iter()
        .map(|l| {
            let ([a, b, c], [d, e, f]) = (l.direction.into(), l.moment.into());
            [a, b, c, d, e, f]
        })
        .collect();

    let show = |name: &str, time| eprintln!("{name:36} {time}");
    let motor = motors[0];
    show(
        "compose two motors, typed",
        timing::measure(1000, || {
            finish(motors.iter().zip(motors.iter().rev()).map(|(&a, &b)| a * b));
        }),
    );
    show(
        "compose two motors, generated",
        timing::measure(1000, || {
            let pairs = numbers.iter().zip(numbers.iter().rev());
            finish(pairs.map(|(a, b)| generated::compose(a, b)));
        }),
    );
    show(
        "move a point, typed",
        timing::measure(1000, || {
            let motor = black_box(motor);
            finish(points.iter().map(|&p| motor.apply(p)));
        }),
    );
    show(
        "move a point, typed, a motor for each",
        timing::measure(1000, || {
            finish(motors.iter().zip(&points).map(|(&m, &p)| m.apply(p)));
        }),
    );
    show(
        "move a point, one matrix for all",
        timing::measure(1000, || {
            let rows = generated::point_matrix(&black_box(motor).coefficients());
            finish(flat_points.iter().map(|p| {
                let [x, y, z, w] = *p;
                rows.map(|[a, b, c, d]| a * x + b * y + c * z + d * w)
            }));
        }),
    );
    show(
        "move a point, a matrix for each",
        timing::measure(1000, || {
            finish(numbers.iter().zip(&flat_points).map(|(motor, p)| {
                let [x, y, z, w] = *p;
                generated::point_matrix(motor)
                    .map(|[a, b, c, d]| a * x + b * y + c * z + d * w)
            }));
        }),
    );
    show(
        "meet a line in a plane, typed",
        timing::measure(1000, || {
            finish(
                planes
                    .iter()
                    .zip(&lines)
                    .map(|(&plane, &line)| plane.meet(line)),
            );
        }),
    );
    show(
        "meet a line in a plane, generated",
        timing::measure(1000, || {
            let pairs = flat_planes.iter().zip(&flat_lines);
            finish(pairs.map(|(plane, line)| generated::meet_plane_line(plane, line)));
        }),
    );
    let triples = || {
        let pairs = spheres.iter().zip(spheres.iter().cycle().skip(1));
        pairs.zip(spheres.iter().rev())
    };
    show(
        "meet three spheres, generated",
        timing::measure(1000, || {
            finish(triples().map(|((a, b), c)| {
                generated::meet_circle_sphere(&generated::meet_spheres(a, b), c)
            }));
        }),
    );
    // The engine, for comparison, with the same input.
    let engine: Vec<Multivector<Cga3>> =
        spheres.iter().map(|s| from_layout(s, SPHERE)).collect();
    show(
        "meet three spheres, engine",
        timing::measure(1000, || {
            let pairs = engine.iter().zip(engine.iter().cycle().skip(1));
            let triples = pairs.zip(engine.iter().rev());
            finish(triples.map(|((a, b), c)| a.wedge(*b).wedge(*c)));
        }),
    );
    let slow: Vec<Multivector<Pga3>> = numbers
        .iter()
        .map(|m| from_layout(m, symbolic::MOTOR))
        .collect();
    show(
        "compose two motors, engine",
        timing::measure(1000, || {
            finish(slow.iter().zip(slow.iter().rev()).map(|(&a, &b)| a * b));
        }),
    );
}
