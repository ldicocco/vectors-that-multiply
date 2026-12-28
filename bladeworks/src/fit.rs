//! The motion that fits measurements best (Volume 4, Chapter 10).

use crate::least_squares::LeastSquares;
use crate::modes::principal_directions;
use crate::rigid::{Line, Motor};
use crate::space::{Bivector3, Even3, Rotor3, Vector3};

// ANCHOR: rotor
/// The even element with the coefficients `s`, `e23`, `e31` and `e12`.
fn even([scalar, yz, zx, xy]: [f64; 4]) -> Even3 {
    let bivector = Bivector3::new(yz, zx, xy);
    Even3 { scalar, bivector }
}

/// The four elements of which every rotor is a sum.
const BASIS: [[f64; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// The rotation that brings the first vector of each pair as close as possible to the
/// second one: the sum of the squared distances is the smallest.
///
/// Longer vectors have more weight. `None` if the pairs leave the rotation open,
/// because all vectors are parallel, or almost.
pub fn best_rotor(pairs: &[[Vector3; 2]]) -> Option<Rotor3> {
    let basis = BASIS.map(even);
    // The sum of ⟨y A x B̃⟩, for basis elements A and B.
    let form = basis.map(|a| {
        basis.map(|b| {
            let term = |&[x, y]: &[Vector3; 2]| y.dot((a * x * b.reverse()).vector);
            pairs.iter().map(term).sum::<f64>()
        })
    });
    let [_, _, (second, _), (largest, best)] = principal_directions(form);
    let total: f64 = pairs.iter().map(|[x, y]| x.length() * y.length()).sum();
    (largest - second > 1e-12 * total)
        .then(|| Rotor3::normalize(even(best)))
        .flatten()
}
// ANCHOR_END: rotor

// ANCHOR: motor
/// The mean of several points. Without any points, its coordinates are not numbers.
pub fn center(points: impl ExactSizeIterator<Item = Vector3>) -> Vector3 {
    let count = points.len() as f64;
    points.sum::<Vector3>() / count
}

/// The motion that brings the first point of each pair as close as possible to the
/// second.
///
/// `None` if the pairs leave it open, because all points lie on a line.
pub fn best_motor(pairs: &[[Vector3; 2]]) -> Option<Motor> {
    let [from, to] = [0, 1].map(|side| center(pairs.iter().map(|pair| pair[side])));
    let arrows: Vec<_> = pairs.iter().map(|&[x, y]| [x - from, y - to]).collect();
    let rotor = best_rotor(&arrows)?;
    Some(Motor::from_parts(rotor, to - rotor.rotate(from)))
}
// ANCHOR_END: motor

// ANCHOR: align
/// A point of a surface, with the direction in which the surface looks there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Where the point is.
    pub place: Vector3,
    /// The unit vector perpendicular to the surface.
    pub normal: Vector3,
}

/// A point of a scan, and its partner on a model.
pub type Pair = (Vector3, Sample);

/// For each point of a `scan`, moved by `motion`, the closest one of a `model`.
///
/// Returns only the given `share` of the pairs, those with the smallest distances.
pub fn closest_pairs(
    scan: &[Vector3],
    model: &[Sample],
    motion: Motor,
    share: f64,
) -> Vec<Pair> {
    let closest = |&point: &Vector3| {
        let place = motion.place(point);
        let distance = |other: &Sample| (other.place - place).length_squared();
        let others = model.iter().map(|other| (distance(other), other));
        let (distance, other) = others.min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some((distance, (place, *other)))
    };
    let mut pairs: Vec<_> = scan.iter().filter_map(closest).collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    pairs.truncate((share * scan.len() as f64).ceil() as usize);
    pairs.into_iter().map(|(_, pair)| pair).collect()
}

/// The motion that brings every point as close as possible to its partner.
pub fn toward_points(pairs: &[Pair]) -> Option<Motor> {
    let pairs: Vec<_> = pairs.iter().map(|&(x, y)| [x, y.place]).collect();
    best_motor(&pairs)
}
// ANCHOR_END: align

// ANCHOR: planes
/// The small motion that brings every point as close as possible to the *surface* at
/// its partner. It is free to slide along the surface.
pub fn toward_planes(pairs: &[Pair]) -> Option<Motor> {
    let mut equations = LeastSquares::new(6);
    for &(point, Sample { place, normal }) in pairs {
        // A small motion with the screw Θ moves the point by Θ ∨ N along the normal N.
        let Line { direction, moment } = Line::through(point, normal);
        let factors = [moment, direction].map(<[f64; 3]>::from);
        let terms: Vec<_> = factors.into_iter().flatten().enumerate().collect();
        equations.add(&terms, normal.dot(place - point));
    }
    let [a, b, c, d, e, f] = equations.solve(0.0)?.try_into().ok()?;
    Some(Motor::exp(Line {
        direction: Vector3::new(a, b, c),
        moment: Vector3::new(d, e, f),
    }))
}
// ANCHOR_END: planes

// ANCHOR: mean
/// The rotation in the middle of several others: the sum of the squared distances of
/// their *matrices* is the smallest, so `R` and `-R` count as the same.
///
/// `None` if there is no single one, as for two rotations that are half a turn apart.
pub fn mean_rotor(rotors: &[Rotor3]) -> Option<Rotor3> {
    let mut form = [[0.0; 4]; 4];
    for &rotor in rotors {
        let Even3 { scalar, bivector } = rotor.into();
        let q = [scalar, bivector.yz, bivector.zx, bivector.xy];
        for (row, a) in form.iter_mut().zip(q) {
            for (entry, b) in row.iter_mut().zip(q) {
                *entry += a * b;
            }
        }
    }
    let [.., (second, _), (largest, best)] = principal_directions(form);
    if largest - second <= 1e-12 * largest {
        return None;
    }
    Rotor3::normalize(even(best))
}
// ANCHOR_END: mean

// ANCHOR: lines
/// The motion that brings the first line of each pair as close as possible to the
/// second.
///
/// It works for sums of lines too, such as the logarithms of motions. `None` if the
/// pairs leave the motion open, because all lines are parallel.
pub fn best_motor_for_lines(pairs: &[[Line; 2]]) -> Option<Motor> {
    let directions: Vec<_> =
        pairs.iter().map(|pair| pair.map(|l| l.direction)).collect();
    let rotor = best_rotor(&directions)?;
    // A shift by `t` changes the moment of a line by `t × d`: three linear equations.
    let mut equations = LeastSquares::new(3);
    for &[from, to] in pairs {
        let d = rotor.rotate(from.direction);
        let rest = to.moment - rotor.rotate(from.moment);
        equations.add(&[(1, d.z), (2, -d.y)], rest.x);
        equations.add(&[(2, d.x), (0, -d.z)], rest.y);
        equations.add(&[(0, d.y), (1, -d.x)], rest.z);
    }
    let shift: [f64; 3] = equations.solve(0.0)?.try_into().ok()?;
    Some(Motor::from_parts(rotor, shift.into()))
}

/// The pose `X` of a camera on a hand, from several poses of the hand, and of a board
/// that the camera saw at the same moments.
///
/// `None` if the hand never turned, or always about parallel axes.
pub fn hand_from_camera(views: &[[Motor; 2]]) -> Option<Motor> {
    let mut pairs = Vec::new();
    for (i, [hand, board]) in views.iter().enumerate() {
        for [other_hand, other_board] in &views[..i] {
            // The same motion, seen from the hand and seen from the camera: A X = X B.
            let of_hand = hand.inverse() * *other_hand;
            let of_camera = *board * other_board.inverse();
            pairs.push([of_camera.log(), of_hand.log()]);
        }
    }
    best_motor_for_lines(&pairs)
}
// ANCHOR_END: lines

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approx::Approx;
    use crate::random::Random;

    fn motor(random: &mut Random) -> Motor {
        let rotor = Rotor3::exp(random.vector3().plane() * 0.15);
        Motor::from_parts(rotor, random.vector3())
    }

    // ANCHOR: test
    #[test]
    fn exact_pairs_give_the_exact_motion() {
        let mut random = Random::new(100);
        for _ in 0..200 {
            let exact = motor(&mut random);
            let pairs: [_; 5] = std::array::from_fn(|_| {
                let x = random.vector3();
                [x, exact.place(x)]
            });
            let found = best_motor(&pairs).expect("five points are enough");
            assert!(found.deviation(&exact) < 1e-9);
        }
    }

    #[test]
    fn no_small_turn_is_better() {
        let mut random = Random::new(101);
        for _ in 0..50 {
            // Vectors that have nothing to do with each other: far from an exact fit.
            let pairs: [_; 6] =
                std::array::from_fn(|_| [random.vector3(), random.vector3()]);
            let best = best_rotor(&pairs).expect("not parallel");
            let error = |rotor: Rotor3| -> f64 {
                let distance = |[x, y]: [Vector3; 2]| y - rotor.rotate(x);
                pairs.map(|p| distance(p).length_squared()).iter().sum()
            };
            for _ in 0..20 {
                let other = Rotor3::exp(random.vector3().plane() * 0.01) * best;
                assert!(error(other) > error(best));
                let far = Rotor3::exp(random.vector3().plane()) * best;
                assert!(error(far) > error(best));
            }
        }
    }
    // ANCHOR_END: test

    #[test]
    fn parallel_vectors_leave_the_rotation_open() {
        let x = Vector3::new(1.0, 2.0, 3.0);
        let y = Vector3::new(-2.0, 0.5, 1.0);
        assert_eq!(best_rotor(&[[x, y], [x * 2.0, y * 2.0]]), None);
        assert!(best_rotor(&[[x, y], [y, x]]).is_some());
        assert_eq!(best_rotor(&[]), None);
        // Also for a half turn, where the scalar part vanishes.
        let half = Rotor3::exp(Bivector3::E12 * std::f64::consts::PI);
        let found = best_rotor(&[x, y].map(|v| [v, half.rotate(v)])).expect("enough");
        assert!(found.deviation(&half) < 1e-12);
    }

    #[test]
    fn lines_give_the_motion_too() {
        let mut random = Random::new(102);
        for _ in 0..200 {
            let exact = motor(&mut random);
            let pairs: [_; 3] = std::array::from_fn(|_| {
                let line = Line {
                    direction: random.vector3(),
                    moment: random.vector3(),
                };
                [line, exact.apply(line)]
            });
            let found = best_motor_for_lines(&pairs).expect("three lines");
            assert!(found.deviation(&exact) < 1e-9);
            assert!(best_motor_for_lines(&pairs[..1]).is_none());
        }
    }

    #[test]
    fn a_camera_on_a_hand_is_found() {
        let mut random = Random::new(103);
        for _ in 0..50 {
            let (mounting, board) = (motor(&mut random), motor(&mut random));
            let views: [_; 4] = std::array::from_fn(|_| {
                let hand = motor(&mut random);
                [hand, (hand * mounting).inverse() * board]
            });
            let found = hand_from_camera(&views).expect("different axes");
            assert!(found.deviation(&mounting) < 1e-7);
        }
    }

    #[test]
    fn a_scan_finds_its_place() {
        let mut random = Random::new(104);
        let model: Vec<Sample> = (0..400)
            .filter_map(|_| {
                let place = random.vector3();
                let normal = random.vector3().normalized()?;
                Some(Sample { place, normal })
            })
            .collect();
        let exact = Motor::from_parts(
            Rotor3::exp(Bivector3::new(0.03, -0.02, 0.05)),
            Vector3::new(0.1, 0.1, -0.2),
        );
        // A part of the model, from another position.
        let back = exact.inverse();
        let scan: Vec<_> = model[..150].iter().map(|s| back.place(s.place)).collect();
        type Step = fn(&[Pair]) -> Option<Motor>;
        let steps: [Step; 2] = [toward_points, toward_planes];
        for step in steps {
            let mut motion = Motor::IDENTITY;
            for _ in 0..30 {
                let pairs = closest_pairs(&scan, &model, motion, 1.0);
                motion = step(&pairs).expect("no symmetry") * motion;
            }
            assert!(motion.deviation(&exact) < 1e-9);
        }
    }

    #[test]
    fn the_mean_does_not_mind_the_sign() {
        let around = |angle| Rotor3::exp(Bivector3::E31 * angle);
        let mean = mean_rotor(&[around(0.2), around(1.0)]).expect("not opposite");
        assert!(mean.deviation(&around(0.6)) < 1e-12);
        // The same rotation as the second one, with the opposite rotor.
        let turned = around(1.0 + std::f64::consts::TAU);
        let mean = mean_rotor(&[around(0.2), turned]).expect("not opposite");
        assert!(mean.deviation(&around(0.6)) < 1e-12);
    }

    #[test]
    fn there_is_no_mean_without_a_middle() {
        assert_eq!(mean_rotor(&[]), None);
        // Two ways lead from one to the other, and both are half a turn.
        let around = |angle| Rotor3::exp(Bivector3::E12 * angle);
        assert_eq!(
            mean_rotor(&[around(0.3), around(0.3 + std::f64::consts::PI)]),
            None
        );
    }
}
