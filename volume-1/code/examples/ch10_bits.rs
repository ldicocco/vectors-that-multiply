// harness: run
//! Basis blades as bit patterns: XOR multiplies, and counting swaps gives the sign.
//!
//! Run with: `cargo run --example ch10_bits`

use bladeworks::Blade;

// ANCHOR: electron
/// Puts an electron into a slot: a sign and the new state, or `None` if it is taken.
fn put(slot: Blade, state: Blade) -> Option<(i8, Blade)> {
    (slot.common(state) == Blade::SCALAR)
        .then(|| (slot.order_sign(state), slot.symmetric_difference(state)))
}
// ANCHOR_END: electron

fn main() {
    // ANCHOR: one
    let e13 = Blade::from_bits(0b101);
    let e23 = Blade::from_bits(0b110);
    println!("e13 = {e13:03b}, e23 = {e23:03b}");
    println!("shared factors: {:03b}", e13.common(e23));
    println!("what is left:   {:03b}", e13.symmetric_difference(e23));
    println!("swaps to sort:  {}", e13.swaps(e23));
    println!("sign:           {:+}", e13.order_sign(e23));
    // ANCHOR_END: one

    // ANCHOR: count
    println!("\nblades of each grade");
    for dimension in 2..=5 {
        let mut counts = vec![0; dimension + 1];
        for blade in (0..1 << dimension).map(Blade::from_bits) {
            counts[blade.factors().count()] += 1;
        }
        println!(
            "{dimension} dimensions: {counts:?}, together {}",
            1 << dimension
        );
    }
    // ANCHOR_END: count

    // ANCHOR: slots
    println!("\nelectrons in slots");
    let (second, fourth) = (Blade::vector(1), Blade::vector(3));
    for (first, then) in [(second, fourth), (fourth, second), (second, second)] {
        match put(then, first) {
            Some((sign, state)) => {
                println!("{first:04b}, then {then:04b}: {sign:+} times {state:04b}");
            }
            None => println!("{first:04b}, then {then:04b}: impossible"),
        }
    }
    // ANCHOR_END: slots
}
