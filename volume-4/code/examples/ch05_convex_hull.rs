// harness: run
//! A fence around survey marks that are nearly in line, with plain and with exact
//! signs.
//!
//! Run with: `cargo run --example ch05_convex_hull`, and for the times with
//! `cargo run --release --example ch05_convex_hull times`

use std::cmp::Ordering;

use bladeworks::exact::{Bounded, Question, Turn};
use bladeworks::plane::Vector2;
use bladeworks::random::Random;
use volume_4::timing;

// ANCHOR: hull
/// The corners of the convex hull in counterclockwise order.
///
/// `turns_left` says whether the path through three points turns left.
fn hull(marks: &[Vector2], turns_left: impl Fn([Vector2; 3]) -> bool) -> Vec<Vector2> {
    let mut marks = marks.to_vec();
    marks.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |points: &mut dyn Iterator<Item = Vector2>| {
        let mut chain: Vec<Vector2> = Vec::new();
        for point in points {
            // Go back until the new point lies to the left of the last edge.
            while let [.., a, b] = chain[..]
                && !turns_left([a, b, point])
            {
                chain.pop();
            }
            chain.push(point);
        }
        // The last point is the first one of the other half.
        chain.pop();
        chain
    };
    let lower = half(&mut marks.iter().copied());
    let upper = half(&mut marks.iter().rev().copied());
    [lower, upper].concat()
}
// ANCHOR_END: hull

fn plain([a, b, c]: [Vector2; 3]) -> bool {
    (b - a).wedge(c - a).xy > 0.0
}

fn exact(points: [Vector2; 3]) -> bool {
    Turn(points).sign() == Ordering::Greater
}

// ANCHOR: check
/// How many corners do not turn left, and how many marks are outside of the fence?
fn faults(hull: &[Vector2], marks: &[Vector2]) -> (usize, usize) {
    let next = |k: usize| hull.iter().copied().cycle().skip(k);
    let corners = hull.iter().copied().zip(next(1)).zip(next(2));
    let bends = corners.filter(|&((a, b), c)| !exact([a, b, c])).count();
    let is_outside = |&&mark: &&Vector2| {
        let mut edges = hull.iter().copied().zip(next(1));
        edges.any(|(a, b)| Turn([a, b, mark]).sign() == Ordering::Less)
    };
    (bends, marks.iter().filter(is_outside).count())
}
// ANCHOR_END: check

// ANCHOR: road
/// Marks along a straight road, rounded to floats: they are in line up to rounding
/// errors.
fn road(random: &mut Random) -> Vec<Vector2> {
    let (start, direction) = (Vector2::new(0.5, 0.3), Vector2::new(0.7, 0.1));
    let mark = |_| start + direction * random.between(0.0, 1.0);
    (0..200).map(mark).collect()
}
// ANCHOR_END: road

fn main() {
    let mut random = Random::new(7);
    println!("200 marks on a road, 100 roads       plain    exact");
    let mut sums = [[0; 4]; 2];
    let mut certain = 0;
    let mut questions = 0;
    for _ in 0..100 {
        let marks = road(&mut random);
        let hulls = [hull(&marks, plain), hull(&marks, exact)];
        for (sum, hull) in sums.iter_mut().zip(&hulls) {
            let (bends, outside) = faults(hull, &marks);
            let broken = usize::from(bends + outside > 0);
            for (sum, x) in sum.iter_mut().zip([hull.len(), bends, outside, broken]) {
                *sum += x;
            }
        }
        for corner in marks.windows(3) {
            let value: Bounded = Turn([corner[0], corner[1], corner[2]]).value();
            questions += 1;
            certain += usize::from(value.sign().is_some());
        }
    }
    let [plain_sums, exact_sums] = sums;
    let names = [
        "corners of all fences",
        "corners that do not turn left",
        "marks outside of their fence",
        "roads with a wrong fence",
    ];
    for ((name, a), b) in names.into_iter().zip(plain_sums).zip(exact_sums) {
        println!("{name:34} {a:7} {b:8}");
    }
    println!(
        "\nmarks on a road:    {certain} of {questions} signs were certain at once"
    );

    let scattered: Vec<Vector2> = (0..10_000).map(|_| random.vector2()).collect();
    let certain = scattered.windows(3).filter(|p| {
        let value: Bounded = Turn([p[0], p[1], p[2]]).value();
        value.sign().is_some()
    });
    println!(
        "scattered marks:    {} of {}",
        certain.count(),
        scattered.len() - 2
    );

    if timing::wanted() {
        times(&scattered, &road(&mut random));
    }
}

fn times(scattered: &[Vector2], road: &[Vector2]) {
    eprintln!("\none sign");
    for (name, marks) in [("scattered", scattered), ("on a road", road)] {
        let count = |test: fn([Vector2; 3]) -> bool| {
            marks
                .windows(3)
                .filter(|p| test([p[0], p[1], p[2]]))
                .count()
        };
        let items = marks.len() - 2;
        eprintln!(
            "{name}, plain   {}",
            timing::measure(items, || count(plain))
        );
        eprintln!(
            "{name}, exact   {}",
            timing::measure(items, || count(exact))
        );
    }
}
