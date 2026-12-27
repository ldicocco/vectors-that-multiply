//! Points, spheres, circles and similarities of space (Volume 1, Chapter 19).
//!
//! ```
//! use bladeworks::Multivector;
//! use bladeworks::algebra::Cga3;
//!
//! type M = Multivector<Cga3>;
//! // The dot product of two points is -½ times the square of their distance.
//! let (x, y) = (M::point([1.0, 0.0, 0.0]), M::point([1.0, 3.0, 4.0]));
//! assert_eq!(x.scalar_product(y), -12.5);
//! ```

use crate::algebra::{Cga3, G3};
use crate::blade::Blade;
use crate::multivector::Multivector;
use crate::scalar::Real;
use crate::space::Rotor3;
use crate::versor::Versor;

// ANCHOR: elements
/// Points, spheres and planes of conformal space, all of them vectors.
impl<T: Real> Multivector<Cga3, T> {
    /// The null vector `n_o = ½ (e5 - e4)`, the point at the origin.
    pub fn origin() -> Self {
        (Self::basis(4) - Self::basis(3)) * T::from(0.5)
    }

    /// The null vector `n_∞ = e4 + e5`, the point at infinity.
    pub fn infinity() -> Self {
        Self::basis(3) + Self::basis(4)
    }

    /// The point with these coordinates, `n_o + x + ½ x² n_∞`.
    pub fn point(position: impl Into<[T; 3]>) -> Self {
        let [e1, e2, e3] = [0, 1, 2].map(Self::basis);
        let [x, y, z] = position.into();
        let square = x * x + y * y + z * z;
        let vector = e1 * x + e2 * y + e3 * z;
        Self::origin() + vector + Self::infinity() * (T::from(0.5) * square)
    }

    /// The sphere with this center and radius, `C - ½ r² n_∞`.
    pub fn sphere(center: impl Into<[T; 3]>, radius: T) -> Self {
        Self::point(center) - Self::infinity() * (T::from(0.5) * radius * radius)
    }

    /// The plane `n · x = d` with the normal `n`, as the vector `n + d n_∞`.
    pub fn plane(normal: impl Into<[T; 3]>, distance: T) -> Self {
        let [e1, e2, e3] = [0, 1, 2].map(Self::basis);
        let [x, y, z] = normal.into();
        e1 * x + e2 * y + e3 * z + Self::infinity() * distance
    }

    /// The coordinates of a point, or `None` if it is infinitely far away.
    pub fn position(self) -> Option<[T; 3]> {
        let weight = -self.scalar_product(Self::infinity());
        let coordinate = |i| self[Blade::vector(i)] / weight;
        (weight != T::ZERO).then(|| [0, 1, 2].map(coordinate))
    }
}
// ANCHOR_END: elements

// ANCHOR: round
/// Measurements on a sphere `S`, a circle `S₁ ∧ S₂` or a pair of points `S₁ ∧ S₂ ∧ S₃`.
impl<T: Real> Multivector<Cga3, T> {
    /// The center, which is the mirror image of infinity. `None` for a plane or a line.
    pub fn center(self) -> Option<[T; 3]> {
        (self * Self::infinity() * self).grade(1).position()
    }

    /// The square of the radius. It is negative if the spheres do not meet, and `None`
    /// for a plane or a line.
    pub fn radius_squared(self) -> Option<T> {
        let weight = Self::infinity().contract(self).norm_squared();
        (weight != T::ZERO).then(|| self.norm_squared() / weight)
    }

    /// The two points in which three spheres or planes meet, from `S₁ ∧ S₂ ∧ S₃`.
    ///
    /// `None` if they do not meet, or if one of the points is infinitely far away.
    pub fn points(self) -> Option<[[T; 3]; 2]> {
        // The outer product X₁ ∧ X₂ of the two points, except for its weight.
        let pair = self.dual();
        let square = pair.scalar_product(pair);
        if square < T::ZERO {
            return None;
        }
        let root = Self::from(square.sqrt());
        let difference = Self::infinity().contract(pair);
        Some([
            ((pair - root) * difference).position()?,
            ((pair + root) * difference).position()?,
        ])
    }
}
// ANCHOR_END: round

// ANCHOR: motions
impl Versor<Cga3> {
    /// The translation by a vector, `1 - ½ t n_∞`.
    pub fn translation(by: impl Into<[f64; 3]>) -> Self {
        let shift = Multivector::<Cga3>::plane(by, 0.0);
        Self::exp(shift * Multivector::infinity())
    }

    /// The scaling by a positive factor, seen from the origin.
    pub fn scaling(factor: f64) -> Option<Self> {
        let plane = Multivector::infinity().wedge(Multivector::origin());
        (factor > 0.0).then(|| Self::exp(plane * factor.ln()))
    }
}

/// A rotation around the origin.
impl From<Rotor3> for Versor<Cga3> {
    fn from(rotor: Rotor3) -> Self {
        // The first three basis vectors are those of space, so the blades are the same.
        let rotor = Multivector::<G3>::from(Versor::<G3>::from(rotor));
        Self::from_checked(rotor.terms().collect())
    }
}
// ANCHOR_END: motions

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::random::Random;
    use crate::space::Vector3;

    type M = Multivector<Cga3>;

    fn near(random: &mut Random) -> Vector3 {
        random.vector3() / 5.0
    }

    fn place(point: M) -> Option<Vector3> {
        point.position().map(Vector3::from)
    }

    #[test]
    fn the_two_null_vectors() {
        let (o, n) = (M::origin(), M::infinity());
        assert_eq!((o * o, n * n), (M::zero(), M::zero()));
        assert_eq!(o.scalar_product(n), -1.0);
        assert_eq!(M::point([0.0; 3]), o);
        assert_eq!(n.position(), None);
    }

    #[test]
    fn dot_products_are_distances() {
        let mut random = Random::new(91);
        for _ in 0..100 {
            let [x, y, c, n] = std::array::from_fn(|_| near(&mut random));
            let r = random.between(0.1, 2.0);
            let (px, py) = (M::point(x), M::point(y));
            assert_close!(px * px, M::zero());
            assert_close!(px.scalar_product(py), -0.5 * (x - y).length_squared());
            let sphere = M::sphere(c, r);
            assert_close!(sphere * sphere, M::from(r * r));
            let inside = 0.5 * (r * r - (x - c).length_squared());
            assert_close!(px.scalar_product(sphere), inside);
            assert_close!(px.scalar_product(M::plane(n, r)), n.dot(x) - r);
            assert_close!(place(px * 7.0), Some(x));
        }
    }

    #[test]
    fn two_spheres_meet_in_a_circle() {
        let mut random = Random::new(92);
        for _ in 0..200 {
            let [a, b] = std::array::from_fn(|_| near(&mut random));
            let [r, s] = std::array::from_fn(|_| random.between(0.5, 2.0));
            let circle = M::sphere(a, r).wedge(M::sphere(b, s));
            // By hand: the circle lies across the line of the centers, at `x` along it.
            let distance = (b - a).length();
            let x = (distance * distance + r * r - s * s) / (2.0 * distance);
            assert_close!(circle.radius_squared(), Some(r * r - x * x));
            let center = circle.center().map(Vector3::from);
            assert_close!(center, Some(a + (b - a) * (x / distance)));
            // The sign of the square says whether the spheres meet.
            let meet = (r - s).abs() < distance && distance < r + s;
            assert_eq!((circle * circle).scalar() < 0.0, meet);
        }
        let line = M::plane([1.0, 0.0, 0.0], 1.0).wedge(M::plane([0.0, 1.0, 0.0], 0.0));
        assert_eq!((line.radius_squared(), line.center()), (None, None));
    }

    #[test]
    fn three_spheres_meet_in_two_points() {
        let mut random = Random::new(93);
        let mut found = 0;
        for _ in 0..200 {
            let centers: [_; 3] = std::array::from_fn(|_| near(&mut random));
            // Spheres around the centers through one point, so they do meet.
            let x = near(&mut random);
            let [a, b, c] = centers.map(|c| M::sphere(c, (x - c).length()));
            let pair = a.wedge(b).wedge(c);
            let Some(points) = pair.points() else {
                // The three centers and the point lie almost in one plane.
                let volume = (centers[1] - centers[0])
                    .wedge(centers[2] - centers[0])
                    .wedge(x - centers[0]);
                assert!(volume.xyz.abs() < 1e-3);
                continue;
            };
            found += 1;
            let points = points.map(Vector3::from);
            for point in points {
                for center in centers {
                    let error = (point - center).length() - (x - center).length();
                    assert!(error.abs() < 1e-6);
                }
            }
            let miss = points.map(|p| (p - x).length());
            assert!(miss[0].min(miss[1]) < 1e-5);
        }
        assert!(found > 190);
        let apart = [0.0, 5.0, 10.0].map(|x| M::sphere([x, 0.0, x * x], 1.0));
        assert_eq!(apart[0].wedge(apart[1]).wedge(apart[2]).points(), None);
    }

    #[test]
    fn a_sphere_passes_through_four_points() {
        let mut random = Random::new(94);
        for _ in 0..100 {
            let points: [_; 4] = std::array::from_fn(|_| near(&mut random));
            let one = M::from(1.0);
            let sphere = points.map(M::point).into_iter().fold(one, M::wedge).dual();
            let (Some(center), Some(square)) =
                (sphere.center(), sphere.radius_squared())
            else {
                panic!("the points lie in a plane");
            };
            for point in points {
                let distance = (point - center.into()).length_squared();
                assert!((distance - square).abs() < 1e-6 * square.max(1.0));
            }
        }
    }

    #[test]
    fn motions_move_points_and_spheres() {
        let mut random = Random::new(95);
        for _ in 0..100 {
            let [x, by, turn] = std::array::from_fn(|_| near(&mut random));
            let factor = random.between(0.2, 5.0);
            let shift = Versor::<Cga3>::translation(by);
            assert_close!(shift.apply(M::point(x)), M::point(x + by));
            let rotor = Rotor3::exp(turn.plane());
            let rotation = Versor::<Cga3>::from(rotor);
            assert_close!(rotation.apply(M::point(x)), M::point(rotor.rotate(x)));
            let scaling = Versor::<Cga3>::scaling(factor).expect("positive");
            let image = scaling.apply(M::point(x));
            assert_close!(place(image), Some(x * factor));
            // The image carries the weight 1/factor.
            assert_close!(image * factor, M::point(x * factor));
            let ball = scaling.apply(shift.apply(M::sphere(x, 1.5)));
            assert_close!(ball.center().map(Vector3::from), Some((x + by) * factor));
            let radius = 1.5 * factor;
            let square = ball.radius_squared().expect("a sphere");
            assert!((square - radius * radius).abs() < 1e-8);
        }
        assert_eq!(Versor::<Cga3>::scaling(-1.0), None);
    }

    #[test]
    fn the_mirror_of_a_sphere_is_an_inversion() {
        let mut random = Random::new(96);
        for _ in 0..100 {
            let [x, c] = std::array::from_fn(|_| near(&mut random));
            let r = random.between(0.5, 2.0);
            let mirror = Versor::mirror(M::sphere(c, r)).expect("not a point");
            let step = x - c;
            let expected = c + step * (r * r / step.length_squared());
            let image = mirror.apply(M::point(x));
            assert!((place(image).expect("finite") - expected).length() < 1e-7);
            // The weight of the image is the square of distance over radius.
            let weight = -image.scalar_product(M::infinity());
            assert_close!(weight, step.length_squared() / (r * r));
        }
        let unit = Versor::mirror(M::sphere([0.0; 3], 1.0)).expect("not a point");
        assert_close!(unit.apply(M::infinity()).normalize_weight(), M::origin());
    }

    impl M {
        fn normalize_weight(self) -> Self {
            self * (-1.0 / self.scalar_product(Self::infinity()))
        }
    }
}
