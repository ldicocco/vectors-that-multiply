// harness: run
//! Three algebras with one basis vector, and what the square of that vector decides.
//!
//! Run with: `cargo run --example ch11_small_algebras`

use bladeworks::algebra::{Cga3, G2, G3, Pga3, Sta, blade_name, blade_product, blades};
use bladeworks::{Algebra, Multivector, algebra};

// ANCHOR: declare
algebra! {
    /// Complex numbers: the basis vector squares to -1.
    pub Complex: [i = -1]
}
algebra! {
    /// Split-complex numbers: it squares to 1.
    pub Split: [j = 1]
}
algebra! {
    /// Dual numbers: it squares to 0.
    pub DualNumbers: [eps = 0]
}
// ANCHOR_END: declare

// ANCHOR: powers
/// Prints the first powers of `1 + u`, where `u` is the only basis vector.
fn powers<A: Algebra>(name: &str) {
    let step = Multivector::<A, i64>::from(1) + Multivector::basis(0);
    let powers: Vec<String> =
        std::iter::successors(Some(step), |&power| Some(power * step))
            .take(5)
            .map(|power| power.to_string())
            .collect();
    println!("{name:<8}{}", powers.join(",  "));
}
// ANCHOR_END: powers

// ANCHOR: squares
/// Prints which blades of an algebra square to 1, -1 and 0.
fn squares<A: Algebra>(name: &str) {
    println!("{name}");
    for square in [1, -1, 0] {
        let names: Vec<String> = blades::<A>()
            .into_iter()
            .filter(|&blade| blade_product::<A>(blade, blade).0 == square)
            .map(|blade| match blade_name::<A>(blade) {
                name if name.is_empty() => "1".to_owned(),
                name => name,
            })
            .collect();
        if !names.is_empty() {
            println!("  {square:2}: {}", names.join(" "));
        }
    }
}
// ANCHOR_END: squares

fn main() {
    println!("powers of 1 + u");
    powers::<Complex>("u² = -1");
    powers::<Split>("u² = 1");
    powers::<DualNumbers>("u² = 0");

    // ANCHOR: velocities
    // A speed of 4/5 of the speed of light, as 5 + 4 j: add another one to it.
    let speed = Multivector::<Split, i64>::from(5) + Multivector::basis(0) * 4;
    let light = Multivector::<Split, i64>::from(1) + Multivector::basis(0);
    println!("\n4/5 and 4/5: {}", speed * speed);
    println!("4/5 and 1:   {}", speed * light);
    // ANCHOR_END: velocities

    println!("\nsquares of the basis blades");
    squares::<G2>("plane");
    squares::<G3>("space");
    squares::<Sta>("spacetime");
    squares::<Pga3>("projective space");

    // ANCHOR: light
    // Two directions of length 1 can add up to a direction of length 0.
    let [time, x] = [0, 1].map(Multivector::<Sta, i64>::basis);
    println!("\n(g0 + g1)² = {}", (time + x) * (time + x));
    let [plus, minus] = [3, 4].map(Multivector::<Cga3, i64>::basis);
    println!("(e4 + e5)² = {}", (plus + minus) * (plus + minus));
    // ANCHOR_END: light
}
