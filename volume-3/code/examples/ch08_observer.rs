// harness: run
//! One muon and two observers, the clock of a satellite, and two copies of space.
//!
//! Run with: `cargo run --example ch08_observer`

use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, clock_time, event, observe, velocity};

/// The distance that light covers in a microsecond, in kilometers.
const LIGHT: f64 = 0.299_792_458;

/// The mean life of a muon, in microseconds.
const MUON_LIFE: f64 = 2.197;

/// Two decimals are enough to print.
fn rounded(x: Spacetime) -> Spacetime {
    x.map(|_, x| (x * 100.0).round() / 100.0)
}

fn main() {
    let earth = Spacetime::basis(0);

    // ANCHOR: muon
    // A muon is made 15 km above the ground and falls with 0.998 of the speed of light.
    let speed = 0.998;
    let height = 15.0 / LIGHT;
    let Some(muon) = velocity(Vector3::E3 * -speed) else {
        return;
    };
    let ground = |time| event(time, Vector3::E3 * -height);

    // When is the ground simultaneous with the origin? For the muon, `x · u` is zero.
    let offset = ground(0.0).scalar_product(muon) / earth.scalar_product(muon);
    let events = [
        ("the muon reaches the ground", ground(height / speed)),
        ("the ground at 0, on Earth", ground(0.0)),
        ("the ground at 0, for the muon", ground(-offset)),
    ];
    println!("                                     Earth              muon");
    println!("event                                µs      km        µs      km");
    for (name, x) in events {
        print!("{name:30}");
        for observer in [earth, muon] {
            let (time, place) = observe(x, observer);
            print!("  {:7.2} {:7.2} ", time + 0.0, place.norm() * LIGHT);
        }
        println!();
    }
    // ANCHOR_END: muon

    // ANCHOR: survivors
    let made = event(0.0, Vector3::default());
    let earth_time = height / speed;
    if let Some(own_time) = clock_time(&[made, ground(earth_time)]) {
        for (clock, time) in [("Earth", earth_time), ("the muon", own_time)] {
            let share = (-time / MUON_LIFE).exp();
            println!("still alive, by the clock of {clock}: {share:.1e}");
        }
    }
    // ANCHOR_END: survivors

    // ANCHOR: satellite
    // A navigation satellite moves with 3.874 km/s. One day, in microseconds:
    let day = 86_400.0 * 1e6;
    let distance = 3.874 * 86_400.0 / LIGHT;
    if let Some(shown) = clock_time(&[made, event(day, Vector3::E1 * distance)]) {
        println!("\na satellite's clock loses {:.1} µs per day", day - shown);
    }
    // ANCHOR_END: satellite

    // ANCHOR: copies
    println!("\nthe directions of space for Earth and for the muon");
    let [_, g1, g2, _] = [0, 1, 2, 3].map(Spacetime::basis);
    for (name, u) in [("Earth", earth), ("muon ", muon)] {
        // Both `γ1` and `γ2` are perpendicular to both velocities.
        let (e1, e2) = (g1 * u, g2 * u);
        let [e1, square, product] = [e1, e1 * e1, e1 * e2].map(rounded);
        println!("{name}   e1 = {e1}   e1 e1 = {square}   e1 e2 = {product}");
    }
    // ANCHOR_END: copies
}
