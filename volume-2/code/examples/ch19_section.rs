// harness: run
//! Slices through the motion of a star in a simple galaxy (Hénon and Heiles, 1964).
//!
//! Run with: `cargo run --example ch19_section`

use bladeworks::mechanics::Motion;
use bladeworks::plane::Vector2;

// ANCHOR: star
type State = Motion<Vector2>;

/// Two equal springs, and a disturbance of third order.
fn potential(Vector2 { x, y }: Vector2) -> f64 {
    (x * x + y * y) / 2.0 + x * x * y - y * y * y / 3.0
}

fn force(Vector2 { x, y }: Vector2) -> Vector2 {
    Vector2::new(-x - 2.0 * x * y, y * y - y - x * x)
}

/// The state with `x = 0` and this energy, moving toward positive `x`. `None` if the
/// energy is too small to be there.
fn at_slice(energy: f64, y: f64, speed: f64) -> Option<State> {
    let position = Vector2::new(0.0, y);
    let rest = 2.0 * (energy - potential(position)) - speed * speed;
    (rest >= 0.0).then(|| Motion {
        position,
        velocity: Vector2::new(rest.sqrt(), speed),
    })
}
// ANCHOR_END: star

// ANCHOR: slice
/// The marks that a motion leaves in the slice `x = 0`: the values of `y` and its rate.
fn marks(start: State) -> impl Iterator<Item = Vector2> {
    let step = |state: &State| Some(state.leapfrog(0.05, force));
    let states = std::iter::successors(Some(start), step);
    let pairs = states.clone().zip(states.skip(1));
    pairs.filter_map(|(a, b)| {
        let crosses = a.position.x < 0.0 && b.position.x >= 0.0;
        // The place between the two states where the line through both hits the slice.
        let share = a.position.x / (a.position.x - b.position.x);
        let mark = a + (b + a * -1.0) * share;
        crosses.then(|| Vector2::new(mark.position.y, mark.velocity.y))
    })
}
// ANCHOR_END: slice

// ANCHOR: chaos
/// Does a tiny difference grow by a factor of a million within 1500 units of time?
fn forgets(start: State) -> bool {
    let nearby = Motion {
        position: start.position + Vector2::E2 * 1e-10,
        ..start
    };
    let steps = |pair: &[State; 2]| Some(pair.map(|state| state.leapfrog(0.05, force)));
    std::iter::successors(Some([start, nearby]), steps)
        .take(30_000)
        .any(|[a, b]| (a.position - b.position).length() > 1e-4)
}
// ANCHOR_END: chaos

fn main() {
    // ANCHOR: report
    println!("energy    starts    chaotic");
    for part in [12.0, 10.0, 8.0, 7.0, 6.1] {
        // A grid of marks in the slice, as far as this energy reaches.
        let grid = (-5..=10).flat_map(|i| (-5..=5).map(move |j| (i, j)));
        let starts: Vec<State> = grid
            .filter_map(|(i, j)| {
                at_slice(1.0 / part, 0.1 * f64::from(i), 0.1 * f64::from(j))
            })
            .collect();
        let chaotic = starts.iter().filter(|&&start| forgets(start)).count();
        println!("1/{part:<4}    {:6}    {chaotic:7}", starts.len());
    }
    // ANCHOR_END: report

    // ANCHOR: marks
    if let Some(start) = at_slice(1.0 / 8.0, 0.1, 0.0) {
        println!("\nthe first marks for the energy 1/8");
        for Vector2 { x: y, y: rate } in marks(start).take(4) {
            println!("y = {y:7.4}, rate {rate:7.4}");
        }
    }
    // ANCHOR_END: marks
}
