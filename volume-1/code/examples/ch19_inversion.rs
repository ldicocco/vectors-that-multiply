// harness: run
//! The mirror image in a sphere, and a charge in front of a metal ball.
//!
//! Run with: `cargo run --example ch19_inversion`

use bladeworks::algebra::Cga3;
use bladeworks::space::Vector3;
use bladeworks::{Multivector, Versor};

type M = Multivector<Cga3>;

fn main() -> Result<(), &'static str> {
    // ANCHOR: inversion
    let sphere = M::sphere([0.0; 3], 2.0);
    let mirror = Versor::mirror(sphere).ok_or("a point is no mirror")?;
    for x in [1.0, 2.0, 4.0, 100.0] {
        let image = mirror.apply(M::point([x, 0.0, 0.0]));
        let image = image.position().ok_or("infinitely far")?;
        println!("{x:5.1} -> {:5.2}", image[0]);
    }
    let image = mirror.apply(M::infinity());
    println!(
        "infinity -> {}",
        Vector3::from(image.position().ok_or("infinity")?)
    );
    // ANCHOR_END: inversion

    // ANCHOR: plane
    let wall = M::plane([1.0, 0.0, 0.0], 4.0);
    let ball = mirror.apply(wall);
    let center = ball.center().ok_or("still a plane")?;
    let square = ball.radius_squared().ok_or("still a plane")?;
    println!("\nthe wall x = 4 becomes a ball:");
    println!("center {}, radius {}", Vector3::from(center), square.sqrt());
    // ANCHOR_END: plane

    // ANCHOR: charge
    // A charge of 1 nC, 25 cm from the center of a grounded metal ball of 10 cm.
    let (radius, distance, charge) = (0.10, 0.25, 1e-9);
    let mirror = Versor::mirror(M::sphere([0.0; 3], radius)).ok_or("no ball")?;
    let image = mirror.apply(M::point([distance, 0.0, 0.0]));
    let weight = -image.scalar_product(M::infinity());
    let image_charge = -charge / weight.sqrt();
    let source = Vector3::new(distance, 0.0, 0.0);
    let image = Vector3::from(image.position().ok_or("infinitely far")?);
    println!("\nimage: {:.2} nC at {image:.3} m", image_charge * 1e9);
    // ANCHOR_END: charge

    // ANCHOR: potential
    // Coulomb's constant, in V m/C.
    const K: f64 = 8.987_551_79e9;
    let potential = |x: Vector3| {
        K * (charge / (x - source).length() + image_charge / (x - image).length())
    };
    // Directions with whole numbers in them, to walk around the ball.
    println!("on the ball   alone     with image");
    for (x, y) in [(1.0, 0.0), (0.6, 0.8), (0.0, 1.0), (-0.8, 0.6), (-1.0, 0.0)] {
        let place = radius * Vector3::new(x, y, 0.0);
        let alone = K * charge / (place - source).length();
        println!(
            "({x:4.1}, {y:3.1})   {alone:5.1} V   {:6.1} V",
            potential(place).abs()
        );
    }
    println!(
        "at 20 cm on the far side: {:.1} V",
        potential(-0.2 * Vector3::E1)
    );
    let force = K * charge * image_charge / (source - image).length_squared();
    println!(
        "force on the charge: {:.1} nN, toward the ball",
        -force * 1e9
    );
    // ANCHOR_END: potential
    Ok(())
}
