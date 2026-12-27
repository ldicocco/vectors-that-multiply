// harness: run
//! Twists in a long row of pendulums: how they move, and what happens when they meet.
//!
//! Run with: `cargo run --example ch18_soliton`

use bladeworks::mechanics::{Many, Motion};
use std::f64::consts::{PI, TAU};

/// The number of pendulums, and their distance.
const PENDULUMS: usize = 1000;
const DX: f64 = 0.1;

type Angles = Many<f64, PENDULUMS>;
type Row = Motion<Angles>;

/// The place of a pendulum. The middle of the row is zero.
fn place(k: usize) -> f64 {
    (k as f64 - (PENDULUMS - 1) as f64 / 2.0) * DX
}

// ANCHOR: force
/// The acceleration of every pendulum: the twist of its neighbors, and its weight.
fn force(u: Angles) -> Angles {
    let last = PENDULUMS - 1;
    Many(std::array::from_fn(|k| {
        // The two ends of the row are free: there is no neighbor who pulls.
        let twist = u.0[k.saturating_sub(1)] - 2.0 * u.0[k] + u.0[(k + 1).min(last)];
        twist / (DX * DX) - u.0[k].sin()
    }))
}
// ANCHOR_END: force

// ANCHOR: twist
/// One full turn, which starts at a place and moves with a speed.
fn twist(start: f64, speed: f64) -> Row {
    let factor = 1.0 / (1.0 - speed * speed).sqrt();
    let steepness = |k| factor * (place(k) - start);
    Row {
        position: Many(std::array::from_fn(|k| 4.0 * steepness(k).exp().atan())),
        velocity: Many(std::array::from_fn(|k| {
            -2.0 * factor * speed / steepness(k).cosh()
        })),
    }
}
// ANCHOR_END: twist

// ANCHOR: find
/// The place where the row reaches an angle, between two pendulums.
fn find(row: &Row, angle: f64) -> Option<f64> {
    let u = &row.position.0;
    let k = u.iter().position(|&x| x > angle)?.checked_sub(1)?;
    Some(place(k) + DX * (angle - u[k]) / (u[k + 1] - u[k]))
}
// ANCHOR_END: find

fn later(row: Row, time: f64) -> Row {
    let dt = DX / 2.0;
    let steps = (time / dt).round() as u32;
    (0..steps).fold(row, |row, _| row.leapfrog(dt, force))
}

fn main() -> Result<(), &'static str> {
    let lost = "the twist has left the row";
    // ANCHOR: alone
    println!("speed   way in 30   30 × speed   width   times γ");
    for speed in [0.0, 0.3, 0.6, 0.9] {
        let start = twist(-15.0, speed);
        let end = later(start, 30.0);
        let [from, to] = [&start, &end].map(|row| find(row, PI).ok_or(lost));
        let way = (to? - from?).abs();
        let ends = [find(&end, PI / 2.0), find(&end, 3.0 * PI / 2.0)];
        let [Some(from), Some(to)] = ends else {
            return Err(lost);
        };
        let (width, factor) = (to - from, 1.0 / (1.0 - speed * speed).sqrt());
        println!(
            "{speed:5}   {way:9.2}   {:10.2}   {width:5.3}   {:7.3}",
            30.0 * speed,
            width * factor
        );
    }
    // ANCHOR_END: alone

    // ANCHOR: meeting
    // The angles of both twists are added: the row has two full turns.
    let mut row = twist(-15.0, 0.6) + twist(15.0, -0.6);
    println!("\ntime   first turn   second turn   alone, to the right   turns");
    for time in (0..=50).step_by(10) {
        let [a, b] = [find(&row, PI), find(&row, 3.0 * PI)].map(|x| x.ok_or(lost));
        let turns = (row.position.0[PENDULUMS - 1] - row.position.0[0]) / TAU;
        let alone = -15.0 + 0.6 * f64::from(time);
        println!(
            "{time:4}   {:10.2}   {:11.2}   {alone:19.2}   {turns:5.2}",
            a?, b?
        );
        row = later(row, 10.0);
    }
    // ANCHOR_END: meeting
    Ok(())
}
