// harness: run
//! Three mirrors that send light back, and mirrors hidden in a matrix.
//!
//! Run with: `cargo run --example ch16_mirrors`

use bladeworks::algebra::G3;
use bladeworks::space::{Bivector3, Rotor3};
use bladeworks::{LinearMap, Multivector, Versor};

type M = Multivector<G3>;

// ANCHOR: describe
/// Says what a matrix, given by its columns, does to space.
fn describe(name: &str, columns: [[f64; 3]; 3]) {
    let [e1, e2, e3] = [0, 1, 2].map(M::basis);
    let images = columns.map(|[x, y, z]| e1 * x + e2 * y + e3 * z);
    let map = LinearMap::from_fn(|v: M| {
        let [x, y, z] = [e1, e2, e3].map(|e| v.scalar_product(e));
        images[0] * x + images[1] * y + images[2] * z
    });
    match Versor::from_map(&map) {
        Some(v) if v.is_odd() => println!("{name:<13}contains a mirror, V = {v:.3}"),
        Some(v) => {
            let cosine = M::from(v).scalar().abs().min(1.0);
            let angle = 2.0 * cosine.acos().to_degrees();
            println!("{name:<13}turns by {angle:.1}°, V = {v:.3}");
        }
        None => println!("{name:<13}changes lengths or angles"),
    }
}
// ANCHOR_END: describe

fn main() -> Result<(), &'static str> {
    let [e1, e2, e3] = [0, 1, 2].map(M::basis);

    // ANCHOR: corner
    let ray = e1 * 0.2 - e2 * 0.3 - e3 * 0.9;
    let mirrors = [e1, e2, e3].map(Versor::mirror);
    let [Some(m1), Some(m2), Some(m3)] = mirrors else {
        return Err("a normal is zero");
    };
    println!("ray in       {ray}");
    println!("one mirror   {}", m1.apply(ray));
    println!("two mirrors  {}", (m2 * m1).apply(ray));
    println!("all three    {}", (m3 * m2 * m1).apply(ray));
    println!("V            {}", m3 * m2 * m1);
    // ANCHOR_END: corner

    // ANCHOR: tilted
    // Hold the corner in any other way: the result is the same.
    let tilt = Versor::from(Rotor3::exp(Bivector3::new(0.3, -0.8, 0.5)));
    let turned = [e1, e2, e3].map(|n| Versor::mirror(tilt.apply(n)));
    let [Some(m1), Some(m2), Some(m3)] = turned else {
        return Err("a normal is zero");
    };
    println!("tilted       {:.6}", (m3 * m2 * m1).apply(ray));

    // One mirror is out of square by a thousandth of a degree.
    let error = 0.001_f64.to_radians();
    let crooked = Versor::mirror(e1 + e2 * error).ok_or("a normal is zero")?;
    let [Some(m2), Some(m3)] = [e2, e3].map(Versor::mirror) else {
        return Err("a normal is zero");
    };
    let back = (m3 * m2 * crooked).apply(ray);
    let miss = (back + ray).norm() / ray.norm();
    println!(
        "crooked: off by {:.1} km at the distance of the Moon",
        miss * 384_400.0
    );
    // ANCHOR_END: tilted

    // ANCHOR: matrices
    println!();
    describe(
        "half turn",
        [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]],
    );
    describe(
        "camera axes",
        [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
    );
    describe(
        "y and z swap",
        [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
    );
    describe(
        "from a file",
        [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.64, 0.6]],
    );
    describe(
        "with a typo",
        [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.46, 0.6]],
    );
    // ANCHOR_END: matrices
    Ok(())
}
