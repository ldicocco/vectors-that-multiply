// harness: run
//! Light that hits water: how much is reflected, and why sunglasses help.
//!
//! Run with: `cargo run --example ch06_fresnel`

use bladeworks::fields::{Field, join, split};
use bladeworks::space::Vector3;

/// The direction out of the water.
const UP: Vector3 = Vector3::E3;

// ANCHOR: wave
/// The field of a wave at the surface, from its direction, its electric field, and the
/// refractive index of the material.
fn wave(direction: Vector3, electric: Vector3, index: f64) -> Field {
    join(electric, direction.cross(electric) * index)
}
// ANCHOR_END: wave

// ANCHOR: rays
/// The directions of the three rays at a surface.
struct Rays {
    incoming: Vector3,
    reflected: Vector3,
    /// `None` if no light gets through.
    refracted: Option<Vector3>,
}

impl Rays {
    /// `index` is the refractive index below the surface, divided by the one above.
    fn new(angle: f64, index: f64) -> Self {
        let incoming = Vector3::new(angle.sin(), 0.0, -angle.cos());
        // The part along the surface stays the same, for a wave of the length `index`.
        let along = Vector3::new(angle.sin() / index, 0.0, 0.0);
        let down = 1.0 - along.length_squared();
        Self {
            incoming,
            reflected: incoming.reflect(UP).unwrap_or(incoming),
            refracted: (down > 0.0).then(|| along - UP * down.sqrt()),
        }
    }
}
// ANCHOR_END: rays

// ANCHOR: match
/// The strength of the reflected and of the refracted wave.
///
/// `swing` gives the direction of the electric field for the direction of a ray.
fn at_surface(
    rays: &Rays,
    index: f64,
    swing: fn(Vector3) -> Vector3,
) -> Option<[f64; 2]> {
    let refracted = rays.refracted?;
    let [i, r, t] = [
        wave(rays.incoming, swing(rays.incoming), 1.0),
        wave(rays.reflected, swing(rays.reflected), 1.0),
        wave(refracted, swing(refracted), index),
    ];
    // Of the field `i + x r - y t`, only an electric part along `UP` may remain.
    // Two components are enough to find `x` and `y`: one of `E`, and one of `B`.
    let ([ei, bi], [er, br], [et, bt]) = (split(i), split(r), split(t));
    let electric = [ei, er, et].map(|e| e.x + e.y);
    let magnetic = [bi, br, bt].map(|b| b.x + b.y);
    let [[a, b, c], [d, e, f]] = [electric, magnetic];
    let determinant = b * -f + c * e;
    let x = (a * f - c * d) / determinant;
    let y = (a * e - b * d) / determinant;
    // The check with all components.
    let jump = i + r * x + t * -y;
    let charge = jump * Field::from(UP);
    let rest = charge + Field::from(-charge.scalar());
    assert!(rest.norm_squared() < 1e-20, "{rest}");
    Some([x, y])
}
// ANCHOR_END: match

/// Horizontal swing, like the surface.
fn horizontal(_: Vector3) -> Vector3 {
    Vector3::E2
}

/// A swing in the plane that contains the ray and the vertical.
fn vertical(ray: Vector3) -> Vector3 {
    ray.cross(Vector3::E2)
}

fn main() {
    // ANCHOR: table
    let water = 1.333;
    println!("angle   reflected: horizontal   vertical   both");
    for degrees in [0.0_f64, 20.0, 40.0, 53.12, 65.0, 75.0, 85.0] {
        let rays = Rays::new(degrees.to_radians(), water);
        let [h, v] = [horizontal, vertical].map(|swing| {
            let [reflected, _] = at_surface(&rays, water, swing).unwrap_or([1.0, 0.0]);
            100.0 * reflected * reflected
        });
        println!(
            "{degrees:5}°   {h:19.1}%   {v:7.1}%   {:4.1}%",
            (h + v) / 2.0
        );
    }
    println!("no vertical part at {:.2}°", water.atan().to_degrees());
    // ANCHOR_END: table

    // ANCHOR: out
    println!("\nfrom the water into the air");
    for degrees in [0.0_f64, 30.0, 45.0, 48.5, 49.0] {
        let rays = Rays::new(degrees.to_radians(), 1.0 / water);
        match at_surface(&rays, 1.0 / water, horizontal) {
            Some([reflected, _]) => {
                println!("{degrees:5}°   {:5.1}%", 100.0 * reflected * reflected);
            }
            None => println!("{degrees:5}°   everything is reflected"),
        }
    }
    // ANCHOR_END: out
}
