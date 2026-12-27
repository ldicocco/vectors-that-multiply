// harness: run
//! A chain of rigid links falls into its curve of rest.
//!
//! Run with: `cargo run --example ch13_chain`

use bladeworks::plane::Vector2;
use std::iter::zip;

// ANCHOR: chain
/// Weights of 1 kg, joined by links of 10 cm. Both ends are fixed.
struct Chain {
    before: Vec<Vector2>,
    now: Vec<Vector2>,
}

const LINKS: usize = 50;
const LINK: f64 = 0.1;
const WEIGHT: Vector2 = Vector2::new(0.0, -9.81);

/// Zero for the fixed ends, which behave like infinitely heavy weights.
fn mobility(i: usize) -> f64 {
    f64::from(u8::from(i != 0 && i != LINKS))
}
// ANCHOR_END: chain

// ANCHOR: solve
/// Solves a linear system in which every row touches only its two neighbors.
///
/// `middle` is the diagonal. `side[i]` holds the two entries that couple the rows `i` and
/// `i + 1`: first the one in row `i`, then the one in row `i + 1`.
fn solve_chain(middle: &[f64], side: &[(f64, f64)], right: &[f64]) -> Vec<f64> {
    // Going down, each row removes its first entry with the help of the row above.
    let mut rows: Vec<(f64, f64)> = Vec::with_capacity(middle.len());
    for (i, (&m, &r)) in zip(middle, right).enumerate() {
        let (m, r) = match (i.checked_sub(1), rows.last()) {
            (Some(above), Some(&(m_above, r_above))) => {
                let factor = side[above].1 / m_above;
                (m - factor * side[above].0, r - factor * r_above)
            }
            _ => (m, r),
        };
        rows.push((m, r));
    }
    // Going up, each unknown follows from the one below.
    let mut x = vec![0.0; rows.len()];
    for (i, (m, r)) in rows.into_iter().enumerate().rev() {
        let below = x.get(i + 1).map_or(0.0, |below| side[i].0 * below);
        x[i] = (r - below) / m;
    }
    x
}
// ANCHOR_END: solve

// ANCHOR: step
impl Chain {
    /// One step of leapfrog with friction, and forces in the links that give them their
    /// length at the end of the step.
    fn step(self, dt: f64, friction: f64) -> Self {
        let Self { before, now } = self;
        let links: Vec<Vector2> = now.windows(2).map(|x| x[1] - x[0]).collect();
        let mut next: Vec<Vector2> = zip(&before, &now)
            .enumerate()
            .map(|(i, (&before, &now))| {
                let carry = (now - before) * (1.0 - friction * dt);
                now + (carry + WEIGHT * (dt * dt)) * mobility(i)
            })
            .collect();
        // Newton's method for the strengths of all links together.
        for _ in 0..4 {
            let new: Vec<Vector2> = next.windows(2).map(|x| x[1] - x[0]).collect();
            let excess: Vec<f64> = new
                .iter()
                .map(|d| (d.length_squared() - LINK * LINK) / 2.0)
                .collect();
            let middle: Vec<f64> = zip(&new, &links)
                .enumerate()
                .map(|(i, (new, old))| new.dot(*old) * (mobility(i) + mobility(i + 1)))
                .collect();
            let side: Vec<(f64, f64)> = (1..LINKS)
                .map(|i| {
                    let shared = -mobility(i);
                    (
                        new[i - 1].dot(links[i]) * shared,
                        new[i].dot(links[i - 1]) * shared,
                    )
                })
                .collect();
            let strength = solve_chain(&middle, &side, &excess);
            for (i, (s, link)) in zip(strength, &links).enumerate() {
                next[i] += *link * (s * mobility(i));
                next[i + 1] += *link * (-s * mobility(i + 1));
            }
        }
        Self {
            before: now,
            now: next,
        }
    }
}
// ANCHOR_END: step

// ANCHOR: catenary
/// The size `a` of the curve `y = a cosh(x / a)` with this length between two points of
/// equal height, by halving an interval.
fn catenary(span: f64, length: f64) -> f64 {
    let (mut low, mut high) = (0.05 * span, 100.0 * span);
    for _ in 0..60 {
        let a = (low + high) / 2.0;
        // The curve gets shorter as `a` grows.
        if 2.0 * a * (span / (2.0 * a)).sinh() > length {
            low = a;
        } else {
            high = a;
        }
    }
    low
}
// ANCHOR_END: catenary

fn main() {
    // ANCHOR: settle
    // At the start, the chain is a zigzag between its two ends, 3 m apart.
    let half_step = 3.0 / LINKS as f64;
    let rise = (LINK * LINK - half_step * half_step).sqrt();
    let start: Vec<Vector2> = (0..=LINKS)
        .map(|i| {
            Vector2::new(half_step * i as f64, if i % 2 == 0 { 0.0 } else { rise })
        })
        .collect();
    let mut chain = Chain {
        before: start.clone(),
        now: start,
    };
    let a = catenary(3.0, LINKS as f64 * LINK);
    let bottom = a * (1.5 / a).cosh();
    let curve = |x: f64| a * ((x - 1.5) / a).cosh() - bottom;

    println!(
        "time   height of the middle   distance from the curve   error of the links"
    );
    for (time, steps) in [(0, 0), (1, 1_000), (3, 2_000), (10, 7_000), (30, 20_000)] {
        chain = (0..steps).fold(chain, |chain, _| chain.step(0.001, 1.0));
        let far = chain.now.iter().map(|x| (x.y - curve(x.x)).abs());
        let stretch = chain
            .now
            .windows(2)
            .map(|x| ((x[1] - x[0]).length() - LINK).abs());
        println!(
            "{time:4}   {:20.4}   {:23.4}   {:18}",
            chain.now[LINKS / 2].y,
            far.fold(0.0, f64::max),
            if stretch.fold(0.0, f64::max) < 1e-9 {
                "ok"
            } else {
                "too large"
            }
        );
    }
    println!("lowest point of the curve: {:.4}", a - bottom);
    // ANCHOR_END: settle
}
