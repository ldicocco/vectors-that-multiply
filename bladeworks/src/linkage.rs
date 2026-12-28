//! Robot arms: chains of bodies that turn about lines (Volume 4, Chapter 9).

use std::array;

use crate::least_squares::LeastSquares;
use crate::mechanics::Inertia;
use crate::rigid::{Join, Line, Motor, Point};
use crate::space::Vector3;

// ANCHOR: arm
/// An arm with `N` joints, described in its home position, in which all angles are
/// zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm<const N: usize> {
    /// The axes of the joints, from the base to the tool: unit lines. A joint that
    /// slides has a line at infinity.
    pub axes: [Line; N],
    /// The pose of the tool.
    pub tool: Motor,
}

impl<const N: usize> Arm<N> {
    /// The motion of each link from its home position to where it is now.
    pub fn motions(&self, angles: [f64; N]) -> [Motor; N] {
        let mut motion = Motor::IDENTITY;
        array::from_fn(|i| {
            motion = motion * Motor::exp(self.axes[i] * angles[i]);
            motion
        })
    }

    /// The pose of the tool.
    pub fn pose(&self, angles: [f64; N]) -> Motor {
        let motions = self.motions(angles);
        motions
            .last()
            .map_or(self.tool, |&motion| motion * self.tool)
    }

    /// Where the axes are now. They are the columns of the Jacobian: the velocity of
    /// the tool is their sum, each multiplied by the rate of its joint.
    pub fn axes_now(&self, angles: [f64; N]) -> [Line; N] {
        let motions = self.motions(angles);
        // Its own joint does not move an axis.
        array::from_fn(|i| motions[i].apply(self.axes[i]))
    }
}
// ANCHOR_END: arm

// ANCHOR: reach
impl<const N: usize> Arm<N> {
    /// Angles for which the tool has the pose `goal`, found step by step from `start`.
    ///
    /// Returns the angles and the number of steps, or `None` if the search gets stuck.
    pub fn reach(&self, goal: Motor, start: [f64; N]) -> Option<([f64; N], u32)> {
        let mut angles = start;
        for step in 0..100 {
            let pose = self.pose(angles);
            // Seen from the tool, the moments are the velocities of the tool itself.
            let to_tool = Motor::translation(-pose.origin());
            let rest = to_tool.apply((goal * pose.inverse()).log());
            let error = rest.direction.length().max(rest.moment.length());
            if error < 1e-10 {
                return Some((angles, step));
            }
            // Six equations: the axes, turned by small angles, add up to the rest.
            let axes = self
                .axes_now(angles)
                .map(|axis| numbers(to_tool.apply(axis)));
            let mut equations = LeastSquares::new(N);
            for (row, value) in numbers(rest).into_iter().enumerate() {
                let terms: Vec<_> = (0..N).map(|i| (i, axes[i][row])).collect();
                equations.add(&terms, value);
            }
            // The damping disappears together with the error.
            let change = equations.solve(1e-3 * error.min(1.0).powi(2) + 1e-14)?;
            // Longer steps than half a radian would leave the range of the linear
            // equations.
            let largest = change.iter().fold(0.5_f64, |max, x| max.max(x.abs()));
            for (angle, change) in angles.iter_mut().zip(change) {
                *angle += change * 0.5 / largest;
            }
        }
        None
    }
}

/// The six numbers of a line.
fn numbers(line: Line) -> [f64; 6] {
    let ([a, b, c], [d, e, f]) = (line.direction.into(), line.moment.into());
    [a, b, c, d, e, f]
}
// ANCHOR_END: reach

// ANCHOR: link
/// The mass of a link, in the home position of the arm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    /// The mass.
    pub mass: f64,
    /// The inertia for turning about the center of mass.
    pub inertia: Inertia,
    /// The frame with the center of mass as its origin and the principal axes as its
    /// axes.
    pub frame: Motor,
}

impl Link {
    /// The momentum, a sum of lines, if the link has been moved by `motion` from its
    /// home and has the velocity `velocity`.
    pub fn momentum(&self, motion: Motor, velocity: Line) -> Line {
        let frame = motion * self.frame;
        // In its own frame, turning and moving do not mix.
        let own = frame.inverse().apply(velocity);
        let spin = self.inertia.momentum(own.direction.plane()).dual();
        frame.apply(Line {
            direction: own.moment * self.mass,
            moment: spin,
        })
    }
}

/// The angles of an arm, with their first and second derivatives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Movement<const N: usize> {
    /// The angles of the joints.
    pub angles: [f64; N],
    /// How fast they grow.
    pub rates: [f64; N],
    /// How fast the rates grow.
    pub accelerations: [f64; N],
}
// ANCHOR_END: link

// ANCHOR: torques
impl<const N: usize> Arm<N> {
    /// The torques that the motors in the joints need for a movement: the method of
    /// Newton and Euler. `load` is the force on the tool from outside, a line.
    pub fn torques(
        &self,
        links: &[Link; N],
        movement: &Movement<N>,
        gravity: Vector3,
        load: Line,
    ) -> [f64; N] {
        let motions = self.motions(movement.angles);
        let axes = self.axes_now(movement.angles);
        // Outward: the velocity and the acceleration of each link, and the force it
        // needs.
        let (mut velocity, mut acceleration) = (Line::default(), Line::default());
        let needed: [Line; N] = array::from_fn(|i| {
            let (rate, axis) = (movement.rates[i], axes[i]);
            velocity += axis * rate;
            // The axis itself is carried along by the links before it.
            acceleration += axis * movement.accelerations[i];
            acceleration += axis.commutator(velocity) * rate;
            let (link, motion) = (&links[i], motions[i]);
            let momentum = link.momentum(motion, velocity);
            let change =
                link.momentum(motion, acceleration) + momentum.commutator(velocity);
            let center = Point::from((motion * link.frame).origin());
            change - center.join(Point::direction(gravity * link.mass))
        });
        // Inward: each joint carries what is behind it.
        let mut force = -load;
        let mut torques = [0.0; N];
        for i in (0..N).rev() {
            force += needed[i];
            torques[i] = axes[i].vee(force);
        }
        torques
    }

    /// The kinetic energy of all links.
    pub fn energy(&self, links: &[Link; N], angles: [f64; N], rates: [f64; N]) -> f64 {
        let motions = self.motions(angles);
        let axes = self.axes_now(angles);
        let mut velocity = Line::default();
        let parts = links.iter().zip(motions).zip(axes).zip(rates);
        parts
            .map(|(((link, motion), axis), rate)| {
                velocity += axis * rate;
                0.5 * velocity.vee(link.momentum(motion, velocity))
            })
            .sum()
    }
}
// ANCHOR_END: torques

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::path::Moving;
    use crate::random::Random;
    use crate::space::Rotor3;

    /// Six axes in general position.
    fn arm(random: &mut Random) -> Arm<6> {
        let mut line = |_| {
            let direction = random.vector3().normalized().unwrap_or(Vector3::E1);
            Line::through(random.vector3() * 0.1, direction)
        };
        Arm {
            axes: array::from_fn(&mut line),
            tool: Motor::translation(Vector3::new(1.0, 0.5, 2.0)),
        }
    }

    fn links(random: &mut Random) -> [Link; 6] {
        array::from_fn(|_| Link {
            mass: random.between(1.0, 5.0),
            inertia: Inertia::of_box(2.0, [0.3, 0.5, 0.9]),
            frame: Motor::from_parts(
                Rotor3::exp(random.vector3().plane() * 0.1),
                random.vector3() * 0.1,
            ),
        })
    }

    #[test]
    fn the_velocity_of_the_tool_is_a_sum_of_lines() {
        let mut random = Random::new(71);
        let arm = arm(&mut random);
        for _ in 0..20 {
            let angles: [f64; 6] = array::from_fn(|_| random.between(-3.0, 3.0));
            let rates: [f64; 6] = array::from_fn(|_| random.between(-1.0, 1.0));
            let axes = arm.axes_now(angles).into_iter().zip(rates);
            let now = Moving {
                pose: arm.pose(angles),
                velocity: axes.map(|(axis, w)| axis * w).sum(),
            };
            let h = 1e-5;
            let later = |h: f64| arm.pose(array::from_fn(|i| angles[i] + h * rates[i]));
            let point = random.vector3();
            let speed = (later(h).place(point) - later(-h).place(point)) / (2.0 * h);
            let expected = now.velocity.velocity_of(now.pose.place(point));
            assert!((speed - expected).length() < 1e-6);
        }
    }

    #[test]
    fn the_arm_finds_poses_it_can_reach() {
        let mut random = Random::new(72);
        let arm = arm(&mut random);
        let mut found = 0;
        for _ in 0..50 {
            let angles: [f64; 6] = array::from_fn(|_| random.between(-1.0, 1.0));
            let goal = arm.pose(angles);
            if let Some((angles, _)) = arm.reach(goal, [0.0; 6]) {
                let rest = (goal * arm.pose(angles).inverse()).log();
                assert!(rest.direction.length() < 1e-8);
                assert!(rest.moment.length() < 1e-8);
                found += 1;
            }
        }
        assert!(found > 40, "{found}");
    }

    // ANCHOR: energy
    #[test]
    fn the_power_of_the_joints_is_the_change_of_the_energy() {
        let mut random = Random::new(73);
        let (arm, links) = (arm(&mut random), links(&mut random));
        let gravity = Vector3::new(0.0, 0.0, -9.81);
        for _ in 0..20 {
            let mut numbers = || array::from_fn(|_| random.between(-2.0, 2.0));
            let movement: Movement<6> = Movement {
                angles: numbers(),
                rates: numbers(),
                accelerations: numbers(),
            };
            // Kinetic and potential energy a little later or earlier.
            let energy = |t: f64| {
                let rate = |i: usize| movement.rates[i] + movement.accelerations[i] * t;
                let angle = |i: usize| {
                    movement.angles[i]
                        + t * (movement.rates[i] + 0.5 * t * movement.accelerations[i])
                };
                let (angles, rates) = (array::from_fn(angle), array::from_fn(rate));
                let motions = arm.motions(angles).into_iter().zip(&links);
                let potential: f64 = motions
                    .map(|(motion, link)| {
                        -link.mass * gravity.dot((motion * link.frame).origin())
                    })
                    .sum();
                arm.energy(&links, angles, rates) + potential
            };
            let torques = arm.torques(&links, &movement, gravity, Line::default());
            let power: f64 =
                torques.iter().zip(movement.rates).map(|(t, w)| t * w).sum();
            let h = 1e-4;
            let change = (energy(h) - energy(-h)) / (2.0 * h);
            assert!((power - change).abs() < 1e-3, "{power} and {change}");
        }
        // A force on the tool of an arm at rest: torque times angle is force times way.
        let angles = [0.3, -0.5, 0.8, 0.1, -0.7, 0.4];
        let still = Movement {
            angles,
            rates: [0.0; 6],
            accelerations: [0.0; 6],
        };
        let push = Vector3::new(3.0, -2.0, 5.0);
        let at = arm.pose(angles).origin();
        let load = Point::from(at).join(Point::direction(push));
        let torques = arm.torques(&links, &still, Vector3::default(), load);
        for i in 0..6 {
            let mut moved = angles;
            moved[i] += 1e-6;
            let way = (arm.pose(moved).origin() - at) / 1e-6;
            assert!((torques[i] + push.dot(way)).abs() < 1e-4);
        }
        assert_close!(arm.energy(&links, angles, [0.0; 6]), 0.0);
    }
    // ANCHOR_END: energy

    // ANCHOR: lagrange
    #[test]
    fn the_torques_fulfill_the_equations_of_lagrange() {
        let mut random = Random::new(74);
        let (arm, links) = (arm(&mut random), links(&mut random));
        let none = Vector3::default();
        for _ in 0..20 {
            let mut numbers = || array::from_fn(|_| random.between(-2.0, 2.0));
            let movement: Movement<6> = Movement {
                angles: numbers(),
                rates: numbers(),
                accelerations: numbers(),
            };
            let torques = arm.torques(&links, &movement, none, Line::default());
            let Movement {
                angles,
                rates,
                accelerations,
            } = movement;
            for (i, torque) in torques.into_iter().enumerate() {
                let changed = |mut list: [f64; 6], by: f64| {
                    list[i] += by;
                    list
                };
                // How the energy depends on the rate: the momentum of the joint.
                let momentum = |t: f64| {
                    let angles = array::from_fn(|k| {
                        angles[k] + t * (rates[k] + 0.5 * t * accelerations[k])
                    });
                    let rates = array::from_fn(|k| rates[k] + t * accelerations[k]);
                    let [more, less] = [1.0, -1.0]
                        .map(|by| arm.energy(&links, angles, changed(rates, by)));
                    (more - less) / 2.0
                };
                let h = 1e-4;
                let change = (momentum(h) - momentum(-h)) / (2.0 * h);
                let [more, less] =
                    [h, -h].map(|by| arm.energy(&links, changed(angles, by), rates));
                let slope = (more - less) / (2.0 * h);
                assert!((torque - (change - slope)).abs() < 1e-3, "{i}: {torque}");
            }
        }
    }
    // ANCHOR_END: lagrange
}
