// harness: run
//! Are the holes where the drawing wants them? One report, and then a hundred.
//!
//! Run with: `cargo run --example ch16_inspection`

use bladeworks::adjust::{Guess, minimize};
use bladeworks::random::Random;
use volume_4::cell::plan::{View, plan};
use volume_4::cell::world::{MM, World, drawing, expected_part};
use volume_4::cell::{ANGLE, Cell, PIXEL};

// ANCHOR: judge
/// A hole may be this far from its place, and its diameter may be wrong by so much, in
/// millimeters.
const LIMITS: [f64; 2] = [0.1, 0.05];

/// What the report says about a hole. The worse one is the larger one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Verdict {
    Good,
    Open,
    Bad,
}

/// A deviation from the drawing in millimeters, and its uncertainty.
#[derive(Clone, Copy, Debug)]
struct Value {
    size: f64,
    spread: f64,
}

impl Value {
    /// Compares with a limit. Close to it, the measurement cannot decide.
    fn judge(self, limit: f64) -> Verdict {
        let Self { size, spread } = self;
        if size + 2.0 * spread < limit {
            Verdict::Good
        } else if size - 2.0 * spread > limit {
            Verdict::Bad
        } else {
            Verdict::Open
        }
    }
}

/// The deviations of a hole: of its place, and of its diameter.
type Finding = [Value; 2];

fn verdict([place, diameter]: Finding) -> Verdict {
    place.judge(LIMITS[0]).max(diameter.judge(LIMITS[1]))
}
// ANCHOR_END: judge

// ANCHOR: inspect
/// Takes all photos, finds all unknowns at once, and compares the holes with the
/// drawing.
fn inspect(
    world: &World,
    views: &[View],
    angle_error: f64,
    random: &mut Random,
) -> Option<Vec<Finding>> {
    let photos = world.photos(views, random);
    let start = Cell {
        angle_error,
        ..Cell::expected(&photos, Some(expected_part()))
    };
    let (found, _) = minimize(start)?;
    let variances = found.equations()?.variances()?;
    let of_holes = variances[found.first_of_part() + 6..].as_chunks::<3>().0;
    let holes = found.part?.holes.into_iter().zip(drawing()).zip(of_holes);
    let findings = holes.map(|((hole, drawn), [x, y, radius])| {
        [
            Value {
                size: (hole.x - drawn.x).hypot(hole.y - drawn.y) / MM,
                spread: x.max(*y).sqrt() / MM,
            },
            Value {
                size: 2.0 * (hole.radius - drawn.radius).abs() / MM,
                spread: 2.0 * radius.sqrt() / MM,
            },
        ]
    });
    Some(findings.collect())
}
// ANCHOR_END: inspect

/// The true deviations of the holes.
fn truth(world: &World) -> Vec<[f64; 2]> {
    let holes = world.part.holes.iter().zip(drawing());
    let deviations = holes.map(|(hole, drawn)| {
        [
            (hole.x - drawn.x).hypot(hole.y - drawn.y) / MM,
            2.0 * (hole.radius - drawn.radius).abs() / MM,
        ]
    });
    deviations.collect()
}

fn main() -> Result<(), &'static str> {
    let views = plan();
    // ANCHOR: report
    let mut random = Random::new(1);
    let world = World::new(&mut random);
    let report = inspect(&world, &views, ANGLE, &mut random).ok_or("no start")?;
    println!("hole   place, off by     diameter, off by   verdict     (in mm)");
    for (i, finding) in (1..).zip(&report) {
        let [place, diameter] =
            finding.map(|Value { size, spread }| format!("{size:.3} ± {spread:.3}"));
        println!("{i:4}   {place}   {diameter:>16}   {:?}", verdict(*finding));
    }
    // ANCHOR_END: report

    // ANCHOR: hundred
    println!("\nhole   true deviations   good   open   bad   in 100 runs");
    let mut counts = [[0; 3]; 6];
    // The squares of the claimed spreads and of the real errors.
    let mut squares = [[[0.0; 2]; 2]; 6];
    for seed in 0..100 {
        let mut random = Random::new(1000 + seed);
        let world = World::new(&mut random);
        let report = inspect(&world, &views, ANGLE, &mut random).ok_or("no start")?;
        for (count, &finding) in counts.iter_mut().zip(&report) {
            count[verdict(finding) as usize] += 1;
        }
        for ((sums, finding), truth) in
            squares.iter_mut().zip(report).zip(truth(&world))
        {
            for ((sum, value), truth) in sums.iter_mut().zip(finding).zip(truth) {
                sum[0] += value.spread.powi(2);
                sum[1] += (value.size - truth).powi(2);
            }
        }
    }
    for (i, ([good, open, bad], [place, diameter])) in
        (1..).zip(counts.into_iter().zip(truth(&world)))
    {
        println!(
            "{i:4}   {place:.3}     {diameter:.3}   {good:4}   {open:4}   {bad:3}"
        );
    }
    // ANCHOR_END: hundred
    println!(
        "\nhole   error of the place: claimed, real   of the diameter: claimed, real"
    );
    for (i, sums) in (1..).zip(squares) {
        let [[a, b], [c, d]] =
            sums.map(|pair| pair.map(|x| 1000.0 * (x / 100.0_f64).sqrt()));
        println!("{i:4} {a:28.1} {b:6.1} {c:26.1} {d:6.1}");
    }

    // ANCHOR: sources
    println!("\nerrors of                typical error in µm: place   diameter");
    for (name, errors, angle_error) in [
        ("the image", [PIXEL, 0.0], ANGLE),
        ("the arm", [0.0, ANGLE], ANGLE),
        ("both", [PIXEL, ANGLE], ANGLE),
        ("both, arm believed", [PIXEL, ANGLE], 1e-9),
    ] {
        let mut sums = [0.0; 2];
        let runs = 40;
        for seed in 0..runs {
            let mut random = Random::new(2000 + seed);
            let world = World {
                errors,
                ..World::new(&mut random)
            };
            let report = inspect(&world, &views, angle_error, &mut random);
            // The last hole is far from the first one, from which everything is
            // measured.
            let last = report.and_then(|report| report.last().copied());
            let (last, truth) = (last.ok_or("no start")?, truth(&world));
            for (axis, sum) in sums.iter_mut().enumerate() {
                *sum += (last[axis].size - truth[5][axis]).powi(2);
            }
        }
        let [place, diameter] = sums.map(|sum| 1000.0 * (sum / runs as f64).sqrt());
        println!("{name:22} {place:27.1} {diameter:10.1}");
    }
    // ANCHOR_END: sources
    Ok(())
}
