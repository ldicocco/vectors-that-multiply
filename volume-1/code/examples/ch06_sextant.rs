// harness: run
//! The sextant: two mirrors turn a ray by twice the angle between them.
//!
//! Run with: `cargo run --example ch06_sextant`

use bladeworks::assert_close;
use bladeworks::plane::{Rotor2, Vector2};

/// The unit vector at an angle in degrees.
fn direction(degrees: f64) -> Vector2 {
    let (sine, cosine) = degrees.to_radians().sin_cos();
    Vector2::new(cosine, sine)
}

fn main() {
    // ANCHOR: sextant
    // Two mirrors whose normals are 30° apart.
    let (index_mirror, horizon_mirror) = (direction(100.0), direction(130.0));
    let sextant =
        Rotor2::from_mirrors(index_mirror, horizon_mirror).expect("unit normals");
    println!(
        "the pair turns light by {:.1}°",
        sextant.angle().to_degrees()
    );

    println!("ray in    ray out   turned by");
    for degrees in [-40.0, -10.0, 15.0] {
        let ray = direction(degrees);
        let out = ray
            .reflect(index_mirror)
            .and_then(|ray| ray.reflect(horizon_mirror))
            .expect("unit normals");
        assert_close!(out, sextant.rotate(ray));
        // The ratio of two vectors is the turn between them.
        let turned = (ray * out).angle();
        let out_degrees = out.y.atan2(out.x).to_degrees();
        println!(
            "{degrees:5.1}°   {out_degrees:6.1}°    {:.1}°",
            turned.to_degrees()
        );
    }
    // ANCHOR_END: sextant

    // ANCHOR: shake
    // A ship rolls: turn the whole instrument, and the reading stays the same.
    let roll = Rotor2::new(7.0_f64.to_radians());
    let rolled =
        Rotor2::from_mirrors(roll.rotate(index_mirror), roll.rotate(horizon_mirror))
            .expect("unit normals");
    println!("on a rolling ship: {:.1}°", rolled.angle().to_degrees());
    // ANCHOR_END: shake
}
