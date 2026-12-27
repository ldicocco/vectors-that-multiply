// harness: run
//! One exponential, three motions: a rotation, a translation and a boost.
//!
//! Run with: `cargo run --example ch16_exponentials`

use bladeworks::algebra::{G2, Pga2, Sta};
use bladeworks::{Algebra, Multivector, Versor};

// ANCHOR: orbit
/// Moves a vector in the plane of the first two basis vectors, step by step.
fn orbit<A: Algebra>(title: &str, start: Multivector<A>) {
    let plane = Multivector::basis(0) * Multivector::basis(1);
    println!("{title}: the plane squares to {}", plane * plane);
    for step in 0..=3 {
        let motion = Versor::exp(plane * (f64::from(step) * 0.5));
        println!("  {:.1}: {:.3}", f64::from(step) * 0.5, motion.apply(start));
    }
}
// ANCHOR_END: orbit

fn main() -> Result<(), &'static str> {
    // ANCHOR: three
    orbit("plane", Multivector::<G2>::basis(0));
    orbit("projective plane", Multivector::<Pga2>::basis(1));
    orbit("spacetime", Multivector::<Sta>::basis(0));
    // ANCHOR_END: three

    // ANCHOR: mirrors
    // The mirrors x = 0 and x = 3 in the projective plane.
    let [e0, e1, e2] = [0, 1, 2].map(Multivector::<Pga2>::basis);
    let first = Versor::mirror(e1).ok_or("no mirror")?;
    let second = Versor::mirror(e1 - e0 * 3.0).ok_or("no mirror")?;
    let both = second * first;
    println!("\ntwo parallel mirrors: V = {both}");
    // The line x = 1, and a line that both mirrors cross.
    println!("x = 1 goes to {}", both.apply(e1 - e0));
    println!("y = 5 goes to {}", both.apply(e2 - e0 * 5.0));
    // ANCHOR_END: mirrors

    // ANCHOR: clock
    let [t, x] = [0, 1].map(Multivector::<Sta>::basis);
    println!("\n  speed   one second of the traveler takes");
    for rapidity in [0.1, 0.5, 1.0, 2.0, 5.0] {
        let boost = Versor::exp(t * x * rapidity);
        let clock = boost.apply(t);
        let (time, distance) = (clock.scalar_product(t), -clock.scalar_product(x));
        println!("  {:.4}  {time:.4} s", distance / time);
    }
    // ANCHOR_END: clock
    Ok(())
}
