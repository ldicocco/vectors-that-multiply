//! Motions between poses, and smooth motions along many of them (Volume 4, Chapter 8).

use crate::rigid::{Line, Motor};
use crate::space::Vector3;

// ANCHOR: straight
/// The motion in which one point of the body moves on a straight line, while the body
/// turns at a constant rate. The point is given in the frame of the body.
pub fn straight([from, to]: [Motor; 2], point: Vector3, t: f64) -> Motor {
    let turn = from.rotor().interpolate(to.rotor(), t);
    let place = from.place(point) * (1.0 - t) + to.place(point) * t;
    Motor::from_parts(turn, place - turn.rotate(point))
}
// ANCHOR_END: straight

// ANCHOR: bezier
/// A curve that starts at the first pose, ends at the last one, and is drawn toward
/// those between them: de Casteljau's construction.
pub fn bezier<const N: usize>(mut poses: [Motor; N], t: f64) -> Option<Motor> {
    for last in (1..N).rev() {
        for i in 0..last {
            poses[i] = poses[i].interpolate(poses[i + 1], t);
        }
    }
    poses.first().copied()
}

/// A smooth motion through all poses. Pose `i` is reached at the time `i`.
///
/// `None` for times outside of the track, and if there are fewer than two poses.
pub fn through(poses: &[Motor], time: f64) -> Option<Motor> {
    let last = poses.len().checked_sub(1)?;
    let start = (time.max(0.0).floor() as usize).min(last.checked_sub(1)?);
    if !(0.0..=last as f64).contains(&time) {
        return None;
    }
    // The velocity in a pose: half of the screw from its neighbor before to the one
    // after.
    let velocity = |i: usize| {
        let (before, after) = (i.saturating_sub(1), (i + 1).min(last));
        let step = (poses[after] * poses[before].inverse()).log();
        step / (after - before) as f64
    };
    let [a, b] = [start, start + 1];
    let leaving = Motor::exp(velocity(a) / 3.0) * poses[a];
    let arriving = Motor::exp(velocity(b) / -3.0) * poses[b];
    bezier([poses[a], leaving, arriving, poses[b]], time - a as f64)
}
// ANCHOR_END: bezier

// ANCHOR: velocity
impl Line {
    /// Read as the velocity of a rigid motion: the velocity of a point that takes part.
    ///
    /// The direction is the angular velocity, and the moment is the velocity of the
    /// origin.
    pub fn velocity_of(self, point: Vector3) -> Vector3 {
        self.moment + self.direction.cross(point)
    }
}
// ANCHOR_END: velocity

// ANCHOR: spline
/// A pose with the velocity `V`, for which `Ṁ = -½ V M`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moving {
    /// Where the body is.
    pub pose: Motor,
    /// Its velocity, as a sum of lines.
    pub velocity: Line,
}

/// A motion near all poses, whose velocity and acceleration have no jumps. The unit of
/// time is the step between two poses.
///
/// `None` for times before the second or after the last but one of the poses, and if
/// there are fewer than four.
pub fn spline(poses: &[Motor], time: f64) -> Option<Moving> {
    let last = poses.len().checked_sub(3)?;
    if !(1.0..=last as f64 + 1.0).contains(&time) {
        return None;
    }
    let first = (time as usize - 1).min(last.checked_sub(1)?);
    let u = time - (first + 1) as f64;
    // How much of the three steps between four neighbors has been made, and how fast.
    let made = [
        (5.0 + u * (3.0 + u * (u - 3.0))) / 6.0,
        (1.0 + u * (3.0 + u * (3.0 - 2.0 * u))) / 6.0,
        u * u * u / 6.0,
    ];
    let rates = [
        (3.0 + u * (3.0 * u - 6.0)) / 6.0,
        (3.0 + u * (6.0 - 6.0 * u)) / 6.0,
        u * u / 2.0,
    ];
    let start = Moving {
        pose: poses[first],
        velocity: Line::default(),
    };
    let steps = poses[first..first + 4].windows(2);
    let steps = steps.map(|pair| (pair[1] * pair[0].inverse()).log());
    let motion = steps.zip(made).zip(rates);
    Some(motion.fold(start, |motion, ((step, made), rate)| {
        let part = Motor::exp(step * made);
        Moving {
            pose: part * motion.pose,
            velocity: part.apply(motion.velocity) + step * rate,
        }
    }))
}
// ANCHOR_END: spline

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::random::Random;
    use crate::space::Rotor3;

    fn pose(random: &mut Random) -> Motor {
        let rotor = Rotor3::exp(random.vector3().plane() * 0.1);
        Motor::from_parts(rotor, random.vector3())
    }

    #[test]
    fn the_straight_way_is_straight() {
        let mut random = Random::new(60);
        let ends = [pose(&mut random), pose(&mut random)];
        let point = random.vector3();
        assert_close!(straight(ends, point, 0.0), ends[0]);
        assert_close!(straight(ends, point, 1.0), ends[1]);
        let [a, b] = ends.map(|end| end.place(point));
        let quarter = straight(ends, point, 0.25).place(point);
        assert_close!(quarter, a * 0.75 + b * 0.25);
    }

    // ANCHOR: invariant
    #[test]
    fn screws_do_not_depend_on_frames() {
        let mut random = Random::new(61);
        let poses: Vec<Motor> = (0..6).map(|_| pose(&mut random)).collect();
        // Another frame for the world, and another one for the tool.
        let (world, tool) = (pose(&mut random), pose(&mut random));
        let others: Vec<Motor> = poses.iter().map(|&m| world * m * tool).collect();
        for time in [1.0, 1.3, 2.0, 2.9, 3.6, 4.0] {
            let track = through(&poses, time).expect("inside of the track");
            assert_close!(through(&others, time), Some(world * track * tool));
            let smooth = spline(&poses, time).expect("inside of the track");
            let other = spline(&others, time).expect("inside of the track");
            assert_close!(other.pose, world * smooth.pose * tool);
            let difference = other.velocity - world.apply(smooth.velocity);
            assert!(difference.direction.length() < 1e-9);
            assert!(difference.moment.length() < 1e-9);
        }
    }
    // ANCHOR_END: invariant

    #[test]
    fn velocities_are_derivatives_and_have_no_jumps() {
        let mut random = Random::new(62);
        let poses: Vec<Motor> = (0..7).map(|_| pose(&mut random)).collect();
        let place = Vector3::new(1.0, -2.0, 0.5);
        let h = 1e-5;
        for time in [1.4, 2.0, 2.7, 3.0, 4.2] {
            let at = |t: f64| spline(&poses, t).expect("inside of the track");
            let now = at(time);
            let speed = (at(time + h).pose.place(place)
                - at(time - h).pose.place(place))
                / (2.0 * h);
            let expected = now.velocity.velocity_of(now.pose.place(place));
            assert!((speed - expected).length() < 1e-5);
            // The acceleration on both sides.
            let change = |a: f64, b: f64| (at(b).velocity - at(a).velocity) / (b - a);
            let (before, after) = (change(time - h, time), change(time, time + h));
            assert!((after - before).direction.length() < 1e-2);
            assert!((after - before).moment.length() < 1e-2);
        }
        // The other curve reaches all poses, with a velocity without jumps.
        for (i, &pose) in poses.iter().enumerate() {
            assert_close!(through(&poses, i as f64), Some(pose));
        }
        for time in [1.0, 2.0, 5.0] {
            let at = |t: f64| through(&poses, t).expect("inside").place(place);
            let (before, after) = (at(time) - at(time - h), at(time + h) - at(time));
            assert!(((after - before) / h).length() < 1e-2);
        }
        assert_eq!(through(&poses, 6.5), None);
        assert_eq!(spline(&poses, 0.5), None);
        assert_eq!(through(&poses[..1], 0.0), None);
    }

    #[test]
    fn a_blend_of_two_close_motions_is_nearly_a_screw() {
        let mut random = Random::new(63);
        let start = pose(&mut random);
        let step = Motor::exp(Line::through(Vector3::E1, Vector3::E3) * 0.1);
        let end = step * start;
        let screw = start.interpolate(end, 0.5);
        assert_close!(Motor::blend([(1.0, start), (1.0, end)]), Some(screw));
        // M and -M are the same motion.
        let half = Motor::exp(Line::through(Vector3::E1, Vector3::E3) * 6.0);
        let negative = half
            * half
            * step
            * Motor::exp(
                Line::through(Vector3::E1, Vector3::E3)
                    * (std::f64::consts::TAU - 12.0),
            )
            * start;
        assert_close!(Motor::blend([(1.0, start), (1.0, negative)]), Some(screw));
        assert_eq!(Motor::blend([]), None);
    }

    #[test]
    fn a_track_along_a_screw_stays_on_it() {
        let axis =
            Line::through(Vector3::new(1.0, 0.5, 0.0), Vector3::new(0.1, 0.2, 0.3));
        let poses: Vec<_> = (0..6).map(|i| Motor::exp(axis * f64::from(i))).collect();
        for time in [0.0, 0.4, 1.5, 2.3, 4.9, 5.0] {
            assert_close!(through(&poses, time), Some(Motor::exp(axis * time)));
        }
        assert_eq!(through(&poses, 5.1), None);
        assert_eq!(through(&poses[..1], 0.0), None);
    }
}
