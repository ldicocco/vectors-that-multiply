// harness: run
//! One product, many products: what each of them keeps.
//!
//! Run with: `cargo run --example ch13_identities`

use bladeworks::Multivector;
use bladeworks::algebra::{G3, Pga3};

type M = Multivector<G3, i64>;

fn main() {
    // ANCHOR: family
    let [e1, e2, e3] = [0, 1, 2].map(M::basis);
    let a = e1 + e2 * 2;
    let plane = e1 * e2 * 3 + e2 * e3;
    println!("a = {a}, B = {plane}");
    println!("a B     = {}", a * plane);
    println!("a ∧ B   = {}", a.wedge(plane));
    println!("a ⌋ B   = {}", a.contract(plane));
    println!("B ⌋ a   = {}", plane.contract(a));
    println!("⟨B B⟩   = {}", plane.scalar_product(plane));
    // ANCHOR_END: family

    // ANCHOR: grades
    let m = (M::from(2) + a) * (M::from(1) + plane);
    println!("\nM       = {m}");
    for grade in 0..=3 {
        println!("⟨M⟩{grade}    = {}", m.grade(grade));
    }
    println!("M~      = {}", m.reverse());
    println!("M^      = {}", m.involute());
    println!("⟨M M~⟩  = {}", m.norm_squared());
    // ANCHOR_END: grades

    // ANCHOR: determinant
    // Three vectors with whole coordinates: their volume is a determinant.
    let [u, v, w] =
        [[2, 0, 1], [1, 3, 0], [0, 1, 4]].map(|[x, y, z]| e1 * x + e2 * y + e3 * z);
    println!("\nu ∧ v ∧ w = {}", u.wedge(v).wedge(w));
    // ANCHOR_END: determinant

    // ANCHOR: iron
    // Iron: the edges from an atom to its neighbors, in halves of the cube's side.
    let edges = [[-1, 1, 1], [1, -1, 1], [1, 1, -1]];
    let [p, q, r] = edges.map(|[x, y, z]| e1 * x + e2 * y + e3 * z);
    let cell = p.wedge(q).wedge(r);
    println!("\ncell      = {cell}");
    // The cube's side in centimeters, and the mass of one atom in grams.
    let (side, mass): (f64, f64) = (2.8665e-8, 55.845 * 1.66054e-24);
    let volume = 4.0 * (side / 2.0).powi(3);
    println!("density   = {:.2} g/cm³", mass / volume);
    // ANCHOR_END: iron

    // ANCHOR: degenerate
    // With a basis vector that squares to 0, products can vanish.
    let [e0, e1] = [0, 1].map(Multivector::<Pga3, i64>::basis);
    println!("\n(e0 e1)(e0 e1) = {}", (e0 * e1) * (e0 * e1));
    println!("e0 ⌋ (e0 ∧ e1) = {}", e0.contract(e0.wedge(e1)));
    // ANCHOR_END: degenerate
}
