// harness: run
//! A crate on a ramp: splitting gravity along and across the slope.
//!
//! Run with: `cargo run --example ch04_slope`

use bladeworks::plane::Vector2;

// ANCHOR: slope
/// The acceleration of a crate that slides down a ramp, with friction.
///
/// `ramp` points up along the ramp. `None` if it is zero.
fn acceleration(ramp: Vector2, friction: f64) -> Option<Vector2> {
    let gravity = Vector2::new(0.0, -9.81);
    let pull = gravity.along(ramp)?;
    let press = gravity.across(ramp)?;
    // Friction opposes the pull, and can at most cancel it.
    let strength = (friction * press.length()).min(pull.length());
    let against = -pull.normalized().unwrap_or_default();
    Some(pull + strength * against)
}
// ANCHOR_END: slope

fn main() {
    // ANCHOR: table
    println!("angle   frictionless   friction 0.3");
    for degrees in [0.0_f64, 10.0, 20.0, 30.0, 45.0] {
        let (sine, cosine) = degrees.to_radians().sin_cos();
        let ramp = Vector2::new(cosine, sine);
        let [free, rough] = [0.0, 0.3].map(|friction| {
            let vector = acceleration(ramp, friction).expect("a ramp has a direction");
            vector.length()
        });
        println!("{degrees:4}°   {free:5.2} m/s²     {rough:5.2} m/s²");
    }
    // ANCHOR_END: table
}
