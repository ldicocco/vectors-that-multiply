// harness: run
//! Four ways downhill to the best rotor.
//!
//! Run with: `cargo run --example ch12_descent`

use std::array;

use bladeworks::algebra::G3;
use bladeworks::dual::{Dual, partials};
use bladeworks::fit::best_rotor;
use bladeworks::least_squares::LeastSquares;
use bladeworks::random::Random;
use bladeworks::scalar::Real;
use bladeworks::space::{Bivector3, Even3, Rotor3, Vector3};
use bladeworks::{Blade, Multivector};

type Pairs = [[Vector3; 2]; 6];

// ANCHOR: error
/// The rotor `s + a e23 + b e31 + c e12`, for any type of numbers.
fn rotor<T: Real>([s, a, b, c]: [T; 4]) -> Multivector<G3, T> {
    let blades = [0b000, 0b110, 0b101, 0b011].map(Blade::from_bits);
    // The engine stores `e13`, not `e31`.
    blades.into_iter().zip([s, a, -b, c]).collect()
}

/// The sum of the squared errors of `y - R x R̃`.
fn error<T: Real>(r: Multivector<G3, T>, pairs: &Pairs) -> T {
    let vector = |v: Vector3| -> Multivector<G3, T> {
        let v: [f64; 3] = v.into();
        (0..).map(Blade::vector).zip(v.map(T::from)).collect()
    };
    pairs.iter().fold(T::ZERO, |sum, &[x, y]| {
        let rest = vector(y) - r * vector(x) * r.reverse();
        sum + rest.scalar_product(rest)
    })
}
// ANCHOR_END: error

/// The four coefficients of a rotor.
fn coefficients(rotor: Rotor3) -> [f64; 4] {
    let Even3 { scalar, bivector } = rotor.into();
    [scalar, bivector.yz, bivector.zx, bivector.xy]
}

// ANCHOR: gradient
/// The slopes of the error for small turns `e^(-η/2) R`, as a bivector.
fn gradient(r: Rotor3, pairs: &Pairs) -> Bivector3 {
    let r = coefficients(r);
    let slopes = partials(
        |[a, b, c]| {
            // For dual numbers, the exponential of a small bivector ends here.
            let half = Dual::constant(-0.5);
            let turn = rotor([Dual::constant(1.0), half * a, half * b, half * c]);
            error(turn * rotor(r.map(Dual::constant)), pairs)
        },
        [0.0; 3],
    );
    Vector3::from(slopes).plane()
}
// ANCHOR_END: gradient

// ANCHOR: ways
/// One step of each kind, with a certain rate.
fn scaled(q: [f64; 4], pairs: &Pairs, rate: f64) -> [f64; 4] {
    let slopes = partials(|q| error(rotor(q), pairs), q);
    let moved: [f64; 4] = array::from_fn(|i| q[i] - rate * slopes[i]);
    let length = moved.iter().map(|x| x * x).sum::<f64>().sqrt();
    moved.map(|x| x / length)
}

fn penalized(q: [f64; 4], pairs: &Pairs, rate: f64) -> [f64; 4] {
    let punished = |q: [Dual; 4]| {
        let excess = q.iter().fold(Dual::constant(-1.0), |sum, &x| sum + x * x);
        error(rotor(q), pairs) + Dual::constant(10.0) * excess * excess
    };
    let slopes = partials(punished, q);
    array::from_fn(|i| q[i] - rate * slopes[i])
}

fn turned(q: [f64; 4], pairs: &Pairs, rate: f64) -> [f64; 4] {
    let r = to_rotor(q);
    coefficients(Rotor3::exp(gradient(r, pairs) * -rate) * r)
}

fn gauss_newton(q: [f64; 4], pairs: &Pairs, _: f64) -> [f64; 4] {
    let r = to_rotor(q);
    let mut equations = LeastSquares::new(3);
    for &[x, y] in pairs {
        // A small turn with the axis η moves the rotated vector p by η × p.
        let p = r.rotate(x);
        let rest = y - p;
        equations.add(&[(1, p.z), (2, -p.y)], rest.x);
        equations.add(&[(2, p.x), (0, -p.z)], rest.y);
        equations.add(&[(0, p.y), (1, -p.x)], rest.z);
    }
    let step = equations
        .solve(0.0)
        .and_then(|s| <[f64; 3]>::try_from(s).ok());
    let turn = Vector3::from(step.unwrap_or_default()).plane();
    coefficients(Rotor3::exp(turn) * r)
}
// ANCHOR_END: ways

fn to_rotor([scalar, yz, zx, xy]: [f64; 4]) -> Rotor3 {
    let bivector = Bivector3::new(yz, zx, xy);
    Rotor3::normalize(Even3 { scalar, bivector }).unwrap_or(Rotor3::IDENTITY)
}

type Step = fn([f64; 4], &Pairs, f64) -> [f64; 4];

fn main() -> Result<(), &'static str> {
    let mut random = Random::new(120);
    let ways: [(&str, Step); 4] = [
        ("coefficients, scaled to 1", scaled),
        ("coefficients, with a penalty", penalized),
        ("small turns", turned),
        ("small turns, Gauss-Newton", gauss_newton),
    ];
    // ANCHOR: runs
    let problems: Vec<(Pairs, Rotor3)> = (0..20)
        .map(|_| {
            let turn = Rotor3::exp(random.vector3().plane() * 0.2);
            let pairs = array::from_fn(|_| {
                let x = random.normal3() * 0.6;
                [x, turn.rotate(x) + random.normal3() * 0.05]
            });
            Some((pairs, best_rotor(&pairs)?))
        })
        .collect::<Option<_>>()
        .ok_or("parallel vectors")?;
    println!("steps until the error is below 1e-6      best rate   mean   most");
    for (name, step) in ways {
        // The number of steps for each problem, with a rate that suits all of them.
        let count = |rate: f64, (pairs, best): &(Pairs, Rotor3)| {
            let mut q = [1.0, 0.0, 0.0, 0.0];
            (0..2000_u32).find(|_| {
                let rest = (to_rotor(q) * best.inverse()).log().area();
                q = step(q, pairs, rate);
                rest < 1e-6
            })
        };
        let attempts = (0..12).filter_map(|k| {
            let rate = 0.2 * 0.7_f64.powi(k);
            let counts: Option<Vec<u32>> = problems
                .iter()
                .map(|problem| count(rate, problem))
                .collect();
            Some((counts?, rate))
        });
        let fastest = attempts.min_by_key(|(counts, _)| counts.iter().sum::<u32>());
        let (counts, rate) = fastest.ok_or("no rate is good for all")?;
        let mean = f64::from(counts.iter().sum::<u32>()) / counts.len() as f64;
        let most = counts.iter().max().ok_or("no problems")?;
        // The method of Gauss and Newton finds the length of its steps itself.
        let rate = match name {
            "small turns, Gauss-Newton" => "-".into(),
            _ => format!("{rate:.3}"),
        };
        println!("{name:40} {rate:>9} {mean:6.1} {most:6}");
    }
    // ANCHOR_END: runs
    Ok(())
}
