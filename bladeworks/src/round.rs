//! Balls, distances and clearances (Volume 4, Chapter 11).

use crate::algebra::Cga3;
use crate::least_squares::LeastSquares;
use crate::multivector::Multivector;
use crate::space::Vector3;

// ANCHOR: ball
/// A ball, given by its center and its radius.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ball {
    /// The center.
    pub center: Vector3,
    /// The radius.
    pub radius: f64,
}

/// The sphere as a vector of conformal space.
impl From<Ball> for Multivector<Cga3> {
    fn from(ball: Ball) -> Self {
        Self::sphere(ball.center, ball.radius)
    }
}
// ANCHOR_END: ball

// ANCHOR: three
impl Ball {
    /// The two points in which the surfaces of three balls meet, with vectors only.
    ///
    /// `None` if they do not meet, or if the centers lie on a line.
    pub fn meet([a, b, c]: [Self; 3]) -> Option<[Vector3; 2]> {
        // Seen from the first center, the other two give two planes.
        let (u, v) = (b.center - a.center, c.center - a.center);
        let plane = |other: Self, way: Vector3| {
            0.5 * (a.radius * a.radius - other.radius * other.radius
                + way.length_squared())
        };
        let normal = u.cross(v);
        let square = normal.length_squared();
        // Where the planes meet the plane of the centers, and how far away from it.
        let foot =
            (v.cross(normal) * plane(b, u) + normal.cross(u) * plane(c, v)) / square;
        let height = (a.radius * a.radius - foot.length_squared()) / square;
        let middle = a.center + foot;
        let away = normal * height.max(0.0).sqrt();
        (height >= 0.0).then(|| [middle + away, middle - away])
    }
}
// ANCHOR_END: three

// ANCHOR: through
impl Ball {
    /// The ball whose surface passes close to all the points: the sum of the squares of
    /// `P · S` is the smallest.
    ///
    /// `None` if there are fewer than four, or if they lie in a plane. If they lie
    /// nearly in one, up to rounding errors, there may be an answer, but it means
    /// nothing.
    pub fn through(points: &[Vector3]) -> Option<Self> {
        // The numbers get smaller, and the errors too, if the origin is close.
        let origin = *points.first()?;
        let mut equations = LeastSquares::new(4);
        for &point in points {
            // P · S = 0, with S = c + s n∞ + n_o: a linear equation for c and s.
            let p = point - origin;
            let terms = [(0, p.x), (1, p.y), (2, p.z), (3, -1.0)];
            equations.add(&terms, 0.5 * p.length_squared());
        }
        let [x, y, z, s] = equations.solve(0.0)?.try_into().ok()?;
        let center = Vector3::new(x, y, z);
        let square = center.length_squared() - 2.0 * s;
        (square > 0.0).then(|| Self {
            center: origin + center,
            radius: square.sqrt(),
        })
    }
}
// ANCHOR_END: through

// ANCHOR: locate
/// The point whose distances from the centers are the radii, as well as possible, for
/// the sum of the squared errors of `X · S`.
///
/// `None` if the centers lie in a plane. As for [`Ball::through`], rounding errors can
/// hide that.
pub fn first_guess(beacons: &[Ball]) -> Option<Vector3> {
    let origin = beacons.first()?.center;
    let mut equations = LeastSquares::new(4);
    for ball in beacons {
        // X · S = 0, with X = x + s n∞ + n_o: the same equation, with exchanged roles.
        let c = ball.center - origin;
        let terms = [(0, c.x), (1, c.y), (2, c.z), (3, -1.0)];
        let square = c.length_squared() - ball.radius * ball.radius;
        equations.add(&terms, 0.5 * square);
    }
    let [x, y, z, _] = equations.solve(0.0)?.try_into().ok()?;
    Some(origin + Vector3::new(x, y, z))
}

/// The point near `start` whose distances from the centers are the radii, as well as
/// possible, for the sum of the squared errors of the *distances*.
pub fn locate(beacons: &[Ball], start: Vector3) -> Option<Vector3> {
    let mut place = start;
    for _ in 0..50 {
        let mut equations = LeastSquares::new(3);
        for ball in beacons {
            let way = place - ball.center;
            let d = way.normalized()?;
            let terms = [(0, d.x), (1, d.y), (2, d.z)];
            equations.add(&terms, ball.radius - way.length());
        }
        let step: [f64; 3] = equations.solve(0.0)?.try_into().ok()?;
        place += Vector3::from(step);
        if Vector3::from(step).length() < 1e-9 {
            return Some(place);
        }
    }
    None
}
// ANCHOR_END: locate

// ANCHOR: segments
/// The points of two segments that are closest to each other.
pub fn closest_points(first: [Vector3; 2], second: [Vector3; 2]) -> [Vector3; 2] {
    let ([a, b], [c, d]) = (first, second);
    let (u, v) = (b - a, d - c);
    let normal = u.cross(v);
    let square = normal.length_squared();
    // On the infinite lines, the shortest way is perpendicular to both.
    let s = (c - a).cross(v).dot(normal) / square;
    let t = (c - a).cross(u).dot(normal) / square;
    let is_inside = [s, t].iter().all(|x| (0.0..=1.0).contains(x));
    // If it ends outside of a segment, one of the four ends is involved. For parallel
    // lines, `s` and `t` mean nothing, so the ends always take part.
    let at_ends = [
        [a, on_segment(a, second)],
        [b, on_segment(b, second)],
        [on_segment(c, first), c],
        [on_segment(d, first), d],
    ];
    at_ends
        .into_iter()
        .chain(is_inside.then(|| [a + u * s, c + v * t]))
        .min_by(|[a, b], [c, d]| (*a - *b).length().total_cmp(&(*c - *d).length()))
        .unwrap_or([a, c])
}

/// The point of a segment that is closest to a given one.
pub fn on_segment(point: Vector3, [a, b]: [Vector3; 2]) -> Vector3 {
    let way = b - a;
    let square = way.length_squared().max(f64::MIN_POSITIVE);
    a + way * ((point - a).dot(way) / square).clamp(0.0, 1.0)
}
// ANCHOR_END: segments

// ANCHOR: triangle
/// The point of a triangle that is closest to a given one.
pub fn on_triangle(point: Vector3, [a, b, c]: [Vector3; 3]) -> Vector3 {
    let sides = [[a, b], [b, c], [c, a]];
    let normal = (b - a).cross(c - a);
    // Seen along the normal, the point is to the left of all three sides.
    let is_left = |[p, q]: [Vector3; 2]| (q - p).cross(point - p).dot(normal) >= 0.0;
    if normal.length_squared() > 0.0 && sides.into_iter().all(is_left) {
        return point - normal * ((point - a).dot(normal) / normal.length_squared());
    }
    sides
        .map(|side| on_segment(point, side))
        .into_iter()
        .min_by(|p, q| (*p - point).length().total_cmp(&(*q - point).length()))
        .unwrap_or(a)
}
// ANCHOR_END: triangle

// ANCHOR: capsule
/// All points that are not farther than `radius` from a segment: a bar with round ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capsule {
    /// The ends of the segment.
    pub ends: [Vector3; 2],
    /// The largest distance from it.
    pub radius: f64,
}

impl Capsule {
    /// The width of the gap between two capsules. It is negative if they overlap.
    pub fn clearance(self, other: Self) -> f64 {
        let [a, b] = closest_points(self.ends, other.ends);
        (a - b).length() - self.radius - other.radius
    }
}
// ANCHOR_END: capsule

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approx::Approx;
    use crate::random::Random;

    #[test]
    fn three_balls_meet_as_in_conformal_space() {
        let mut random = Random::new(110);
        let mut met = 0;
        for _ in 0..500 {
            let balls: [Ball; 3] = std::array::from_fn(|_| Ball {
                center: random.vector3() * 0.5,
                radius: random.between(3.0, 8.0),
            });
            let [a, b, c] = balls.map(Multivector::<Cga3>::from);
            let pair = a.wedge(b).wedge(c).points();
            let found = Ball::meet(balls);
            assert_eq!(pair.is_some(), found.is_some());
            let (Some(pair), Some(found)) = (pair, found) else {
                continue;
            };
            met += 1;
            let [p, q] = pair.map(Vector3::from);
            let [r, s] = found;
            let straight = p.deviation(&r).max(q.deviation(&s));
            let crossed = p.deviation(&s).max(q.deviation(&r));
            assert!(straight.min(crossed) < 1e-6, "{pair:?} and {found:?}");
        }
        assert!(met > 100);
    }

    #[test]
    fn exact_measurements_give_the_exact_place() {
        let mut random = Random::new(111);
        for _ in 0..100 {
            let place = random.vector3();
            let beacons: [Ball; 5] = std::array::from_fn(|_| {
                let center = random.vector3();
                let radius = (center - place).length();
                Ball { center, radius }
            });
            let guess = first_guess(&beacons).expect("not in a plane");
            assert!(guess.deviation(&place) < 1e-6);
            let found = locate(&beacons, guess).expect("close already");
            assert!(found.deviation(&place) < 1e-9);
            // The other way round: a ball through points.
            let points = beacons.map(|b| place + (b.center - place) * (3.0 / b.radius));
            let ball = Ball::through(&points).expect("not in a plane");
            assert!(ball.center.deviation(&place) < 1e-6);
            assert!((ball.radius - 3.0).abs() < 1e-6);
        }
        let flat = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (2.0, 1.0)];
        assert_eq!(
            Ball::through(&flat.map(|(x, y)| Vector3::new(x, y, 0.0))),
            None
        );
    }

    #[test]
    fn no_other_point_of_the_triangle_is_closer() {
        let mut random = Random::new(113);
        for _ in 0..1000 {
            let face = std::array::from_fn(|_| random.vector3());
            let point = random.vector3();
            let best = (on_triangle(point, face) - point).length();
            let [a, b, c] = face;
            for _ in 0..30 {
                let (s, t) = (random.between(0.0, 1.0), random.between(0.0, 1.0));
                let other = a + (b - a) * (s * (1.0 - t)) + (c - a) * (s * t);
                assert!(best <= (other - point).length() + 1e-9);
            }
        }
    }

    // ANCHOR: test
    #[test]
    fn no_other_points_of_the_segments_are_closer() {
        let mut random = Random::new(112);
        for round in 0..2000 {
            let mut point = || random.vector3();
            let [a, b, mut c, mut d] = [point(), point(), point(), point()];
            // Parallel segments, where the lines have no unique answer. Some of them
            // lie on the same line, up to rounding.
            if round % 4 < 2 {
                if round % 4 == 0 {
                    c = a + (b - a) * (c.x / 5.0);
                }
                d = c + (b - a) * 0.7;
            }
            let [p, q] = closest_points([a, b], [c, d]);
            let best = (p - q).length();
            assert!((p - on_segment(p, [a, b])).length() < 1e-9);
            assert!((q - on_segment(q, [c, d])).length() < 1e-9);
            for i in 0..=20 {
                let along = a + (b - a) * (f64::from(i) / 20.0);
                let distance = (along - on_segment(along, [c, d])).length();
                assert!(best <= distance + 1e-9);
            }
        }
    }
    // ANCHOR_END: test

    #[test]
    fn a_ball_through_noisy_points_has_the_mean_square_as_radius() {
        // Points at the distances 2.9 and 3.1, in opposite directions.
        let points: Vec<_> = [Vector3::E1, Vector3::E2, Vector3::E3]
            .into_iter()
            .flat_map(|e| [2.9, 3.1, -2.9, -3.1].map(|r| e * r))
            .collect();
        let ball = Ball::through(&points).expect("not in a plane");
        assert!(ball.center.length() < 1e-9);
        let expected = ((2.9_f64.powi(2) + 3.1_f64.powi(2)) / 2.0).sqrt();
        assert!((ball.radius - expected).abs() < 1e-9);
    }

    #[test]
    fn the_closest_point_belongs_to_the_triangle() {
        let mut random = Random::new(113);
        for _ in 0..1000 {
            let face = std::array::from_fn(|_| random.vector3());
            let found = on_triangle(random.vector3(), face);
            assert!(on_triangle(found, face).deviation(&found) < 1e-9);
        }
    }

    #[test]
    fn the_clearance_does_not_contain_the_radii() {
        let bar = |z: f64, radius| Capsule {
            ends: [Vector3::new(-1.0, 0.0, z), Vector3::new(1.0, 0.0, z)],
            radius,
        };
        let gap = bar(0.0, 0.5).clearance(bar(3.0, 0.25));
        assert!((gap - 2.25).abs() < 1e-12);
    }
}
