//! Many points at once (Volume 4, Chapter 4).

use crate::scalar::Scalar;

// ANCHOR: points
/// Many points, stored as three long rows: all `x`, all `y`, all `z`.
///
/// The rows have the same length, so the fields are private.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Points<T = f64> {
    x: Vec<T>,
    y: Vec<T>,
    z: Vec<T>,
}

impl<T: Scalar> FromIterator<[T; 3]> for Points<T> {
    fn from_iter<I: IntoIterator<Item = [T; 3]>>(points: I) -> Self {
        // Pairs can be unzipped into two collections, so nest them for three.
        let ((x, y), z) = points.into_iter().map(|[x, y, z]| ((x, y), z)).unzip();
        Self { x, y, z }
    }
}

impl<T: Scalar> Points<T> {
    /// The number of points.
    pub fn len(&self) -> usize {
        self.x.len()
    }

    /// Are there no points?
    pub fn is_empty(&self) -> bool {
        self.x.is_empty()
    }

    /// The points, one after the other.
    pub fn iter(&self) -> impl Iterator<Item = [T; 3]> {
        let rows = self.x.iter().zip(&self.y).zip(&self.z);
        rows.map(|((&x, &y), &z)| [x, y, z])
    }

    /// Moves all points by a motion, given as three rows of a matrix.
    pub fn transform(&mut self, rows: &[[T; 4]; 3]) {
        let points = self.x.iter_mut().zip(&mut self.y).zip(&mut self.z);
        for ((x, y), z) in points {
            let (p, q, r) = (*x, *y, *z);
            [*x, *y, *z] = rows.map(|[a, b, c, d]| a * p + b * q + c * r + d);
        }
    }
}
// ANCHOR_END: points

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::random::Random;
    use crate::rigid::Motor;
    use crate::space::{Rotor3, Vector3};

    #[test]
    fn a_batch_moves_like_its_points() {
        let mut random = Random::new(50);
        let before: Vec<Vector3> = (0..37).map(|_| random.vector3()).collect();
        let rotor = Rotor3::exp(random.vector3().plane() * 0.3);
        let motor = Motor::from_parts(rotor, random.vector3());
        let mut points: Points = before.iter().map(|&p| p.into()).collect();
        points.transform(&motor.to_matrix());
        assert_eq!((points.len(), points.is_empty()), (37, false));
        for (moved, before) in points.iter().zip(before) {
            assert_close!(Vector3::from(moved), motor.place(before));
        }
    }
}
