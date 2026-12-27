// harness: run
//! The sky for somebody who moves: colors and directions of the stars.
//!
//! Run with: `cargo run --example ch09_starry_sky`

use bladeworks::Versor;
use bladeworks::algebra::Sta;
use bladeworks::random::Random;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, event, time_and_place};

// ANCHOR: light
/// Light with this frequency that comes from the direction of a star.
fn light(frequency: f64, star: Vector3) -> Spacetime {
    event(frequency, star * -frequency)
}

/// The frequency of light, and the cosine of the angle between its star and `e3`, for
/// somebody who moves with the boost.
fn look(light: Spacetime, boost: Versor<Sta>) -> (f64, f64) {
    let own = boost.inverse().apply(light);
    let (frequency, along) = time_and_place(own);
    (frequency, -along.dot(Vector3::E3) / frequency)
}
// ANCHOR_END: light

fn main() {
    // ANCHOR: table
    println!("at rest     speed 0.5             speed 0.99");
    println!("  angle     angle  frequency      angle  frequency");
    for degrees in (0..=180).step_by(30) {
        let angle = f64::from(degrees).to_radians();
        let star = light(1.0, Vector3::E3 * angle.cos() + Vector3::E1 * angle.sin());
        print!("{degrees:6}°");
        for speed in [0.5_f64, 0.99] {
            let (frequency, cosine) =
                look(star, Versor::boost(Vector3::E3 * speed.atanh()));
            let angle = cosine.clamp(-1.0, 1.0).acos().to_degrees();
            print!("   {angle:6.1}°     {frequency:6.3}");
        }
        println!();
    }
    // ANCHOR_END: table

    // ANCHOR: count
    let mut random = Random::new(9);
    let stars: Vec<_> = std::iter::repeat_with(|| random.vector3())
        .filter(|x| x.length() < 10.0)
        .filter_map(Vector3::normalized)
        .map(|star| light(1.0, star))
        .take(10_000)
        .collect();
    println!("\nstars within 30° of the direction of the flight, of 10000");
    for speed in [0.0_f64, 0.5, 0.9, 0.99] {
        let boost = Versor::boost(Vector3::E3 * speed.atanh());
        let ahead = stars.iter().filter(|&&star| {
            let (_, cosine) = look(star, boost);
            cosine > 30_f64.to_radians().cos()
        });
        println!("speed {speed:4.2}: {:5}", ahead.count());
    }
    // ANCHOR_END: count

    // ANCHOR: earth
    // The Earth moves around the Sun with 29.8 km/s, at right angles to this star.
    let earth = Versor::boost(Vector3::E3 * (29.8 / 299_792.458));
    let (_, cosine) = look(light(1.0, Vector3::E1), earth);
    let seconds = cosine.asin().to_degrees() * 3600.0;
    println!("\nthe Earth's motion moves a star by {seconds:.1} arc seconds");
    // ANCHOR_END: earth
}
