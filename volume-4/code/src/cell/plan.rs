//! Where to take the photos, and how to get there.

use std::array;
use std::f64::consts::{PI, TAU};

use bladeworks::rigid::Motor;
use bladeworks::round::Capsule;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

use super::camera;
use super::world::{bolt, expected_mounting, expected_part, rim, seen};
use crate::workshop::{arm, hull_at};

/// An arm that looks down at the table.
pub const START: [f64; 6] = [0.0, 0.2, 0.3, 0.0, 1.0, 0.0];

// ANCHOR: look
/// The pose of a camera that looks at a place from 35 centimeters above, tilted by an
/// angle toward one of the directions around it.
pub fn look_at(target: Vector3, tilt: f64, around: f64) -> Motor {
    let downward = Rotor3::exp(Bivector3::E31 * PI);
    let tilted = Bivector3::E23 * around.cos() + Bivector3::E31 * around.sin();
    let look = Rotor3::exp(tilted * tilt) * downward;
    Motor::from_parts(look, target - look.rotate(Vector3::E3) * 0.35)
}

/// The angles of the arm for a pose of the camera, if the bracket had no errors.
pub fn angles_for(table_from_camera: Motor) -> Option<[f64; 6]> {
    let hand = table_from_camera * expected_mounting().inverse();
    arm().reach(hand, START).map(|(angles, _)| angles)
}
// ANCHOR_END: look

/// A lamp next to the table. The arm must not touch it, or the bolt.
pub fn lamp() -> Capsule {
    Capsule {
        ends: [Vector3::new(0.62, 0.32, 0.0), Vector3::new(0.62, 0.32, 0.8)],
        radius: 0.02,
    }
}

// ANCHOR: candidates
/// A place for a photo, and the holes that can be seen completely from there.
#[derive(Clone, Debug)]
pub struct View {
    pub angles: [f64; 6],
    /// Where the camera looks.
    pub direction: Vector3,
    pub holes: Vec<usize>,
}

/// All places that the arm can reach with a sufficient distance to everything.
pub fn candidates() -> Vec<View> {
    let part = expected_part();
    let target = part.table_from_part.place(Vector3::new(0.06, 0.035, 0.0));
    let directions = (0..24_u8).map(|i| {
        let tilt = f64::from(10 + 15 * (i / 8)).to_radians();
        (tilt, TAU * f64::from(i % 8) / 8.0)
    });
    directions
        .filter_map(|(tilt, around)| {
            let pose = look_at(target, tilt, around);
            let angles = angles_for(pose)?;
            let is_visible = |&index: &usize| {
                let mut rim = rim(part.table_from_part, part.holes[index]);
                rim.all(|place| seen(&camera(pose), place).is_some())
            };
            let holes = (0..part.holes.len()).filter(is_visible).collect();
            let view = View {
                angles,
                direction: pose.rotate(Vector3::E3),
                holes,
            };
            (clearance(angles) > 0.03).then_some(view)
        })
        .collect()
}

// ANCHOR_END: candidates

// ANCHOR: plan
/// Takes the most useful place, again and again, until every hole is seen from five.
pub fn plan() -> Vec<View> {
    let mut rest = candidates();
    let mut chosen: Vec<View> = vec![];
    let count = |chosen: &[View], hole: usize| {
        chosen
            .iter()
            .filter(|view| view.holes.contains(&hole))
            .count()
    };
    while (0..6).any(|hole| count(&chosen, hole) < 5) {
        // A photo is worth more if it shows a hole from a new direction: how far is it
        // from the other photos of this hole?
        let news = |view: &View, hole: usize| {
            let others = chosen.iter().filter(|other| other.holes.contains(&hole));
            let angles = others.map(|other| view.direction.dot(other.direction).acos());
            angles.fold(1.0, f64::min)
        };
        let worth = |view: &View| -> f64 {
            let holes = view.holes.iter().copied();
            let useful = holes.filter(|&hole| count(&chosen, hole) < 5);
            useful.map(|hole| news(view, hole)).sum()
        };
        let places = rest.iter().map(worth).enumerate();
        let Some((best, _)) = places.max_by(|(_, a), (_, b)| a.total_cmp(b)) else {
            break;
        };
        chosen.push(rest.swap_remove(best));
    }
    chosen
}
// ANCHOR_END: plan

/// The width of the narrowest gap between the arm and the things around it.
pub fn clearance(angles: [f64; 6]) -> f64 {
    let hull = hull_at(angles).into_iter();
    let gaps =
        hull.flat_map(|part| [bolt(), lamp()].map(|other| part.clearance(other)));
    gaps.fold(f64::INFINITY, f64::min)
}

// ANCHOR: ways
/// A way from one position to another, drawn toward a third one.
pub type Way = [[f64; 6]; 3];

/// The arm never comes closer to anything than this, in meters.
const MARGIN: f64 = 0.02;

/// The narrowest gap that was measured on a way, or `None` if the arm may come closer
/// to something than the margin.
fn narrowest(way: Way) -> Option<f64> {
    // How far can a point of the arm be from the axis of each joint?
    let reach = [1.4, 1.3, 0.7, 0.2, 0.2, 0.0];
    let [from, middle, to] = way;
    let fastest = |i: usize| (middle[i] - from[i]).abs().max((to[i] - middle[i]).abs());
    let speed: f64 = reach
        .iter()
        .enumerate()
        .map(|(i, r)| 2.0 * fastest(i) * r)
        .sum();
    let (mut time, mut narrowest) = (0.0, f64::INFINITY);
    while time < 1.0 {
        let mix = |a: f64, b: f64| a + (b - a) * time;
        let gap = clearance(array::from_fn(|i| {
            mix(mix(from[i], middle[i]), mix(middle[i], to[i]))
        }));
        // Without the millimeter, the steps would become shorter and shorter.
        if gap < MARGIN + 0.001 {
            return None;
        }
        narrowest = narrowest.min(gap);
        // Before this moment, the gap cannot shrink to the margin.
        time += (gap - MARGIN) / speed.max(1e-9);
    }
    Some(narrowest)
}

/// Goes to the nearest place that is left, directly or with the upper arm lifted.
pub fn tour(places: &[[f64; 6]]) -> Option<Vec<(Way, f64)>> {
    let mut rest = places.to_vec();
    let mut here = START;
    let mut ways = vec![];
    while !rest.is_empty() {
        let length = |to: &[f64; 6]| -> f64 {
            to.iter().zip(here).map(|(a, b)| (a - b).powi(2)).sum()
        };
        let nearest = (0..rest.len())
            .min_by(|&i, &j| length(&rest[i]).total_cmp(&length(&rest[j])))?;
        let next = rest.swap_remove(nearest);
        let half: [f64; 6] = array::from_fn(|i| (here[i] + next[i]) / 2.0);
        let way = [0.0, 0.3, 0.6, 0.9].into_iter().find_map(|lift| {
            let mut middle = half;
            middle[1] -= lift;
            let way = [here, middle, next];
            Some((way, narrowest(way)?))
        })?;
        ways.push(way);
        here = next;
    }
    Some(ways)
}
// ANCHOR_END: ways
