// harness: run
//! What a mirror does to torque and angular momentum: planes against cross products.
//!
//! Run with: `cargo run --example ch07_mirror_test`

use bladeworks::space::{Bivector3, Vector3};

fn main() {
    // ANCHOR: products
    let (a, b, c) = (
        Vector3::new(1.0, 2.0, 0.0),
        Vector3::new(0.0, 1.0, 3.0),
        Vector3::new(2.0, 0.0, 1.0),
    );
    println!("a ∧ b     = {}", a.wedge(b));
    println!("a × b     = {}", a.cross(b));
    println!("a ∧ b ∧ c = {}", a.wedge(b).wedge(c));
    // ANCHOR_END: products

    // ANCHOR: wheel
    // A wheel turns in the plane e12. A mirror stands beside it, with normal e1.
    let mirror = Vector3::E1;
    let reflect = |v: Vector3| v.reflect(mirror).expect("a unit normal");
    let (spoke, velocity) = (Vector3::E1, Vector3::E2);

    let spin = spoke.wedge(velocity);
    let axis = spoke.cross(velocity);
    println!("the wheel:  plane {spin}, axis {axis}");

    // The mirror image of the wheel, built from the images of spoke and velocity.
    let seen_spin = reflect(spoke).wedge(reflect(velocity));
    let seen_axis = reflect(spoke).cross(reflect(velocity));
    println!("its image:  plane {seen_spin}, axis {seen_axis}");

    // The images of the plane and of the axis themselves.
    let plane_image = spin.reflect(mirror).expect("a unit normal");
    println!("reflected:  plane {plane_image}, axis {}", reflect(axis));
    // ANCHOR_END: wheel

    // ANCHOR: field
    // A wire along e3 carries a current of 10 A. At a point x, the field is a plane
    // that contains the wire's direction and x itself.
    let current = 10.0 * Vector3::E3;
    let point = Vector3::new(0.05, 0.0, 0.0);
    let field: Bivector3 = 2e-7 * current.wedge(point) / point.length_squared();
    println!("field plane:  {:.1} µT", field * 1e6);
    println!("field vector: {:.1} µT", field.dual() * 1e6);

    // The force on a charge moving at v is -q v ⌋ B: a vector in that plane.
    let (charge, velocity) = (1.602e-19, 2.0e5 * Vector3::E3);
    let force = -charge * velocity.contract(field);
    println!("force:        {:.2} aN", force * 1e18);
    // ANCHOR_END: field
}
