// harness: run
//! The squares of the sixteen blades, pairs of events, and clocks on journeys.
//!
//! Run with: `cargo run --example ch08_events`

use bladeworks::algebra::{Sta, blade_name, blades};
use bladeworks::random::Random;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Separation, Spacetime, clock_time, event};

/// The speed of light in kilometers per millisecond.
const LIGHT: f64 = 299.792_458;

fn main() {
    // ANCHOR: squares
    for grade in 1..=4 {
        let squares = blades::<Sta>()
            .into_iter()
            .filter(|blade| blade.grade() == grade)
            .map(|blade| {
                let unit = Spacetime::term(blade, 1.0);
                format!(
                    "({})² = {:2}",
                    blade_name::<Sta>(blade),
                    (unit * unit).scalar()
                )
            })
            .collect::<Vec<_>>();
        println!("{}", squares.join("   "));
    }
    // ANCHOR_END: squares

    // ANCHOR: pairs
    // The time in milliseconds and the distance in kilometers.
    let pairs = [
        ("two beats of a heart", 1000.0, 0.0),
        ("take-off and landing", 28_800_000.0, 6_200.0),
        ("a laser hits the Moon", 384_400.0 / LIGHT, 384_400.0),
        ("two ends of an accelerator", 0.001, 3.0),
    ];
    println!("\nevents                         time (ms)  light needs");
    for (name, time, distance) in pairs {
        let light_time = distance / LIGHT;
        print!("{name:27} {time:12.3}   {light_time:10.3}   ");
        match Separation::of(event(time, Vector3::E1 * light_time)) {
            Separation::Time(_) => println!("a clock"),
            Separation::Light => println!("only light"),
            Separation::Space(gap) => println!("nothing, {:.3} km", gap * LIGHT),
        }
    }
    // ANCHOR_END: pairs

    // ANCHOR: twins
    let [start, end] = [0.0, 10.0].map(|t| event(t, Vector3::default()));
    println!("\nspeed    ten years at home, for the traveler");
    for speed in [0.1, 0.5, 0.8, 0.99, 0.999] {
        let turn = event(5.0, Vector3::E1 * (5.0 * speed));
        if let Some(years) = clock_time(&[start, turn, end]) {
            println!("{speed:5.3}    {years:6.3}");
        }
    }
    // ANCHOR_END: twins

    // ANCHOR: detours
    let mut random = Random::new(8);
    let mut journey = || {
        // Nine stops at random places, one light-year around home.
        let stops = (1..10).map(|year| event(f64::from(year), random.vector3() * 0.05));
        let events: Vec<_> = [start].into_iter().chain(stops).chain([end]).collect();
        clock_time(&events)
    };
    let mut times: Vec<_> = (0..10_000).filter_map(|_| journey()).collect();
    times.sort_by(f64::total_cmp);
    if let [shortest, .., longest] = times[..] {
        println!("\n{} random journeys", times.len());
        println!("between {shortest:.2} and {longest:.2} years, none above 10");
    }
    // ANCHOR_END: detours
}
