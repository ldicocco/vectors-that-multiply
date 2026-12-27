// harness: run
//! Three equations with three unknowns: a color mixed from three lamps.
//!
//! Run with: `cargo run --example ch14_linear_system`

use bladeworks::Multivector;
use bladeworks::algebra::G3;

type Whole = Multivector<G3, i64>;

/// What a sensor for red, green and blue light sees.
fn light([red, green, blue]: [i64; 3]) -> Whole {
    let [e1, e2, e3] = [0, 1, 2].map(Whole::basis);
    e1 * red + e2 * green + e3 * blue
}

// ANCHOR: volume
/// The volume of the box on three vectors, with its sign.
fn volume([a, b, c]: [Whole; 3]) -> i64 {
    a.wedge(b).wedge(c).dual().scalar()
}

/// Numerators and common denominator of the solution of `x a + y b + z c = d`.
fn solve([a, b, c]: [Whole; 3], d: Whole) -> ([i64; 3], i64) {
    let numerators = [[d, b, c], [a, d, c], [a, b, d]].map(volume);
    (numerators, volume([a, b, c]))
}
// ANCHOR_END: volume

/// The volume compared with a box that has right angles: 1 is upright, 0 is flat.
fn uprightness(lamps: [Whole; 3]) -> f64 {
    let sizes = lamps.map(|lamp| (lamp.norm_squared() as f64).sqrt());
    volume(lamps).abs() as f64 / sizes.iter().product::<f64>()
}

fn report(name: &str, lamps: [Whole; 3], target: Whole) {
    let (numerators, denominator) = solve(lamps, target);
    let percent = numerators.map(|n| 100.0 * n as f64 / denominator as f64);
    println!(
        "{name:<16} {numerators:?} / {denominator}: {percent:.1?} %, uprightness {:.3}",
        uprightness(lamps)
    );
}

fn main() {
    // ANCHOR: lamps
    let [red, green, blue] = [[90, 20, 5], [25, 80, 15], [10, 25, 85]].map(light);
    let white = light([70, 70, 70]);
    report("three lamps", [red, green, blue], white);

    // Check: the mixture is the target.
    let ([x, y, z], denominator) = solve([red, green, blue], white);
    assert_eq!(red * x + green * y + blue * z, white * denominator);
    // ANCHOR_END: lamps

    // ANCHOR: flat
    // The third lamp is now a yellow one, nearly a mixture of the other two.
    let yellow = light([58, 50, 12]);
    report("yellow for blue", [red, green, yellow], light([58, 50, 11]));
    report("one unit more", [red, green, yellow], light([58, 50, 12]));
    report("two units more", [red, green, yellow], light([58, 50, 13]));
    // ANCHOR_END: flat
}
