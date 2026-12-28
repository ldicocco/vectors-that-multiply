// harness: run
//! The geometric product of the plane: its table, and what division is good for.
//!
//! Run with: `cargo run --example ch04_products`

use bladeworks::assert_close;
use bladeworks::plane::{Bivector2, Vector2};

fn main() {
    // ANCHOR: table
    let (e1, e2, e12) = (Vector2::E1, Vector2::E2, Bivector2::I);
    println!("e1 e1   = {}", e1 * e1);
    println!("e2 e2   = {}", e2 * e2);
    println!("e1 e2   = {}", e1 * e2);
    println!("e2 e1   = {}", e2 * e1);
    println!("e1 e12  = {}", e1 * e12);
    println!("e12 e1  = {}", e12 * e1);
    println!("e2 e12  = {}", e2 * e12);
    println!("e12 e2  = {}", e12 * e2);
    println!("e12 e12 = {}", e1 * e2 * (e1 * e2));
    // ANCHOR_END: table

    // ANCHOR: solve
    // A lost vector: someone multiplied it by b and kept only the product.
    let b = Vector2::new(2.0, 1.0);
    let product = Vector2::new(-3.0, 4.0) * b;
    let recovered = product * b.inverse().expect("b is not zero");
    println!("x b = {product}, so x = {recovered:.3}");
    // ANCHOR_END: solve

    // ANCHOR: forgetful
    // The dot product alone cannot do that: different vectors, same answer.
    let (x, y) = (Vector2::new(1.0, 3.0), Vector2::new(2.0, 1.0));
    println!("x · b = {}, y · b = {}", x.dot(b), y.dot(b));
    // ANCHOR_END: forgetful

    // ANCHOR: parts
    let a = Vector2::new(3.0, 4.0);
    let along = a.along(b).expect("b is not zero");
    let across = a.across(b).expect("b is not zero");
    println!("a = {a} = ({along:.3}) + ({across:.3})");
    assert_close!(along + across, a);
    // ANCHOR_END: parts
}
