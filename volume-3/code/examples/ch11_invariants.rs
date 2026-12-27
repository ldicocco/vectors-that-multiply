// harness: run
//! What all observers agree on, and the observer for whom a field is simplest.
//!
//! Run with: `cargo run --example ch11_invariants`

use bladeworks::Versor;
use bladeworks::fields::{Field, join, split};
use bladeworks::random::Random;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, calm_observer, rapidity, seen_by};

// ANCHOR: density
/// The energy and the momentum per volume for an observer: `½ F u F̃`.
fn flow(field: Field, u: Spacetime) -> Spacetime {
    let field = Spacetime::from(field);
    field * u * field.reverse() * 0.5
}
// ANCHOR_END: density

fn main() {
    // ANCHOR: square
    let mut random = Random::new(111);
    let field = join(random.vector3() / 10.0, random.vector3() / 10.0);
    println!("   |E|     |B|    F²");
    for _ in 0..4 {
        let observer = Versor::boost(random.vector3() * 0.1);
        let seen = seen_by(observer, field);
        let [e, b] = split(seen).map(Vector3::length);
        println!("{e:6.3}  {b:6.3}    {:.3}", seen * seen);
    }
    // ANCHOR_END: square

    // ANCHOR: calm
    let (x, y, z) = (Vector3::E1, Vector3::E2, Vector3::E3);
    let fields = [
        ("mostly electric", join(y, z * 0.5)),
        ("mostly magnetic", join(y * 0.5, z)),
        ("not perpendicular", join(y + z * 0.3, z * 0.5)),
        ("light", join(y, z)),
    ];
    println!("\nfield                speed    |E|     |B|   for the calm observer");
    for (name, field) in fields {
        let Some(observer) = calm_observer(field) else {
            println!("{name:19}  nobody sees less than two fields");
            continue;
        };
        let speed = rapidity(observer.velocity()).length().tanh();
        let [e, b] = split(seen_by(observer, field)).map(Vector3::length);
        println!("{name:19}  {speed:.3}  {e:.3}   {b:.3}");
    }
    // ANCHOR_END: calm

    // ANCHOR: flow
    // A wave of light along `e1`, and an observer who runs after it.
    let wave = join(y, z);
    println!("\nspeed   energy of the wave   e^(-2α)");
    for speed in [0.0_f64, 0.5, 0.9] {
        let alpha = speed.atanh();
        let u = Versor::boost(x * alpha).velocity();
        let density = flow(wave, u).scalar_product(u);
        println!("{speed:5.1}   {density:18.4}   {:.4}", (-2.0 * alpha).exp());
    }
    // ANCHOR_END: flow
}
