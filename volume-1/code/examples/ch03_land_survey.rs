// harness: run
//! Surveying with oriented areas: the size of a field, and whether two lines cross.
//!
//! Run with: `cargo run --example ch03_land_survey`

use bladeworks::plane::{Vector2, polygon_area};

// ANCHOR: side
/// On which side of the line from `from` to `to` does a point lie?
///
/// Positive on the left, negative on the right, zero on the line.
fn side(from: Vector2, to: Vector2, point: Vector2) -> f64 {
    (to - from).wedge(point - from).xy
}
// ANCHOR_END: side

// ANCHOR: cross
/// Do the segments `a`–`b` and `c`–`d` cross at an inner point?
fn cross([a, b]: [Vector2; 2], [c, d]: [Vector2; 2]) -> bool {
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}
// ANCHOR_END: cross

fn main() {
    // ANCHOR: survey
    // Corners measured from the surveyor's position, in meters, counterclockwise.
    let field = [
        (12.0, 8.0),
        (95.0, 15.0),
        (110.0, 70.0),
        (60.0, 92.0),
        (5.0, 55.0),
    ]
    .map(|(x, y)| Vector2::new(x, y));
    let area = polygon_area(&field);
    println!("field: {:.1} m²", area.xy);

    // The origin does not matter: move the surveyor and measure again.
    let moved = field.map(|corner| corner - Vector2::new(1000.0, -250.0));
    println!("from elsewhere: {:.1} m²", polygon_area(&moved).xy);
    // ANCHOR_END: survey

    // ANCHOR: pipes
    let point = Vector2::new;
    let fence = [point(12.0, 8.0), point(110.0, 70.0)];
    let water = [point(20.0, 60.0), point(90.0, 20.0)];
    let gas = [point(20.0, 60.0), point(30.0, 40.0)];
    println!("water pipe crosses the fence: {}", cross(fence, water));
    println!("gas pipe crosses the fence:   {}", cross(fence, gas));
    // ANCHOR_END: pipes
}
