// harness: run
//! Blades as subspaces, and the planes of an iron crystal.
//!
//! Run with: `cargo run --example ch14_planes_and_lines`

use bladeworks::Multivector;
use bladeworks::algebra::G3;
use bladeworks::subspace::reciprocal_frame;

fn main() -> Result<(), &'static str> {
    // ANCHOR: subspace
    type Whole = Multivector<G3, i64>;
    let [e1, e2, e3] = [0, 1, 2].map(Whole::basis);
    let (a, b) = (e1 + e3, e2 + e3);
    let plane = a.wedge(b);
    println!("A = a ∧ b            = {plane}");
    println!("(a + b) ∧ (a - b)    = {}", (a + b).wedge(a - b));
    println!("(2a - 3b) ∧ A        = {}", (a * 2 - b * 3).wedge(plane));
    println!("e1 ∧ A               = {}", e1.wedge(plane));
    println!("normal n = A*        = {}", plane.dual());
    println!("n ⌋ A                = {}", plane.dual().contract(plane));
    // ANCHOR_END: subspace

    // ANCHOR: meet
    let floor = e1.wedge(e2);
    let line = plane.vee(floor);
    println!("\nL = A ∨ floor        = {line}");
    println!(
        "L ∧ A, L ∧ floor     = {}, {}",
        line.wedge(plane),
        line.wedge(floor)
    );
    println!("floor ∨ A            = {}", floor.vee(plane));
    println!("A ∨ 2A               = {}", plane.vee(plane * 2));
    // ANCHOR_END: meet

    // ANCHOR: nearly
    // Two planes that differ by a tilt of 10⁻⁹.
    type M = Multivector<G3>;
    let [e1, e2, e3] = [0, 1, 2].map(M::basis);
    let (flat, tilted) = (e1.wedge(e2), e1.wedge(e2 + e3 * 1e-9));
    for tolerance in [1e-6, 1e-12] {
        let shared = flat.meet(tilted, tolerance).and_then(M::normalized);
        let shared = shared.ok_or("a plane is zero")?;
        println!("tolerance {tolerance:e}: they share {shared:.1}");
    }
    // ANCHOR_END: nearly

    // ANCHOR: along
    let x = e1 * 3.0 + e2 + e3 * 2.0;
    let plane = (e1 + e3).wedge(e2 + e3);
    let along = x.along(plane).ok_or("the plane is zero")?;
    let across = x.across(plane).ok_or("the plane is zero")?;
    println!("\nx = {x} = ({along:.3}) + ({across:.3})");
    // The shadow of the floor on the plane is a smaller area.
    let shadow = e1.wedge(e2).along(plane).ok_or("the plane is zero")?;
    println!("shadow of e12: {shadow:.3}, size {:.3}", shadow.norm());
    // ANCHOR_END: along

    // ANCHOR: crystal
    // The edges of iron's primitive cell; lengths in ångströms (10⁻¹⁰ m).
    let half = 2.8665 / 2.0;
    let cell = [[-1.0, 1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, -1.0]]
        .map(|[x, y, z]| (e1 * x + e2 * y + e3 * z) * half);
    let reciprocal = reciprocal_frame(cell).ok_or("the cell is flat")?;
    println!("\nedge b1              = {:.4}", cell[0]);
    println!("reciprocal of b1     = {:.4}", reciprocal[0]);
    let products = cell.map(|edge| edge.scalar_product(reciprocal[0]));
    println!("products with edges  = {products:.1?}");
    // ANCHOR_END: crystal

    // ANCHOR: bragg
    let spacing = 1.0 / reciprocal[0].norm();
    let wavelength = 1.5406; // the X-rays of a copper tube
    let angle = 2.0 * (wavelength / (2.0 * spacing)).asin().to_degrees();
    println!("distance of planes   = {spacing:.4} Å");
    println!("X-rays turned by     = {angle:.2}°");
    // ANCHOR_END: bragg
    Ok(())
}
