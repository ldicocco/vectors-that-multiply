// harness: run
//! Light behind a wall with two slits.
//!
//! Run with: `cargo run --example ch07_slits`

use bladeworks::Blade;
use bladeworks::grid::GridField;
use std::f64::consts::TAU;

type Plane = GridField<f64, 2>;

/// The electric field is perpendicular to the plane of the grid: one number per point.
const E: Blade = Blade::SCALAR;

const SIZE: [usize; 2] = [190, 240];
const DT: f64 = 0.7;
const WAVELENGTH: f64 = 12.0;
/// The metal wall stands here, and the middle of the slits is here.
const WALL: usize = 50;
const MIDDLE: usize = 120;

// ANCHOR: walls
/// What a step leaves of the field, for a wall that is open at some places.
fn walls(open: impl Fn(usize) -> bool) -> Plane {
    let all = [E, Blade::vector(0), Blade::vector(1)];
    Plane::from_fn(SIZE, all, |blade, [i, j]| {
        let to_edge = i.min(SIZE[0] - 1 - i).min(j).min(SIZE[1] - 1 - j) as f64;
        let depth = (1.0 - to_edge / 30.0).max(0.0);
        if blade == E && i == WALL && !open(j) {
            0.0
        } else {
            1.0 - 0.2 * depth * depth
        }
    })
}
// ANCHOR_END: walls

// ANCHOR: brightness
/// The brightness behind the wall, in some directions: the average of `E²`.
fn brightness(open: impl Fn(usize) -> bool, directions: &[f64]) -> Vec<f64> {
    let walls = walls(open);
    let lamp = Plane::from_fn(SIZE, [E], |_, [i, _]| if i == 35 { 1.0 } else { 0.0 });
    let places: Vec<[usize; 2]> = directions
        .iter()
        .map(|degrees| degrees.to_radians().sin_cos())
        .map(|(sin, cos)| {
            let (i, j) = (WALL as f64 + 100.0 * cos, MIDDLE as f64 + 100.0 * sin);
            [i.round() as usize, j.round() as usize]
        })
        .collect();
    let mut field = Plane::zero(SIZE);
    let mut sums = vec![0.0; places.len()];
    // Wait until the wave has filled the picture, then watch it for ten periods.
    let period = WAVELENGTH / DT;
    let (begin, end) = (450, 450 + (10.0 * period).round() as u32);
    for k in 0..end {
        field.leap(1, DT);
        field.leap(0, DT);
        field.add_scaled(&lamp, (TAU * f64::from(k) / period).sin() * DT);
        field = field.times(&walls);
        if k >= begin {
            for (sum, &place) in sums.iter_mut().zip(&places) {
                *sum += field.at(E, place).powi(2);
            }
        }
    }
    sums
}
// ANCHOR_END: brightness

fn main() {
    // ANCHOR: main
    // Two slits, 4 points wide, at a distance of two wavelengths.
    let lower = |j: usize| (MIDDLE - 14..MIDDLE - 10).contains(&j);
    let upper = |j: usize| (MIDDLE + 11..MIDDLE + 15).contains(&j);
    let directions = [0.0, 7.0, 14.5, 22.0, 30.0, 40.0, 48.6];
    let both = brightness(|j| lower(j) || upper(j), &directions);
    let one = brightness(lower, &directions);
    let other = brightness(upper, &directions);
    println!("direction   one slit   the other   both together");
    for (i, degrees) in directions.into_iter().enumerate() {
        let [a, b, c] = [&one, &other, &both].map(|list| list[i] / one[0]);
        println!("{degrees:8}°   {a:8.2}   {b:9.2}   {c:13.2}");
    }
    // ANCHOR_END: main
}
