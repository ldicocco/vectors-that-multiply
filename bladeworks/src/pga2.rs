//! Points and lines anywhere in the plane (Volume 1, Chapter 17).
//!
//! The functions belong to `Multivector<Pga2>` and `Versor<Pga2>`:
//!
//! ```
//! use bladeworks::Multivector;
//! use bladeworks::algebra::Pga2;
//!
//! type M = Multivector<Pga2>;
//! let line = M::point([0.0, 1.0]).vee(M::point([4.0, 3.0]));
//! let axis = M::line(0.0, 1.0, 0.0); // y = 0
//! assert_eq!(line.wedge(axis).position(), Some([-2.0, 0.0]));
//! ```

use crate::algebra::{Algebra, Pga2};
use crate::blade::Blade;
use crate::multivector::Multivector;
use crate::scalar::{Real, Scalar};
use crate::versor::Versor;

// ANCHOR: elements
/// Lines and points of the projective plane.
impl<T: Scalar> Multivector<Pga2, T> {
    /// The line `a x + b y + c = 0`, as the vector `a e1 + b e2 + c e0`.
    pub fn line(a: T, b: T, c: T) -> Self {
        let [e0, e1, e2] = [0, 1, 2].map(Self::basis);
        e1 * a + e2 * b + e0 * c
    }

    /// The point with these coordinates, `e12 + x e20 + y e01`.
    pub fn point(position: impl Into<[T; 2]>) -> Self {
        let [_, e1, e2] = [0, 1, 2].map(Self::basis);
        e1 * e2 + Self::direction(position)
    }

    /// The point at infinity in a direction, `x e20 + y e01`.
    pub fn direction(direction: impl Into<[T; 2]>) -> Self {
        let [e0, e1, e2] = [0, 1, 2].map(Self::basis);
        let [x, y] = direction.into();
        e2 * e0 * x + e0 * e1 * y
    }
}
// ANCHOR_END: elements

// ANCHOR: position
impl<T: Real> Multivector<Pga2, T> {
    /// The coordinates of a point, or `None` if it is infinitely far away.
    pub fn position(self) -> Option<[T; 2]> {
        // The complement of a point is `w e0 + x e1 + y e2`.
        let vector = self.complement();
        let [w, x, y] = [0, 1, 2].map(|i| vector[Blade::vector(i)]);
        (w != T::ZERO).then(|| [x / w, y / w])
    }
}
// ANCHOR_END: position

// ANCHOR: projective
/// Methods for the projective algebras, of the plane and of space.
impl<A: Algebra, T: Real> Multivector<A, T> {
    /// The projection of a point or a line onto a line or a plane: `L⁻¹ (L ⌋ P)`.
    ///
    /// `None` if the target has no inverse, because it lies at infinity.
    pub fn onto(self, target: Self) -> Option<Self> {
        Some(target.inverse()? * target.contract(self))
    }
}

impl<A: Algebra> Multivector<A> {
    /// The size of the part at infinity, which [`norm`](Multivector::norm) ignores.
    pub fn ideal_norm(self) -> f64 {
        self.complement().norm()
    }
}
// ANCHOR_END: projective

// ANCHOR: motions
impl Versor<Pga2> {
    /// The rotation by an angle around a point.
    pub fn rotation(center: impl Into<[f64; 2]>, angle: f64) -> Self {
        Self::exp(Multivector::<Pga2>::point(center) * angle)
    }

    /// The translation by a vector.
    pub fn translation(by: impl Into<[f64; 2]>) -> Self {
        let [e0, e1, e2] = [0, 1, 2].map(Multivector::basis);
        let [x, y] = by.into();
        Self::exp(e0 * (e1 * x + e2 * y))
    }
}
// ANCHOR_END: motions

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::plane::{Rotor2, Vector2};
    use crate::random::Random;

    type M = Multivector<Pga2>;
    type Whole = Multivector<Pga2, i64>;

    fn number(volume: M) -> f64 {
        volume[Blade::from_bits(0b111)]
    }

    #[test]
    fn a_line_and_a_point_multiply_to_the_equation_of_the_line() {
        let mut random = Random::new(71);
        for _ in 0..100 {
            let [a, b, c, x, y] = std::array::from_fn(|_| random.digit());
            let (line, point) = (Whole::line(a, b, c), Whole::point([x, y]));
            let value = a * x + b * y + c;
            assert_eq!(line.wedge(point), Whole::unit_volume() * value);
            assert_eq!(line.vee(point), Whole::from(value));
            assert_eq!(point * point, Whole::from(-1));
        }
    }

    #[test]
    fn crossing_and_joining() {
        let mut random = Random::new(72);
        for _ in 0..100 {
            let [p, q, x] = std::array::from_fn(|_| random.vector2());
            let line = M::point(p).vee(M::point(q));
            assert_close!(line.norm(), (q - p).length());
            // Positive on the left, as in Chapter 3.
            let side = (q - p).wedge(x - p).xy;
            assert_close!(number(line.wedge(M::point(x))), side);
            // Two lines through the same point cross there.
            let other = M::point(x).vee(M::point(p));
            let crossing = line.wedge(other).position().map(Vector2::from);
            assert_close!(crossing, Some(p));
        }
        // Parallel lines cross at infinity, and the ideal norm is their distance.
        let (left, right) = (M::line(1.0, 0.0, 0.0), M::line(1.0, 0.0, -3.0));
        assert_eq!(left.wedge(right).position(), None);
        assert_close!(left.wedge(right).ideal_norm(), 3.0);
        assert_close!(left.wedge(right).norm(), 0.0);
    }

    // ANCHOR: pappus
    #[test]
    fn the_theorem_of_pappus_holds_exactly() {
        let mut random = Random::new(73);
        for _ in 0..200 {
            // Three points on each of two lines, and the six lines across.
            let mut row = || {
                let [x, y, u, v] = std::array::from_fn(|_| random.digit());
                [0, 1, 2].map(|i| Whole::point([x + i * u, y + i * v]))
            };
            let ([a, b, c], [d, e, f]) = (row(), row());
            let cross = |p: Whole, q, r: Whole, s| p.vee(q).wedge(r.vee(s));
            let first = cross(a, e, b, d);
            let second = cross(a, f, c, d);
            let third = cross(b, f, c, e);
            // The three crossings lie on one line.
            assert_eq!(first.vee(second).vee(third), Whole::zero());
        }
    }
    // ANCHOR_END: pappus

    #[test]
    fn projections_are_the_nearest_points() {
        let mut random = Random::new(74);
        for _ in 0..100 {
            let [p, q, x] = std::array::from_fn(|_| random.vector2());
            let line = M::point(p).vee(M::point(q));
            let foot = M::point(x).onto(line).and_then(M::position);
            let foot = Vector2::from(foot.expect("a finite point"));
            assert_close!((foot - x).dot(q - p), 0.0);
            assert_close!((q - p).wedge(foot - p).xy, 0.0);
        }
        assert_eq!(M::point([1.0, 2.0]).onto(M::basis(0)), None);
    }

    #[test]
    fn motions_agree_with_the_types_of_part_one() {
        let mut random = Random::new(75);
        for _ in 0..100 {
            let [center, by, x] = std::array::from_fn(|_| random.vector2());
            let angle = random.between(-3.0, 3.0);
            let moved = |motion: Versor<Pga2>, x: Vector2| {
                motion.apply(M::point(x)).position().map(Vector2::from)
            };
            let turned = Rotor2::new(angle).rotate(x - center) + center;
            assert_close!(
                moved(Versor::<Pga2>::rotation(center, angle), x),
                Some(turned)
            );
            assert_close!(moved(Versor::<Pga2>::translation(by), x), Some(x + by));
        }
        // A translation does not move the points at infinity.
        let shift = Versor::<Pga2>::translation([4.0, -7.0]);
        let north = M::direction([0.0, 1.0]);
        assert_close!(shift.apply(north), north);
    }
}
