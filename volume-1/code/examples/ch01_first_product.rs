// harness: run
//! Vectors that can be multiplied, and divided.
//!
//! Run with: `cargo run --example ch01_first_product`

use bladeworks::assert_close;
use bladeworks::plane::Vector2;

fn main() {
    // ANCHOR: product
    let a = Vector2::new(3.0, 1.0);
    let b = Vector2::new(1.0, 2.0);

    println!("a     = {a}");
    println!("b     = {b}");
    println!("a b   = {}", a * b);
    println!("b a   = {}", b * a);
    println!("a a   = {}", a * a);
    // ANCHOR_END: product

    // ANCHOR: divide
    let b_inverse = b.inverse().expect("b is not zero");
    println!("b⁻¹   = {b_inverse}");
    println!("a b b⁻¹ = {:.3}", a * b * b_inverse);
    assert_close!(a * b * b_inverse, a);
    // ANCHOR_END: divide

    // ANCHOR: square
    let area = Vector2::E1 * Vector2::E2;
    println!("(e1 e2)² = {}", area * area);
    // ANCHOR_END: square
}
