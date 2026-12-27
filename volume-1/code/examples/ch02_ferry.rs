// harness: run
//! A ferry crosses a river with a current: adding velocities, and the dot product.
//!
//! Run with: `cargo run --example ch02_ferry`

use bladeworks::plane::Vector2;

// ANCHOR: heading
/// The velocity through the water that carries the ferry straight across.
///
/// `None` if the current is faster than the ferry.
fn heading_across(current: Vector2, speed: f64) -> Option<Vector2> {
    // Cancel the current along the bank (e1); what is left of the speed goes across.
    let across = speed * speed - current.x * current.x;
    (across >= 0.0).then(|| Vector2::new(-current.x, across.sqrt()))
}
// ANCHOR_END: heading

fn main() {
    // ANCHOR: crossing
    // The bank runs along e1, the ferry crosses along e2. Meters and seconds.
    let current = Vector2::new(1.2, 0.0);
    let width = 180.0;
    let speed = 3.0;

    let naive = speed * Vector2::E2;
    let headed = heading_across(current, speed).expect("the ferry is faster");
    for (name, through_water) in [("straight", naive), ("upstream", headed)] {
        let over_ground = through_water + current;
        let time = width / over_ground.y;
        let landing = over_ground * time;
        println!(
            "{name}: over ground {over_ground:.2} m/s, {time:.0} s, lands at {landing:.0}"
        );
    }
    // ANCHOR_END: crossing

    // ANCHOR: work
    // The work done by a force along a path is force · displacement.
    let drag = Vector2::new(-40.0, -300.0);
    let displacement = width * Vector2::E2;
    println!("work against the drag: {} J", -drag.dot(displacement));
    // ANCHOR_END: work
}
