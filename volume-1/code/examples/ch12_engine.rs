// harness: run
//! The general engine: multivectors of any algebra, with exact or decimal numbers.
//!
//! Run with: `cargo run --example ch12_engine`

use bladeworks::Multivector;
use bladeworks::algebra::{G3, Sta};
use bladeworks::random::Random;
use bladeworks::space::Vector3;

fn main() {
    // ANCHOR: space
    type M = Multivector<G3, i64>;
    let [e1, e2, e3] = [0, 1, 2].map(M::basis);

    let a = e1 * 2 + e2;
    let b = e1 - e3 * 3;
    println!("a b   = {}", a * b);
    println!("a b a = {}", a * b * a);
    println!("(a + b)(a - b) = {}", (a + b) * (a - b));
    println!("a a - b b      = {}", a * a - b * b);
    // ANCHOR_END: space

    // ANCHOR: spacetime
    let [t, x] = [0, 1].map(Multivector::<Sta, i64>::basis);
    let event = t * 5 + x * 3;
    println!("(5 g0 + 3 g1)² = {}", event * event);
    // ANCHOR_END: spacetime

    // ANCHOR: compare
    // The hand-written space of Part II and the engine give the same product.
    let mut random = Random::new(12);
    let (u, v) = (random.vector3(), random.vector3());
    let by_engine = Multivector::from(u) * Multivector::from(v);
    println!("engine:  {by_engine:.3}");
    println!("by hand: {:.3}", Multivector::from(u * v));
    // ANCHOR_END: compare

    // ANCHOR: sizes
    println!(
        "bytes: Vector3 {}, Multivector<G3> {}, Multivector<Sta> {}, G3 {}",
        { size_of::<Vector3>() },
        { size_of::<Multivector<G3>>() },
        { size_of::<Multivector<Sta>>() },
        { size_of::<G3>() }
    );
    // ANCHOR_END: sizes
}
