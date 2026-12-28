// harness: run
//! How is the drone tilted? A gyroscope with an offset, and two directions full of
//! noise.
//!
//! Run with: `cargo run --example ch12_attitude`

use bladeworks::adjust::{Guess, minimize};
use bladeworks::fit::best_rotor;
use bladeworks::least_squares::LeastSquares;
use bladeworks::random::Random;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

/// The time between two readings, in seconds.
const STEP: f64 = 0.1;
/// Down and north, in the frame of the earth. The magnetic field also points downward.
const DOWN: Vector3 = Vector3::new(0.0, 0.0, -1.0);
const FIELD: Vector3 = Vector3::new(0.0, 0.42, -0.91);
/// The errors: of a turn between two readings, and of a direction, in radians.
const GYRO: f64 = 0.001;
const DIRECTION: f64 = 0.05;

/// What the sensors say at one moment, in the frame of the drone.
#[derive(Clone, Copy)]
struct Reading {
    /// The rate of the turn until the next reading, in radians per second.
    rate: Bivector3,
    down: Vector3,
    field: Vector3,
}

// ANCHOR: track
/// The unknowns: the attitude at every moment, and the constant error of the gyroscope.
#[derive(Clone)]
struct Track<'a> {
    readings: &'a [Reading],
    attitudes: Vec<Rotor3>,
    offset: Bivector3,
}

/// Three equations for a vector, or for the axis of a bivector.
fn add(equations: &mut LeastSquares, rows: [Vec<(usize, f64)>; 3], value: Vector3) {
    let values: [f64; 3] = value.into();
    for (row, value) in rows.iter().zip(values) {
        equations.add(row, value);
    }
}

impl Guess for Track<'_> {
    fn equations(&self) -> Option<LeastSquares> {
        let count = self.attitudes.len();
        let mut equations = LeastSquares::new(3 * count + 3);
        for (k, (reading, attitude)) in
            self.readings.iter().zip(&self.attitudes).enumerate()
        {
            // A small turn η of the drone moves the directions that it sees by -η × v.
            for (seen, known) in [(reading.down, DOWN), (reading.field, FIELD)] {
                let v = attitude.inverse().rotate(known) / DIRECTION;
                let [x, y, z] = [3 * k, 3 * k + 1, 3 * k + 2];
                let rows = [
                    vec![(y, -v.z), (z, v.y)],
                    vec![(z, -v.x), (x, v.z)],
                    vec![(x, -v.y), (y, v.x)],
                ];
                add(&mut equations, rows, seen / DIRECTION - v);
            }
            // The turn between two attitudes, compared with the one of the gyroscope.
            let Some(next) = self.attitudes.get(k + 1) else {
                continue;
            };
            let turn = attitude.inverse() * *next;
            let felt = Rotor3::exp((reading.rate - self.offset) * STEP);
            let rest = (felt.inverse() * turn).log().dual() / GYRO;
            // The turn of the earlier attitude, seen from the later one.
            let back = turn.inverse().to_matrix();
            let rows = std::array::from_fn(|i| {
                let mut row = vec![(3 * k + 3 + i, 1.0 / GYRO)];
                row.extend((0..3).map(|j| (3 * k + j, -back[i][j] / GYRO)));
                row.push((3 * count + i, STEP / GYRO));
                row
            });
            add(&mut equations, rows, -rest);
        }
        Some(equations)
    }

    fn after(&self, step: &[f64]) -> Self {
        let mut turns = step
            .as_chunks()
            .0
            .iter()
            .map(|&x: &[f64; 3]| Vector3::from(x).plane());
        let attitudes = self.attitudes.iter().zip(&mut turns);
        let attitudes = attitudes.map(|(&r, turn)| r * Rotor3::exp(turn)).collect();
        Self {
            attitudes,
            offset: self.offset + turns.next().unwrap_or_default(),
            ..*self
        }
    }
}
// ANCHOR_END: track

fn main() -> Result<(), &'static str> {
    // ANCHOR: flight
    // Half a minute of flight, with a gyroscope that is wrong by half a degree per
    // second.
    let mut random = Random::new(5);
    let offset = Bivector3::new(0.006, -0.004, 0.005);
    let mut truth = vec![Rotor3::exp(Bivector3::new(0.2, 0.1, 0.5))];
    let mut readings = Vec::new();
    for k in 0..300 {
        let time = f64::from(k) * STEP;
        let attitude = truth[truth.len() - 1];
        let rate = Bivector3::new(time.sin(), 0.7 * (1.7 * time).cos(), 0.3) * 0.5;
        let mut see =
            |known| attitude.inverse().rotate(known) + random.normal3() * DIRECTION;
        let (down, field) = (see(DOWN), see(FIELD));
        let error = random.normal3().plane() * (GYRO / STEP);
        let rate_seen = rate + offset + error;
        readings.push(Reading {
            rate: rate_seen,
            down,
            field,
        });
        truth.push(attitude * Rotor3::exp(rate * STEP));
    }
    truth.pop();
    // ANCHOR_END: flight

    // ANCHOR: compare
    // First way: only the directions, each moment for itself.
    let alone: Vec<Rotor3> = readings
        .iter()
        .map(|r| best_rotor(&[[r.down, DOWN], [r.field, FIELD]]))
        .collect::<Option<_>>()
        .ok_or("two different directions")?;
    // Second way: start with the first attitude, and add up all turns.
    let turns = readings.iter().map(|r| Rotor3::exp(r.rate * STEP));
    let added: Vec<Rotor3> = turns
        .scan(truth[0], |attitude, turn| {
            let now = *attitude;
            *attitude = now * turn;
            Some(now)
        })
        .collect();
    // Third way: all at once.
    let start = Track {
        readings: &readings,
        attitudes: alone.clone(),
        offset: Bivector3::default(),
    };
    let (track, sums) = minimize(start).ok_or("no start")?;
    println!("error in degrees      typical   at the end");
    for (name, attitudes) in [
        ("directions only", &alone),
        ("gyroscope only", &added),
        ("everything", &track.attitudes),
    ] {
        let errors: Vec<f64> = attitudes
            .iter()
            .zip(&truth)
            .map(|(found, exact)| (exact.inverse() * *found).log().area().to_degrees())
            .collect();
        let mean = errors.iter().map(|e| e * e).sum::<f64>() / errors.len() as f64;
        let last = errors[errors.len() - 1];
        println!("{name:20} {:8.2} {last:12.2}", mean.sqrt());
    }
    let unknowns = 3 * track.attitudes.len() + 3;
    println!("\n{unknowns} unknowns, {} steps", sums.len() - 1);
    let rest = (track.offset - offset).area().to_degrees();
    println!("offset of the gyroscope: found, except for {rest:.3} degrees per second");
    // ANCHOR_END: compare
    Ok(())
}
