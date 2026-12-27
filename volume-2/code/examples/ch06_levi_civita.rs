// harness: run
//! The square of an ellipse around its center is an ellipse around a focus.
//!
//! Run with: `cargo run --example ch06_levi_civita`

use bladeworks::plane::{Bivector2, Even2, Vector2};
use std::f64::consts::PI;

fn main() {
    // ANCHOR: square
    let (a, b) = (1.0, 0.6);
    let focus = Vector2::E1 * (a * a - b * b);
    println!(
        "   s          U                  x = U²e1           distances to the foci"
    );
    for eighth in 0..=8 {
        let s = PI * f64::from(eighth) / 8.0;
        let u = Even2::from(a * s.cos()) + Even2::from(Bivector2::I * (b * s.sin()));
        // In the plane, U e1 Ũ is the same as U U e1.
        let x = u * u * Vector2::E1;
        let (r, other) = (x.length(), (x - focus).length());
        let sum = r + other;
        // Rounding before adding 0.0 removes the sign of a tiny negative number.
        let round = |x: f64| (x * 1e4).round() / 1e4 + 0.0;
        let [c, d, x, y] = [u.scalar, u.bivector.xy, x.x, x.y].map(round);
        println!(
            "{s:5.2}   {c:7.4} {d:+.4} I   {x:7.4} e1 {y:+.4} e2   \
             {r:.4} + {other:.4} = {sum:.4}"
        );
    }
    // ANCHOR_END: square
}
