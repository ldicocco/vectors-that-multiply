// harness: run
//! On which side of a line is a point? Plain floats are asked next to the line.
//!
//! Run with: `cargo run --example ch05_orientation_map`

use std::cmp::Ordering;

use bladeworks::exact::{Question, Turn};
use bladeworks::plane::Vector2;

// ANCHOR: grid
/// Two points of the line `y = x`, and a point next to it: `i` and `j` count the
/// smallest steps that floats between ½ and 1 can make.
fn points(i: u32, j: u32) -> [Vector2; 3] {
    let step = f64::EPSILON / 2.0;
    let near = |i: u32| 0.5 + f64::from(i) * step;
    let (b, c) = (Vector2::new(12.0, 12.0), Vector2::new(24.0, 24.0));
    [Vector2::new(near(i), near(j)), b, c]
}

/// The formula of Volume 1, Chapter 3, with rounding.
fn plain([a, b, c]: [Vector2; 3]) -> Option<Ordering> {
    (b - a).wedge(c - a).xy.partial_cmp(&0.0)
}
// ANCHOR_END: grid

fn main() {
    println!("+ left, - right, 0 on the line, according to plain floats:");
    for j in (0..24).rev() {
        let row = (0..48).map(|i| match plain(points(i, j)) {
            Some(Ordering::Greater) => '+',
            Some(Ordering::Less) => '-',
            _ => '0',
        });
        println!("  {}", row.collect::<String>());
    }

    // ANCHOR: count
    let grid = || (0..256).flat_map(|i| (0..256).map(move |j| (i, j)));
    let wrong = |(i, j): &(u32, u32)| {
        let truth = j.cmp(i);
        assert_eq!(Turn(points(*i, *j)).sign(), truth);
        plain(points(*i, *j)) != Some(truth)
    };
    let (total, wrong) = (grid().count(), grid().filter(wrong).count());
    // ANCHOR_END: count
    println!("\n{wrong} of {total} answers are wrong, and none with `Turn`");
}
