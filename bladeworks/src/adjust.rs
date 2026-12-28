//! Many unknowns at once: small steps toward the best guess (Volume 4, Chapter 12).

use std::array;

use crate::camera::Camera;
use crate::dual::Dual;
use crate::least_squares::LeastSquares;
use crate::rigid::Line;
use crate::space::Vector3;

// ANCHOR: guess
/// Values for all the unknowns of a problem. They can be of any type, as long as one can
/// make small steps with plain numbers.
pub trait Guess: Sized {
    /// Linear equations for the best small step. The values on their right sides are the
    /// errors that are left.
    ///
    /// `None` if the guess makes no sense, for example with a point behind a camera.
    fn equations(&self) -> Option<LeastSquares>;

    /// The guess after a small step.
    fn after(&self, step: &[f64]) -> Self;
}
// ANCHOR_END: guess

// ANCHOR: minimize
/// Makes the sum of the squared errors as small as possible: the method of Levenberg and
/// Marquardt.
///
/// Returns the best guess, and the sum at the start and after every step. `None` if the
/// start makes no sense.
pub fn minimize<G: Guess>(start: G) -> Option<(G, Vec<f64>)> {
    let mut guess = start;
    let mut equations = guess.equations()?;
    let mut sums = vec![equations.squares()];
    let mut share = 1e-3;
    while share < 1e10 && sums.len() < 200 {
        let sum = equations.squares();
        let attempt = equations.held(share).solve(0.0).and_then(|step| {
            let next = guess.after(&step);
            Some((next.equations()?, next))
        });
        match attempt {
            Some((new, next)) if new.squares() < sum => {
                (equations, guess) = (new, next);
                sums.push(equations.squares());
                share *= 0.1;
                if equations.squares() > (1.0 - 1e-9) * sum {
                    break;
                }
            }
            // A step that makes things worse is not made. The next one is more careful.
            _ => share *= 10.0,
        }
    }
    Some((guess, sums))
}
// ANCHOR_END: minimize

// ANCHOR: slopes
/// The six simple motions: turns about the three axes, and shifts along them.
pub fn simple_motions() -> [Line; 6] {
    let axes = [Vector3::E1, Vector3::E2, Vector3::E3];
    let none = Vector3::default();
    let turns = axes.map(|direction| Line {
        direction,
        moment: none,
    });
    let shifts = axes.map(|moment| Line {
        direction: none,
        moment,
    });
    array::from_fn(|i| if i < 3 { turns[i] } else { shifts[i - 3] })
}

/// How fast the image of a point moves if the point has this velocity.
pub fn image_velocity(camera: &Camera, point: Vector3, velocity: Vector3) -> [f64; 2] {
    let camera_from_world = camera.pose.inverse();
    let place: [f64; 3] = camera_from_world.place(point).into();
    let slope: [f64; 3] = camera_from_world.rotate(velocity).into();
    let moving = array::from_fn(|i| Dual {
        value: place[i],
        slope: slope[i],
    });
    camera.pixel(moving).map(|coordinate| coordinate.slope)
}
// ANCHOR_END: slopes

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plane::Vector2;
    use crate::random::Random;
    use crate::rigid::Motor;
    use crate::space::Rotor3;

    /// A camera with an unknown pose, and points with known places.
    struct Pose<'a> {
        camera: Camera,
        seen: &'a [(Vector3, Vector2)],
    }

    impl Guess for Pose<'_> {
        fn equations(&self) -> Option<LeastSquares> {
            let mut equations = LeastSquares::new(6);
            for &(point, pixel) in self.seen {
                let rest = pixel - self.camera.project(point.into())?;
                // If the camera moves, the points seem to move the opposite way.
                let slopes = simple_motions().map(|m| {
                    image_velocity(&self.camera, point, -m.velocity_of(point))
                });
                for (axis, value) in [rest.x, rest.y].into_iter().enumerate() {
                    let terms: Vec<_> =
                        slopes.iter().map(|s| s[axis]).enumerate().collect();
                    equations.add(&terms, value);
                }
            }
            Some(equations)
        }

        fn after(&self, step: &[f64]) -> Self {
            let motion = simple_motions()
                .into_iter()
                .zip(step)
                .fold(Line::default(), |sum, (motion, &x)| sum + motion * x);
            let pose = Motor::exp(motion) * self.camera.pose;
            Self {
                camera: Camera {
                    pose,
                    ..self.camera
                },
                ..*self
            }
        }
    }

    #[test]
    fn a_camera_finds_its_pose() {
        let mut random = Random::new(120);
        for _ in 0..20 {
            let turn = Rotor3::exp(random.vector3().plane() * 0.05);
            let exact = Camera {
                pose: Motor::from_parts(turn, random.vector3() * 0.1),
                focal: 800.0,
                middle: Vector2::new(320.0, 240.0),
            };
            let seen: Vec<_> = (0..8)
                .filter_map(|_| {
                    let point = random.vector3() * 0.2 + Vector3::E3 * 8.0;
                    Some((point, exact.project(point.into())?))
                })
                .collect();
            let wrong = Rotor3::exp(random.vector3().plane() * 0.01);
            let camera = Camera {
                pose: Motor::from_parts(wrong, random.vector3() * 0.05) * exact.pose,
                ..exact
            };
            let start = Pose {
                camera,
                seen: &seen,
            };
            let (found, sums) = minimize(start).expect("the points are in front");
            assert!(sums.len() < 12, "{sums:?}");
            let rest = (found.camera.pose * exact.pose.inverse()).log();
            assert!(rest.direction.length() + rest.moment.length() < 1e-6);
        }
    }
}
