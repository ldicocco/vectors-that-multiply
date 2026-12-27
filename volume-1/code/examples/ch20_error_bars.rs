// harness: run
//! How far can a result be off? Slopes answer that.
//!
//! Run with: `cargo run --example ch20_error_bars`

use std::f64::consts::PI;

use bladeworks::algebra::Cga3;
use bladeworks::dual::gradient;
use bladeworks::plane::Vector2;
use bladeworks::space::Vector3;
use bladeworks::{Dual, Multivector, Real};

// ANCHOR: report
/// A measured quantity: its value, and how far it may be off.
type Measured = (f64, f64);

/// Prints a result with the error that comes from each input, and from both together.
fn report(name: &str, f: impl Fn(Dual, Dual) -> Dual, a: Measured, b: Measured) {
    let value = f(a.0.into(), b.0.into()).value;
    let slopes = gradient(f, Vector2::new(a.0, b.0));
    let errors = Vector2::new(slopes.x * a.1, slopes.y * b.1);
    println!("{name} = {value:.3} ± {:.3}", errors.length());
    println!("    from the first input  {:+.3}", errors.x);
    println!("    from the second input {:+.3}", errors.y);
}
// ANCHOR_END: report

// ANCHOR: locate
/// The receiver of Chapter 19, from its distances to three transmitters.
fn locate<T: Real>(distances: [T; 3]) -> Option<[T; 3]> {
    let transmitters = [[0.0, 0.0, 1.0], [18.0, 3.0, 1.0], [6.0, 11.0, 5.0]];
    let meet = transmitters
        .iter()
        .zip(distances)
        .map(|(center, radius)| {
            Multivector::<Cga3, T>::sphere(center.map(T::from), radius)
        })
        .fold(Multivector::from(T::ONE), Multivector::wedge);
    meet.points().map(|[_, low]| low)
}
// ANCHOR_END: locate

fn main() -> Result<(), &'static str> {
    // ANCHOR: simple
    // The acceleration of free fall, from the length and the period of a pendulum.
    let gravity = |length: Dual, period: Dual| {
        Dual::from(4.0 * PI * PI) * length / (period * period)
    };
    report("g", gravity, (0.994, 0.001), (2.000, 0.005));

    // The focal length of a lens in mm, from the distances of object and image.
    let focal = |object: Dual, image: Dual| object * image / (object + image);
    report("f", focal, (300.0, 2.0), (150.0, 1.0));
    // ANCHOR_END: simple

    // ANCHOR: receiver
    println!("\none millimeter more in       moves the receiver by (mm)");
    let distances = [10.0, 13.0, 5.0];
    for (i, name) in ["first", "second", "third"].into_iter().enumerate() {
        let mut inputs = distances.map(Dual::constant);
        inputs[i] = Dual::variable(distances[i]);
        let place = locate(inputs).ok_or("the spheres do not meet")?;
        let slope = Vector3::from(place.map(|x| x.slope));
        println!("the {name:<6} distance    {slope:.3}");
    }
    // ANCHOR_END: receiver
    Ok(())
}
