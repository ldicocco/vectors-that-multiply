// harness: run
//! The same equations with motors and with matrices: results, lines and times.
//!
//! Run with: `cargo run --release --example ch16_two_versions -- times`

use bladeworks::adjust::{Guess, minimize};
use bladeworks::random::Random;
use volume_4::cell::Cell;
use volume_4::cell::matrices::MatrixCell;
use volume_4::cell::plan::plan;
use volume_4::cell::world::{World, expected_part};
use volume_4::timing;

const MOTORS: &str = include_str!("../src/cell/mod.rs");
const MATRICES: &str = include_str!("../src/cell/matrices.rs");

// ANCHOR: lines
/// The number of lines with code between the two marks of a listing.
fn lines(source: &str, listing: &str) -> usize {
    let begin = format!("ANCHOR: {listing}");
    let end = format!("ANCHOR_END: {listing}");
    let inside = source
        .lines()
        .skip_while(|line| !line.ends_with(&begin))
        .skip(1);
    let inside = inside
        .take_while(|line| !line.ends_with(&end))
        .map(str::trim);
    inside
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .count()
}
// ANCHOR_END: lines

fn main() -> Result<(), &'static str> {
    let mut random = Random::new(1);
    let world = World::new(&mut random);
    let photos = world.photos(&plan(), &mut random);
    let start = Cell::expected(&photos, Some(expected_part()));
    let other = MatrixCell::new(start.clone()).ok_or("no part")?;
    // ANCHOR: results
    let (found, sums) = minimize(start.clone()).ok_or("no start")?;
    let (same, other_sums) = minimize(other.clone()).ok_or("no start")?;
    let holes = found.part.ok_or("no part")?.holes;
    let differences = holes.iter().zip(&same.holes).map(|(a, b)| {
        let place = (a.x - b.x).hypot(a.y - b.y);
        place.max((a.radius - b.radius).abs())
    });
    let largest = differences.fold(0.0, f64::max);
    println!("steps: {} and {}", sums.len() - 1, other_sums.len() - 1);
    println!("the same holes, up to a nanometer: {}", largest < 1e-9);
    // ANCHOR_END: results

    println!("\nlines of code     motors   matrices");
    for listing in ["equations", "mark", "rim", "after"] {
        let [a, b] = [MOTORS, MATRICES].map(|source| lines(source, listing));
        println!("{listing:15} {a:8} {b:10}");
    }
    if timing::wanted() {
        let motors = timing::measure(1, || start.equations());
        let matrices = timing::measure(1, || other.equations());
        eprintln!("motors:   {motors}\nmatrices: {matrices}");
    }
    Ok(())
}
