// harness: run
//! Does the air rise? The divergence of the wind from five weather stations.
//!
//! Run with: `cargo run --example ch01_weather`

use bladeworks::algebra::G2;
use bladeworks::calculus::{value_at, vector_derivative};
use bladeworks::{Blade, Dual, Multivector};

type Plane = Multivector<G2, Dual>;

// ANCHOR: wind
/// The wind near the ground, in m/s, around a low-pressure area. Distances in km.
///
/// The air turns around the center and flows a little toward it. The speed is largest
/// 300 km from the center.
fn wind(x: Plane) -> Plane {
    let number = |x: f64| Dual::from(x);
    let turning = x * Plane::basis(0) * Plane::basis(1);
    let r2 = (x * x).scalar();
    let size = number(2.0 * 20.0 * 300.0) / (number(300.0 * 300.0) + r2);
    let west_wind = Plane::basis(0) * number(8.0);
    west_wind + (turning - x * number(0.25)) * size
}
// ANCHOR_END: wind

// ANCHOR: stations
/// The derivative of the wind, from four stations around a place.
fn from_stations(at: Multivector<G2>, distance: f64) -> Multivector<G2> {
    [0, 1]
        .map(Multivector::basis)
        .map(|e| {
            let ahead = value_at(wind, at + e * distance);
            let behind = value_at(wind, at - e * distance);
            e * (ahead - behind) / (2.0 * distance)
        })
        .into_iter()
        .sum()
}
// ANCHOR_END: stations

fn main() {
    // ANCHOR: report
    println!("                    exact                stations       air rises at");
    println!("   x     y    diverg.  rotation    diverg.  rotation   1 km height");
    for (x, y) in [(0.0, 0.0), (150.0, 100.0), (400.0, 0.0), (900.0, 300.0)] {
        let at = Multivector::basis(0) * x + Multivector::basis(1) * y;
        let (number, plane) = (Blade::SCALAR, Blade::from_bits(0b11));
        // From (m/s)/km to units of 0.00001 per second.
        let exact = vector_derivative(wind, at) * 100.0;
        let found = from_stations(at, 100.0) * 100.0;
        // What flows in below must leave upward. In cm/s, for a layer of 1 km.
        let lift = -found[number];
        println!(
            "{x:4}  {y:4}   {:7.2}   {:7.2}    {:7.2}   {:7.2}   {lift:6.1} cm/s",
            exact[number], exact[plane], found[number], found[plane]
        );
    }
    // ANCHOR_END: report
}
