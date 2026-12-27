// harness: run
//! Drifts: crossed fields, and a proton in the magnetic field of the Earth.
//!
//! Run with: `cargo run --example ch12_drift`

use bladeworks::Versor;
use bladeworks::fields::{Field, join};
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, Traveler, event, time_and_place};
use std::f64::consts::{FRAC_PI_4, TAU};
use std::iter::successors;

/// The radius of the Earth in light-seconds: lengths are measured in it, and times by
/// the light that crosses it.
const EARTH: f64 = 6.371e6 / 299_792_458.0;

// ANCHOR: dipole
/// The magnetic field of the Earth, a dipole, in units of `q/m` for a proton.
///
/// Places are given in radii of the Earth, with `e3` pointing north.
fn earth(place: Vector3) -> Field {
    // 31.2 microtesla at the equator; 9.579e7 is the charge of a proton per kilogram.
    let strength = 3.12e-5 * 9.579e7 * EARTH;
    let r = place.length();
    let south = -Vector3::E3 * strength;
    let field = (place * (3.0 * place.dot(south) / (r * r)) - south) / r.powi(3);
    join(Vector3::default(), field)
}
// ANCHOR_END: dipole

fn main() {
    // ANCHOR: crossed
    let field = join(Vector3::E2 * 0.1, Vector3::E3);
    println!("start velocity   average   largest distance from the straight line");
    for speed in [0.0, 0.05, 0.1, 0.3] {
        let start = Traveler {
            place: event(0.0, Vector3::default()),
            frame: Versor::boost(Vector3::E1 * f64::atanh(speed)),
        };
        // A hundred turns.
        let path =
            successors(Some(start), |ion| Some(ion.step(0.05, |_| field.into())));
        let path = path.take(12_566).map(|ion| time_and_place(ion.place));
        let (average, away) = path.fold((0.0, 0.0_f64), |(_, away), (time, place)| {
            (place.x / time, away.max(place.y.abs()))
        });
        println!("{speed:14.2}   {average:7.2}   {away:19.3}");
    }
    // ANCHOR_END: crossed

    // ANCHOR: belt
    // A proton with a kinetic energy of 10 MeV, 2.5 radii from the center of the Earth.
    let gamma: f64 = 1.0 + 10.0 / 938.272;
    let direction = Vector3::E2 * FRAC_PI_4.sin() + Vector3::E3 * FRAC_PI_4.cos();
    let mut proton = Traveler {
        place: event(0.0, Vector3::E1 * 2.5),
        frame: Versor::boost(direction * gamma.acosh()),
    };
    let rate = |x: Spacetime| Spacetime::from(earth(time_and_place(x).1));
    let (mut crossings, mut north, mut east) = (0, 0.0_f64, 0.0_f64);
    while east.abs() < TAU {
        let (_, before) = time_and_place(proton.place);
        proton = proton.step(0.05, rate);
        let (_, place) = time_and_place(proton.place);
        // The proton crosses the plane of the equator when `z` changes its sign.
        crossings += u32::from(before.z * place.z < 0.0);
        north = north.max((place.z / place.length()).asin());
        // The small turn around the axis, from the product of the two places.
        east += before
            .wedge(place)
            .xy
            .atan2(before.dot(place) - before.z * place.z);
    }
    // ANCHOR_END: belt

    // ANCHOR: report
    let (time, _) = time_and_place(proton.place);
    let (energy, _) = time_and_place(proton.frame.velocity());
    let seconds = time * EARTH;
    println!("\nturns back at {:.1}° north", north.to_degrees());
    println!(
        "from pole to pole and back in {:.1} s",
        2.0 * seconds / f64::from(crossings)
    );
    let side = if east > 0.0 { "east" } else { "west" };
    println!("around the Earth toward the {side} in {seconds:.0} s");
    println!(
        "relative change of the energy below 10⁻⁹: {}",
        (energy / gamma - 1.0).abs() < 1e-9
    );
    // ANCHOR_END: report
}
