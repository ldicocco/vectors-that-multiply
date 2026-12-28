// harness: run
//! Finding a place by lines of sight, and a crossing in whole numbers.
//!
//! Run with: `cargo run --example ch17_survey`

use bladeworks::algebra::Pga2;
use bladeworks::plane::Vector2;
use bladeworks::{Blade, Multivector};

type M = Multivector<Pga2>;

// ANCHOR: sight
/// The line of sight from a station. The bearing counts clockwise from north, in
/// degrees.
fn sight(station: [f64; 2], bearing: f64) -> M {
    let (east, north) = bearing.to_radians().sin_cos();
    M::point(station).vee(M::direction([east, north]))
}
// ANCHOR_END: sight

// ANCHOR: whole
type Whole = Multivector<Pga2, i64>;

/// Where the segments `a`–`b` and `c`–`d` cross, as a point with a weight.
fn cross([a, b]: [Whole; 2], [c, d]: [Whole; 2]) -> Option<Whole> {
    let (first, second) = (a.vee(b), c.vee(d));
    let opposite = |line: Whole, p, q| line.vee(p).scalar() * line.vee(q).scalar() < 0;
    (opposite(first, c, d) && opposite(second, a, b)).then(|| second.wedge(first))
}
// ANCHOR_END: whole

fn main() -> Result<(), &'static str> {
    // ANCHOR: bearings
    // Three known stations, in meters, and the bearings of the same chimney.
    let [a, b, c] = [
        sight([0.0, 0.0], 58.18),
        sight([820.0, 40.0], 312.08),
        sight([430.0, 760.0], 169.47),
    ];
    let corners = [a.wedge(b), b.wedge(c), c.wedge(a)];
    for (name, corner) in ["A and B", "B and C", "C and A"].into_iter().zip(corners) {
        let [x, y] = corner.position().ok_or("two lines are parallel")?;
        let sine = corner.norm();
        println!("{name}: ({x:.2}, {y:.2}), sine of the angle {sine:.2}");
    }
    // ANCHOR_END: bearings

    // ANCHOR: triangle
    let [ab, bc, ca] = corners.map(|corner| corner.position().map(M::point));
    let (Some(ab), Some(bc), Some(ca)) = (ab, bc, ca) else {
        return Err("two lines are parallel");
    };
    println!(
        "line C misses the first crossing by {:.2} m",
        c.vee(ab).scalar()
    );
    let area = ab.vee(bc).vee(ca).scalar() / 2.0;
    println!("triangle of error: {:.3} m²", area.abs());
    let middle = (ab + bc + ca).position().map(Vector2::from);
    println!("middle: {:.2}", middle.ok_or("no middle")?);
    // ANCHOR_END: triangle

    // ANCHOR: pipes
    let fence = [[12, 8], [110, 70]].map(Whole::point);
    let water = [[20, 60], [90, 20]].map(Whole::point);
    let gas = [[20, 60], [30, 40]].map(Whole::point);
    println!();
    for (name, pipe) in [("water", water), ("gas", gas)] {
        match cross(fence, pipe) {
            Some(point) => {
                let vector = point.complement();
                let [w, x, y] = [0, 1, 2].map(|i| vector[Blade::vector(i)]);
                println!("{name}: crosses at x = {x} / {w}, y = {y} / {w}");
            }
            None => println!("{name}: does not cross the fence"),
        }
    }
    // ANCHOR_END: pipes
    Ok(())
}
