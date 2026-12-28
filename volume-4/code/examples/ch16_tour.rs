// harness: run
//! From where should the camera look, and how does the arm get there?
//!
//! Run with: `cargo run --example ch16_tour`

use bladeworks::space::Vector3;
use volume_4::cell::plan::{candidates, plan, tour};

fn main() -> Result<(), &'static str> {
    // ANCHOR: tour
    let views = plan();
    println!(
        "possible: {} of 24, chosen: {}",
        candidates().len(),
        views.len()
    );
    println!("\nangle to the vertical   holes seen");
    for view in &views {
        let tilt = view.direction.dot(-Vector3::E3).acos().to_degrees();
        let holes: Vec<String> =
            view.holes.iter().map(|i| (i + 1).to_string()).collect();
        println!("{tilt:20.0}°   {}", holes.join(" "));
    }
    let places: Vec<[f64; 6]> = views.iter().map(|view| view.angles).collect();
    let ways = tour(&places).ok_or("no way without contact")?;
    println!("\nway   narrowest gap measured, in mm");
    for (i, (_, gap)) in (1..).zip(&ways) {
        println!("{i:3}   {:19.0}", gap * 1000.0);
    }
    // ANCHOR_END: tour
    Ok(())
}
