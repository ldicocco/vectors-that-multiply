//! Cameras and rays (Volume 4, Chapter 6).

use crate::plane::Vector2;
use crate::rigid::{Join, Line, Meet, Motor, Plane, Point};
use crate::scalar::Real;
use crate::space::Vector3;

// ANCHOR: camera
/// A camera without a lens: light passes through one point onto a plane.
///
/// In its own frame, the camera is at the origin and looks along `e3`. In the image,
/// `e1` points to the right and `e2` down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// The motion from the camera's frame to the world.
    pub pose: Motor,
    /// The distance between the point and the image plane, in pixels.
    pub focal: f64,
    /// The pixel straight ahead.
    pub middle: Vector2,
}

impl Camera {
    /// The point through which all light passes.
    pub fn center(&self) -> Point {
        self.pose.apply(Point::new(0.0, 0.0, 0.0))
    }

    /// The image plane, at the distance 1 in front of the center.
    pub fn image_plane(&self) -> Plane {
        self.pose.apply(Plane::new(Vector3::E3, -1.0))
    }

    /// The place of a point in the image plane, `(C ∨ X) ∧ π`.
    pub fn shadow(&self, point: Point) -> Point {
        self.image_plane().meet(self.center().join(point))
    }

    /// The pixel in which a point appears, or `None` if it is not in front of the
    /// camera.
    pub fn project(&self, point: Point) -> Option<Vector2> {
        // The formula cannot tell front from back, because a line has two ends.
        let ahead = self.pose.apply(Plane::new(Vector3::E3, 0.0)).height(point);
        let place = self.pose.inverse().apply(self.shadow(point)).position()?;
        (ahead > 0.0).then(|| self.pixel([place.x, place.y, 1.0]).into())
    }

    /// The pixel of a point given in the camera's frame, for any type of numbers.
    pub fn pixel<T: Real>(&self, [x, y, z]: [T; 3]) -> [T; 2] {
        let focal = T::from(self.focal);
        [
            focal * x / z + T::from(self.middle.x),
            focal * y / z + T::from(self.middle.y),
        ]
    }
    // ANCHOR_END: camera

    // ANCHOR: ray
    /// The ray from the center through a pixel, with a direction of length 1.
    pub fn ray(&self, pixel: Vector2) -> Ray {
        let Vector2 { x, y } = (pixel - self.middle) / self.focal;
        let ahead = Vector3::new(x, y, 1.0);
        Ray {
            origin: self.pose.origin(),
            direction: self.pose.rotate(ahead / ahead.length()),
        }
    }
    // ANCHOR_END: ray

    // ANCHOR: matrix
    /// The 3×4 matrix of computer vision: from a point to a pixel, up to a factor.
    pub fn matrix(&self) -> [[f64; 4]; 3] {
        let [right, down, ahead] = self.pose.inverse().to_matrix();
        let row = |axis: [f64; 4], middle: f64| {
            std::array::from_fn(|i| self.focal * axis[i] + middle * ahead[i])
        };
        [row(right, self.middle.x), row(down, self.middle.y), ahead]
    }
    // ANCHOR_END: matrix
}

// ANCHOR: hits
/// A line with a beginning and a direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// Where the ray starts.
    pub origin: Vector3,
    /// Where it goes. The distances along the ray are in units of its length.
    pub direction: Vector3,
}

impl Ray {
    /// The complete line.
    pub fn line(self) -> Line {
        Line::through(self.origin, self.direction)
    }

    /// The point after a distance.
    pub fn at(self, distance: f64) -> Vector3 {
        self.origin + self.direction * distance
    }

    /// The distance to a plane, or `None` if the ray is parallel to it.
    ///
    /// Like all distances of this type, it is negative for what lies behind the origin.
    pub fn to_plane(self, plane: Plane) -> Option<f64> {
        let hit = plane.meet(self.line()).position()?;
        Some(self.distance_of(hit))
    }

    /// The distance to a triangle. The corners may have either orientation.
    pub fn to_triangle(self, [a, b, c]: [Vector3; 3]) -> Option<f64> {
        // On which side of each edge does the ray pass?
        let line = self.line();
        let side = |p: Vector3, q: Vector3| line.vee(Point::from(p).join(q.into()));
        let [u, v, w] = [side(b, c), side(c, a), side(a, b)];
        let inside = (u > 0.0 && v > 0.0 && w > 0.0) || (u < 0.0 && v < 0.0 && w < 0.0);
        // The three numbers are the weights of the corners in the point that is hit.
        let hit = || (a * u + b * v + c * w) / (u + v + w);
        inside.then(|| self.distance_of(hit()))
    }

    /// The distances at which the ray enters and leaves a sphere.
    pub fn to_sphere(self, center: Vector3, radius: f64) -> Option<[f64; 2]> {
        let to_center = center - self.origin;
        let square = self.direction.length_squared();
        let nearest = to_center.dot(self.direction) / square;
        let miss = to_center - self.direction * nearest;
        let half = (radius * radius - miss.length_squared()) / square;
        (half >= 0.0).then(|| [nearest - half.sqrt(), nearest + half.sqrt()])
    }

    /// The distance along the ray to a point on it.
    fn distance_of(self, point: Vector3) -> f64 {
        (point - self.origin).dot(self.direction) / self.direction.length_squared()
    }
}
// ANCHOR_END: hits

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::Cga3;
    use crate::random::Random;
    use crate::space::Rotor3;
    use crate::{Multivector, assert_close};

    fn camera(random: &mut Random) -> Camera {
        let rotor = Rotor3::exp(random.vector3().plane() * 0.3);
        Camera {
            pose: Motor::from_parts(rotor, random.vector3()),
            focal: 800.0,
            middle: Vector2::new(320.0, 240.0),
        }
    }

    #[test]
    fn join_and_meet_agree_with_the_matrix() {
        let mut random = Random::new(53);
        let mut seen = 0;
        for _ in 0..500 {
            let (camera, point) = (camera(&mut random), random.vector3());
            let [u, v, w] = camera
                .matrix()
                .map(|[a, b, c, d]| a * point.x + b * point.y + c * point.z + d);
            let pixel = camera.project(point.into());
            assert_eq!(pixel.is_some(), w > 0.0);
            if let Some(pixel) = pixel {
                seen += 1;
                assert!((pixel - Vector2::new(u / w, v / w)).length() < 1e-6);
                let ray = camera.ray(pixel);
                let miss = ray.line().join(Point::from(point)).normal.length();
                assert!(miss < 1e-9, "the ray goes back to the point: {miss}");
            }
        }
        assert!(seen > 100);
    }

    #[test]
    fn a_ray_hits_a_triangle_where_it_hits_its_plane() {
        let mut random = Random::new(54);
        let mut hits = 0;
        for _ in 0..2000 {
            let ray = Ray {
                origin: random.vector3(),
                direction: random.vector3(),
            };
            let corners = [(); 3].map(|()| random.vector3());
            let [a, b, c] = corners;
            let plane = Point::from(a).join(Point::from(b)).join(Point::from(c));
            let distance = ray.to_plane(plane).expect("not parallel");
            // The ordinary test: are the three areas around the point equally oriented?
            let hit = ray.at(distance);
            let area = |p: Vector3, q: Vector3| {
                (p - hit).wedge(q - hit).inner((b - a).wedge(c - a)) > 0.0
            };
            let inside = area(a, b) && area(b, c) && area(c, a);
            let found = ray.to_triangle(corners);
            assert_eq!(found.is_some(), inside);
            assert_eq!(ray.to_triangle([b, a, c]).is_some(), inside);
            if let Some(found) = found {
                hits += 1;
                assert!((found - distance).abs() < 1e-7 * distance.abs().max(1.0));
            }
        }
        assert!(hits > 100);
    }

    // ANCHOR: conformal
    #[test]
    fn conformal_algebra_finds_the_same_points_of_a_sphere() {
        type M = Multivector<Cga3>;
        let mut random = Random::new(55);
        let mut hits = 0;
        for _ in 0..200 {
            let ray = Ray {
                origin: random.vector3(),
                direction: random.vector3(),
            };
            let (center, radius) = (random.vector3(), random.between(1.0, 8.0));
            // The ray as the line in which two planes meet.
            let across = random.vector3().cross(ray.direction);
            let planes = [across, across.cross(ray.direction)].map(|normal| {
                let normal = normal / normal.length();
                M::plane(normal, normal.dot(ray.origin))
            });
            let pair = M::sphere(center, radius).wedge(planes[0]).wedge(planes[1]);
            let Some([near, far]) = ray.to_sphere(center, radius) else {
                assert_eq!(pair.points(), None);
                continue;
            };
            hits += 1;
            let mut found = pair.points().expect("two points").map(Vector3::from);
            let along = |p: &Vector3| p.dot(ray.direction);
            found.sort_by(|p, q| along(p).total_cmp(&along(q)));
            assert!((found[0] - ray.at(near)).length() < 1e-6);
            assert!((found[1] - ray.at(far)).length() < 1e-6);
        }
        assert!(hits > 20);
    }
    // ANCHOR_END: conformal

    #[test]
    fn points_at_infinity_have_an_image() {
        let mut random = Random::new(56);
        let camera = camera(&mut random);
        let direction = camera.pose.rotate(Vector3::new(0.3, -0.2, 1.0));
        let vanishing = camera.project(Point::direction(direction));
        let vanishing = vanishing.expect("ahead of the camera");
        assert_close!(vanishing, Vector2::new(320.0 + 240.0, 240.0 - 160.0));
    }
}
