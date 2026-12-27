// harness: run
//! A rocket that always accelerates, and a gyroscope on a circle.
//!
//! Run with: `cargo run --example ch10_rocket`

use bladeworks::Versor;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, Traveler, event, rapidity, time_and_place};
use std::f64::consts::TAU;
use std::iter::successors;

/// The acceleration of falling, in light-years per year per year.
const G: f64 = 1.0323;

// ANCHOR: phases
/// Travels with a constant engine for some years of the ship's clock.
fn fly(ship: Traveler, years: f64, felt: Vector3) -> Traveler {
    let steps = 1000;
    let time = years / f64::from(steps);
    (0..steps).fold(ship, |ship, _| ship.accelerate(time, felt))
}
// ANCHOR_END: phases

fn main() {
    // ANCHOR: trip
    let home = Traveler {
        place: event(0.0, Vector3::default()),
        frame: Versor::identity(),
    };
    // Half of the way to Proxima Centauri, by the clock of the ship.
    let quarter = (1.0 + G * 4.25 / 2.0).acosh() / G;
    let phases = [
        ("speeding up", Vector3::E1),
        ("braking", -Vector3::E1),
        ("speeding up", -Vector3::E1),
        ("braking", Vector3::E1),
    ];
    println!("phase          ship   Earth   light-years    speed");
    let mut ship = home;
    for (i, (name, direction)) in (1..).zip(phases) {
        ship = fly(ship, quarter, direction * G);
        let (time, place) = time_and_place(ship.place);
        // Without the rounding, the last distance could be "-0.000".
        let distance = (place.x * 1e3).round() / 1e3 + 0.0;
        let speed = rapidity(ship.frame.velocity()).length().tanh();
        let clock = f64::from(i) * quarter;
        println!("{name:12} {clock:6.2}  {time:6.2}   {distance:11.3}   {speed:6.3}");
    }
    // ANCHOR_END: trip

    // ANCHOR: goals
    println!("\none way, with braking           light-years    ship        Earth");
    let goals = [
        ("Proxima Centauri", 4.25),
        ("the center of the Milky Way", 26_700.0),
        ("the Andromeda galaxy", 2_500_000.0),
    ];
    for (name, distance) in goals {
        let turn = (1.0 + G * distance / 2.0).acosh();
        let (ship, earth) = (2.0 * turn / G, 2.0 * turn.sinh() / G);
        println!("{name:28} {distance:14.2}  {ship:6.1}  {earth:11.1}");
    }
    // ANCHOR_END: goals

    // ANCHOR: horizon
    // Radio messages from the Earth to a ship that never brakes.
    let engine = Vector3::E1 * G;
    let flight = successors(Some(home), |ship| Some(ship.accelerate(0.001, engine)));
    let mut flight = (0..8000).map(|i| f64::from(i) * 0.001).zip(flight);
    println!("\nmessage sent after    arrives, by the clock of the ship");
    for sent in [0.5, 0.9, 0.96, 0.98] {
        // The message moves along `x = t - sent`. When has the ship crossed this line?
        let arrival = flight.find(|&(_, ship)| {
            let (time, place) = time_and_place(ship.place);
            time - place.x >= sent
        });
        match arrival {
            Some((clock, _)) => {
                println!("{sent:8.2} years         after {clock:.2} years")
            }
            None => println!("{sent:8.2} years         not within eight years"),
        }
    }
    // ANCHOR_END: horizon

    // ANCHOR: circle
    println!("\nspeed   turn of a gyroscope   360° (cosh α - 1)");
    for speed in [0.01, 0.1, 0.3, 0.6] {
        let alpha = f64::atanh(speed);
        let formula = 360.0 * (alpha.cosh() - 1.0);
        println!("{speed:5.2}   {:15.4}°   {formula:15.4}°", one_round(alpha));
    }
    // ANCHOR_END: circle
}

// ANCHOR: round
/// Carries a gyroscope once around a circle with the radius 1, from `e1` toward `e2`.
///
/// Returns the angle, in degrees, by which its axis has turned in the same direction.
fn one_round(alpha: f64) -> f64 {
    let start = Traveler {
        place: event(0.0, Vector3::E1),
        frame: Versor::boost(Vector3::E2 * alpha),
    };
    // `Ω = v̇ ∧ v`, the smallest turn that keeps the traveler on the circle.
    let rate = |x: Spacetime| {
        let (_, outward) = time_and_place(x);
        let forward = Vector3::E3.cross(outward);
        let velocity = event(alpha.cosh(), forward * alpha.sinh());
        let acceleration = event(0.0, outward * -alpha.sinh().powi(2));
        acceleration.wedge(velocity)
    };
    let steps = 20_000;
    let time = TAU / alpha.sinh() / f64::from(steps);
    let end = (0..steps).fold(start, |traveler, _| traveler.step(time, rate));
    let turn = end.frame.boost_and_turn().map(|(_, turn)| turn.log().xy);
    turn.unwrap_or_default().to_degrees()
}
// ANCHOR_END: round
