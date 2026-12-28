// harness: run
//! Where is the vehicle? Beacons in a hall, and satellites with a clock that is wrong.
//!
//! Run with: `cargo run --example ch11_beacons`, and with the argument `times` to measure how
//! long it takes to meet three spheres.

use std::f64::consts::TAU;
use std::hint::black_box;

use bladeworks::Multivector;
use bladeworks::algebra::Cga3;
use bladeworks::least_squares::LeastSquares;
use bladeworks::random::Random;
use bladeworks::round::{Ball, first_guess, locate};
use bladeworks::space::Vector3;
use volume_4::timing;

const NONE: &str = "the distances do not determine the place";

// ANCHOR: clock
/// The place of a receiver whose clock is wrong, and its error, times the speed of light.
/// Every satellite has a place, and a distance that contains this error.
fn receiver(satellites: &[(Vector3, f64)]) -> Option<(Vector3, f64)> {
    let mut equations = LeastSquares::new(5);
    for &(c, distance) in satellites {
        // c · x - ρ b - ½ (x² - b²) = ½ (c² - ρ²)
        let terms = [(0, c.x), (1, c.y), (2, c.z), (3, -distance), (4, -1.0)];
        let square = c.length_squared() - distance * distance;
        equations.add(&terms, 0.5 * square);
    }
    let [x, y, z, b, _] = equations.solve(0.0)?.try_into().ok()?;
    let (mut place, mut error) = (Vector3::new(x, y, z), b);
    // The same equations as in `locate`, with one more unknown.
    for _ in 0..10 {
        let mut equations = LeastSquares::new(4);
        for &(c, distance) in satellites {
            let way = place - c;
            let d = way.normalized()?;
            let terms = [(0, d.x), (1, d.y), (2, d.z), (3, 1.0)];
            equations.add(&terms, distance - error - way.length());
        }
        let [x, y, z, b] = equations.solve(0.0)?.try_into().ok()?;
        place += Vector3::new(x, y, z);
        error += b;
    }
    Some((place, error))
}
// ANCHOR_END: clock

/// One measurement in the hall, with what is known about its error.
struct Attempt {
    /// The square of the distance of the first guess from the truth.
    guess: Option<f64>,
    error: Vector3,
    variances: [f64; 3],
}

// ANCHOR: attempt
impl Attempt {
    /// The vehicle is somewhere, and every distance has an error of 2 cm.
    fn new(random: &mut Random, places: &[Vector3]) -> Option<Self> {
        let (x, y) = (random.between(1.0, 39.0), random.between(1.0, 19.0));
        let vehicle = Vector3::new(x, y, 1.5);
        let beacons: Vec<Ball> = places
            .iter()
            .map(|&center| Ball {
                center,
                radius: (center - vehicle).length() + 0.02 * random.normal(),
            })
            .collect();
        // Without a guess, start in the middle of the hall, on the floor.
        let guess = first_guess(&beacons);
        let middle = Vector3::new(20.0, 10.0, 0.0);
        let found = locate(&beacons, guess.unwrap_or(middle))?;
        // The equations of `locate` know how good their solution is.
        let mut equations = LeastSquares::new(3);
        for &center in places {
            // An error of 1 is one of 2 cm.
            let d = (vehicle - center).normalized()? / 0.02;
            equations.add(&[(0, d.x), (1, d.y), (2, d.z)], 0.0);
        }
        Some(Self {
            guess: guess.map(|guess| (guess - vehicle).length_squared()),
            error: found - vehicle,
            variances: equations.variances()?.try_into().ok()?,
        })
    }
}
// ANCHOR_END: attempt

fn main() -> Result<(), &'static str> {
    let mut random = Random::new(11);
    // ANCHOR: layouts
    // A hall of 40 m by 20 m. The beacons measure with an error of 2 cm.
    let p = Vector3::new;
    let layouts: [(&str, Vec<Vector3>); 4] = [
        ("8 on the walls", {
            let xy = [(0.0, 0.0), (20.0, 0.0), (40.0, 0.0), (40.0, 10.0)];
            let sides = xy.into_iter().zip([1.0, 6.0, 3.0, 6.0]);
            let sides = sides.map(|((x, y), z)| [p(x, y, z), p(40.0 - x, 20.0 - y, z)]);
            sides.flatten().collect()
        }),
        ("8 at the same height", {
            let xy = [(5.0, 0.0), (20.0, 0.0), (35.0, 0.0), (40.0, 10.0)];
            let sides = xy.map(|(x, y)| [p(x, y, 6.0), p(40.0 - x, 20.0 - y, 6.0)]);
            sides.into_iter().flatten().collect()
        }),
        ("4 on the walls", {
            vec![
                p(0.0, 0.0, 1.0),
                p(40.0, 0.0, 6.0),
                p(40.0, 20.0, 1.0),
                p(0.0, 20.0, 6.0),
            ]
        }),
        ("4 in a corner", {
            vec![
                p(0.0, 0.0, 1.0),
                p(3.0, 0.0, 6.0),
                p(0.0, 3.0, 6.0),
                p(3.0, 3.0, 2.0),
            ]
        }),
    ];
    println!("error in cm            guess   level  height   predicted: level  height");
    for (name, places) in &layouts {
        let attempts: Vec<Attempt> = (0..1000)
            .map(|_| Attempt::new(&mut random, places).ok_or(NONE))
            .collect::<Result<_, _>>()?;
        // The square root of the mean of the squares, in centimeters.
        let typical = |square: fn(&Attempt) -> f64| {
            let sum: f64 = attempts.iter().map(square).sum();
            100.0 * (sum / attempts.len() as f64).sqrt()
        };
        // Beacons in a plane leave the linear equations open.
        let guesses: Option<Vec<f64>> = attempts.iter().map(|a| a.guess).collect();
        let guess = guesses.map_or("none".into(), |squares| {
            let sum: f64 = squares.iter().sum();
            format!("{:.1}", 100.0 * (sum / squares.len() as f64).sqrt())
        });
        println!(
            "{name:20} {guess:>7} {:7.1} {:7.1} {:18.1} {:7.1}",
            typical(|a| a.error.x.powi(2) + a.error.y.powi(2)),
            typical(|a| a.error.z.powi(2)),
            typical(|a| a.variances[0] + a.variances[1]),
            typical(|a| a.variances[2]),
        );
    }
    // ANCHOR_END: layouts

    // ANCHOR: satellites
    // Eight satellites above the horizon, and a clock that is wrong by a millisecond.
    let place = p(4.0e6, 1.0e6, 4.8e6);
    let clock = 299_792.458;
    let up = place.normalized().ok_or(NONE)?;
    let east = Vector3::E3.cross(up).normalized().ok_or(NONE)?;
    let north = up.cross(east);
    let heights = [0.3, 0.6, 1.0, 1.4, 0.3, 0.6, 1.0, 1.4_f64];
    let sky = (0_u8..).zip(heights).map(|(i, above)| {
        let around = TAU * f64::from(i) / 5.0;
        let (sin, cos) = above.sin_cos();
        (east * around.cos() + north * around.sin()) * cos + up * sin
    });
    let satellites: Vec<(Vector3, f64)> = sky
        .map(|direction| {
            // The orbits have a radius of 26,560 km.
            let along = place.dot(direction);
            let square = 2.656e7 * 2.656e7 - place.length_squared();
            let distance = (along * along + square).sqrt() - along;
            let c = place + direction * distance;
            (c, distance + clock + random.normal())
        })
        .collect();
    let (found, error) = receiver(&satellites).ok_or(NONE)?;
    println!(
        "\nreceiver: {:.1} m away from the truth",
        (found - place).length()
    );
    println!(
        "clock: {:.2} ns away from the truth",
        (error - clock).abs() / 0.299_792_458
    );
    // ANCHOR_END: satellites

    if timing::wanted() {
        times(&mut random);
    }
    Ok(())
}

/// Three spheres that meet, by the engine and with vectors.
fn times(random: &mut Random) {
    let balls: Vec<[Ball; 3]> = (0..1000)
        .map(|_| {
            [(0.0, 0.0), (4.0, 0.0), (0.0, 4.0)].map(|(x, y)| Ball {
                center: Vector3::new(x, y, 0.0) + random.vector3() * 0.05,
                radius: random.between(4.0, 5.0),
            })
        })
        .collect();
    let spheres: Vec<[Multivector<Cga3>; 3]> = balls
        .iter()
        .map(|three| three.map(Multivector::from))
        .collect();
    let engine = timing::measure(1000, || {
        for &[a, b, c] in black_box(&spheres) {
            black_box(a.wedge(b).wedge(c).points());
        }
    });
    let vectors = timing::measure(1000, || {
        for &three in black_box(&balls) {
            black_box(Ball::meet(three));
        }
    });
    eprintln!("three spheres, engine   {engine}");
    eprintln!("three spheres, vectors  {vectors}");
}
