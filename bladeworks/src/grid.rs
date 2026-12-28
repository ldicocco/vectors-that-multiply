//! Fields on a grid, and their vector derivative (Volume 3, Chapter 3).

use std::collections::BTreeMap;

use crate::blade::Blade;
use crate::scalar::Scalar;

// ANCHOR: field
/// A field on a grid with `D` directions: a list of numbers for each blade that occurs.
///
/// The number for `e1` at a point belongs to the *edge* that leaves the point along
/// `e1`, the number for `e12` to the *face* between two such edges, and so on. The grid
/// closes in itself: after the last point of a row comes the first.
///
/// A blade whose numbers are all zero may be stored or not, and `==` sees the
/// difference.
#[derive(Clone, Debug, PartialEq)]
pub struct GridField<T, const D: usize> {
    size: [usize; D],
    parts: BTreeMap<Blade, Vec<T>>,
}
// ANCHOR_END: field

// ANCHOR: access
impl<T: Scalar, const D: usize> GridField<T, D> {
    /// A field that is zero everywhere, with so many points in each direction.
    pub fn zero(size: [usize; D]) -> Self {
        Self {
            size,
            parts: BTreeMap::new(),
        }
    }

    /// The number of points in each direction.
    pub fn size(&self) -> [usize; D] {
        self.size
    }

    /// The number for a blade at a point.
    ///
    /// # Panics
    ///
    /// If the point lies outside of the grid.
    pub fn at(&self, blade: Blade, point: [usize; D]) -> T {
        let index = self.index(point);
        self.parts.get(&blade).map_or(T::ZERO, |part| part[index])
    }

    /// The same, to be changed.
    ///
    /// # Panics
    ///
    /// If the point lies outside of the grid.
    pub fn at_mut(&mut self, blade: Blade, point: [usize; D]) -> &mut T {
        let index = self.index(point);
        &mut self.part_mut(blade)[index]
    }

    /// The place of a point in the lists. The first direction varies fastest.
    fn index(&self, point: [usize; D]) -> usize {
        let pairs = point.into_iter().zip(self.size);
        assert!(
            pairs.clone().all(|(x, size)| x < size),
            "outside of the grid"
        );
        pairs.rev().fold(0, |index, (x, size)| index * size + x)
    }

    fn part_mut(&mut self, blade: Blade) -> &mut [T] {
        let count = self.size.into_iter().product();
        self.parts
            .entry(blade)
            .or_insert_with(|| vec![T::ZERO; count])
    }
}
// ANCHOR_END: access

impl<T: Scalar, const D: usize> GridField<T, D> {
    /// The field whose number for each of these blades is a function of the point.
    pub fn from_fn(
        size: [usize; D],
        blades: impl IntoIterator<Item = Blade>,
        mut value: impl FnMut(Blade, [usize; D]) -> T,
    ) -> Self {
        let mut field = Self::zero(size);
        for blade in blades {
            for (index, x) in field.part_mut(blade).iter_mut().enumerate() {
                let mut rest = index;
                let point = size.map(|size| {
                    let x = rest % size;
                    rest /= size;
                    x
                });
                *x = value(blade, point);
            }
        }
        field
    }

    /// The numbers for one blade, if there are any that are not zero by default.
    pub fn part(&self, blade: Blade) -> Option<&[T]> {
        self.parts.get(&blade).map(Vec::as_slice)
    }

    /// All numbers of the field, blade after blade.
    pub fn numbers(&self) -> impl Iterator<Item = T> {
        self.parts.values().flatten().copied()
    }

    /// The part of a grade: 0 for points, 1 for edges, 2 for faces.
    pub fn grade(&self, grade: u32) -> Self {
        let parts = self
            .parts
            .iter()
            .filter(|(blade, _)| blade.grade() == grade);
        Self {
            size: self.size,
            parts: parts.map(|(&blade, part)| (blade, part.clone())).collect(),
        }
    }

    /// Adds another field times a factor.
    ///
    /// # Panics
    ///
    /// If the grids have different sizes.
    pub fn add_scaled(&mut self, rhs: &Self, factor: T) {
        assert_eq!(self.size, rhs.size, "both fields need the same grid");
        for (&blade, part) in &rhs.parts {
            for (x, &y) in self.part_mut(blade).iter_mut().zip(part) {
                *x += y * factor;
            }
        }
    }

    /// Multiplies every number by the one at the same place in another field.
    ///
    /// # Panics
    ///
    /// If the grids have different sizes.
    pub fn times(&self, rhs: &Self) -> Self {
        assert_eq!(self.size, rhs.size, "both fields need the same grid");
        let parts = self.parts.iter().filter_map(|(blade, part)| {
            let factors = rhs.parts.get(blade)?;
            let products = part.iter().zip(factors).map(|(&x, &y)| x * y);
            Some((*blade, products.collect()))
        });
        Self {
            size: self.size,
            parts: parts.collect(),
        }
    }

    /// The sum of the products of all numbers that belong together.
    ///
    /// # Panics
    ///
    /// If the grids have different sizes.
    pub fn dot(&self, rhs: &Self) -> T {
        assert_eq!(self.size, rhs.size, "both fields need the same grid");
        let pairs = self
            .parts
            .iter()
            .filter_map(|(blade, part)| Some((part, rhs.parts.get(blade)?)));
        pairs
            .flat_map(|(a, b)| a.iter().zip(b))
            .fold(T::ZERO, |sum, (&a, &b)| sum + a * b)
    }
}

// ANCHOR: nabla
impl<T: Scalar, const D: usize> GridField<T, D> {
    /// The vector derivative `∇F` for a distance of 1 between the points.
    pub fn nabla(&self) -> Self {
        self.derivative(|_| true)
    }

    /// The half that raises the grade, `∇ ∧ F`: sums around the boundary of each cell.
    pub fn outer(&self) -> Self {
        self.derivative(|raises| raises)
    }

    /// The half that lowers the grade, `∇ · F`: what leaves a point, an edge, a face.
    pub fn inner(&self) -> Self {
        self.derivative(|raises| !raises)
    }

    fn derivative(&self, wanted: impl Fn(bool) -> bool) -> Self {
        let mut result = Self::zero(self.size);
        // How far apart two neighbors are in the lists.
        let mut stride = 1;
        for (size, k) in self.size.into_iter().zip(0..) {
            let row = stride * size;
            let e = Blade::vector(k);
            for (&blade, part) in &self.parts {
                let raises = e.common(blade) == Blade::SCALAR;
                if !wanted(raises) {
                    continue;
                }
                let sign = match e.order_sign(blade) {
                    1.. => T::ONE,
                    _ => -T::ONE,
                };
                let target = result.part_mut(e.symmetric_difference(blade));
                for (target, here) in target.chunks_mut(row).zip(part.chunks(row)) {
                    let (first, others) = here.split_at(stride);
                    let next = others.iter().chain(first);
                    let (others, last) = here.split_at(row - stride);
                    let previous = last.iter().chain(others);
                    // The difference to the next point if the grade rises, and from the
                    // previous one if it falls.
                    if raises {
                        let pairs = next.zip(here);
                        for (x, (&b, &a)) in target.iter_mut().zip(pairs) {
                            *x += (b - a) * sign;
                        }
                    } else {
                        let pairs = here.iter().zip(previous);
                        for (x, (&b, &a)) in target.iter_mut().zip(pairs) {
                            *x += (b - a) * sign;
                        }
                    }
                }
            }
            stride = row;
        }
        result
    }
}
// ANCHOR_END: nabla

// ANCHOR: leap
impl<const D: usize> GridField<f64, D> {
    /// Moves the part of one grade on by the time `dt`, with `∂F/∂t = -∇F`.
    ///
    /// The other grades stay as they are. Take turns with two neighboring grades, and
    /// each one always sees the newest values of the other.
    pub fn leap(&mut self, grade: u32, dt: f64) {
        let change = self.nabla().grade(grade);
        self.add_scaled(&change, -dt);
    }
}
// ANCHOR_END: leap

// ANCHOR: solve
impl<const D: usize> GridField<f64, D> {
    /// Solves `map(x) = right` by the method of conjugate gradients, and says how many
    /// steps it took.
    ///
    /// The map must be linear and symmetric, and `x · map(x)` must be positive. `None`
    /// if the error does not get small enough, for example because there is no
    /// solution.
    pub fn solve(
        map: impl Fn(&Self) -> Self,
        right: &Self,
        tolerance: f64,
    ) -> Option<(Self, usize)> {
        let mut x = Self::zero(right.size);
        let mut rest = right.clone();
        let mut direction = right.clone();
        let mut size = rest.dot(&rest);
        let goal = size * tolerance * tolerance;
        // Without rounding errors, one step for each unknown would always be enough.
        let limit = 2 * right.numbers().count();
        for steps in 0..=limit {
            if size <= goal {
                return Some((x, steps));
            }
            let image = map(&direction);
            let step = size / direction.dot(&image);
            x.add_scaled(&direction, step);
            rest.add_scaled(&image, -step);
            let before = std::mem::replace(&mut size, rest.dot(&rest));
            // The next direction: the rest, without what the last steps have achieved.
            let mut next = rest.clone();
            next.add_scaled(&direction, size / before);
            direction = next;
        }
        None
    }
}
// ANCHOR_END: solve

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;

    fn blades<const D: usize>() -> impl Iterator<Item = Blade> {
        (0..1 << D).map(Blade::from_bits)
    }

    /// Small whole numbers everywhere, so that all laws can be checked exactly.
    fn field<const D: usize>(size: [usize; D], seed: u64) -> GridField<i64, D> {
        let mut random = Random::new(seed);
        let count: usize = size.into_iter().product();
        let mut numbers = (0..count << D).map(|_| random.between(-9.0, 9.0) as i64);
        let mut field = GridField::zero(size);
        for blade in blades::<D>() {
            for x in field.part_mut(blade) {
                *x = numbers.next().expect("enough numbers");
            }
        }
        field
    }

    fn is_zero<const D: usize>(field: &GridField<i64, D>) -> bool {
        field.numbers().all(|x| x == 0)
    }

    fn laws<const D: usize>(size: [usize; D]) {
        let f = field(size, 300);
        assert!(!is_zero(&f.outer()) && !is_zero(&f.inner()));
        // The boundary of a boundary is empty.
        assert!(is_zero(&f.outer().outer()));
        assert!(is_zero(&f.inner().inner()));
        // The two halves make the whole.
        let mut sum = f.outer();
        sum.add_scaled(&f.inner(), 1);
        assert_eq!(sum, f.nabla());
        // Twice ∇ is the sum of the second differences, for every blade alone.
        let square = f.nabla().nabla();
        for blade in blades::<D>() {
            let laplace = GridField::from_fn(size, [blade], |blade, point| {
                (0..D)
                    .map(|k| {
                        let (mut next, mut previous) = (point, point);
                        next[k] = (point[k] + 1) % size[k];
                        previous[k] = (point[k] + size[k] - 1) % size[k];
                        f.at(blade, next) + f.at(blade, previous)
                            - 2 * f.at(blade, point)
                    })
                    .sum()
            });
            assert_eq!(square.part(blade), laplace.part(blade));
        }
        // One half is minus the transpose of the other.
        let g = field(size, 301);
        assert_eq!(f.outer().dot(&g), -f.dot(&g.inner()));
    }

    #[test]
    fn the_laws_hold_exactly() {
        laws([7]);
        laws([4, 5]);
        laws([3, 4, 5]);
        laws([2, 3, 2, 3]);
    }

    #[test]
    fn the_curl_of_a_patch_is_the_circulation_around_it() {
        let f = field([8, 9], 302);
        let [x, y] = [0, 1].map(Blade::vector);
        let face = Blade::from_bits(0b11);
        let curl = f.grade(1).outer();
        let inside: i64 = (2..6)
            .flat_map(|i| (3..5).map(move |j| [i, j]))
            .map(|point| curl.at(face, point))
            .sum();
        let along: i64 = (2..6).map(|i| f.at(x, [i, 3]) - f.at(x, [i, 5])).sum();
        let up: i64 = (3..5).map(|j| f.at(y, [6, j]) - f.at(y, [2, j])).sum();
        assert_eq!(inside, along + up);
    }

    #[test]
    fn light_on_a_grid_keeps_its_laws() {
        let mut random = Random::new(303);
        let size = [6, 7, 8];
        let edges = [0, 1, 2].map(Blade::vector);
        let mut start =
            || GridField::from_fn(size, edges, |_, _| random.between(-1.0, 1.0));
        // A magnetic field without magnetic charge.
        let mut field = start().outer();
        field.add_scaled(&start(), 1.0);
        let charge = field.inner().grade(0);
        for _ in 0..500 {
            field.leap(1, 0.5);
            field.leap(2, 0.5);
        }
        let largest =
            |x: GridField<f64, 3>| x.numbers().map(f64::abs).fold(0.0, f64::max);
        assert!(largest(field.clone()) < 20.0);
        assert!(largest(field.outer().grade(3)) < 1e-11);
        let mut difference = field.inner().grade(0);
        difference.add_scaled(&charge, -1.0);
        assert!(largest(difference) < 1e-11);
    }

    #[test]
    fn products_belong_to_the_same_place() {
        let (f, g) = (field([3, 4], 304), field([3, 4], 305));
        let sum: i64 = f.times(&g).numbers().sum();
        assert_eq!(sum, f.dot(&g));
    }

    #[test]
    fn conjugate_gradients_solve_poissons_equation() {
        let size = [12, 10];
        // The field must be zero at one point, or it is known only up to a constant.
        let map = |x: &GridField<f64, 2>| {
            let mut free = x.clone();
            *free.at_mut(Blade::SCALAR, [0, 0]) = 0.0;
            let mut image = GridField::zero(size);
            image.add_scaled(&free.nabla().nabla(), -1.0);
            *image.at_mut(Blade::SCALAR, [0, 0]) = x.at(Blade::SCALAR, [0, 0]);
            image
        };
        let mut charge = GridField::zero(size);
        *charge.at_mut(Blade::SCALAR, [5, 5]) = 1.0;
        let (potential, steps) =
            GridField::solve(map, &charge, 1e-10).expect("a positive map");
        assert!(steps < 120, "{steps}");
        let mut rest = map(&potential);
        rest.add_scaled(&charge, -1.0);
        assert!(rest.dot(&rest) < 1e-18);
        // Without the fixed point, a charge would need an end for its field lines.
        let map = |x: &GridField<f64, 2>| {
            let mut image = GridField::zero(size);
            image.add_scaled(&x.nabla().nabla(), -1.0);
            image
        };
        assert!(GridField::solve(map, &charge, 1e-10).is_none());
    }

    #[test]
    fn a_wave_moves_in_the_direction_of_its_flow() {
        // F = f(x) (1 + e1) e2 goes along e1, with the speed 1.
        let parts = [
            Blade::vector(1),
            Blade::vector(0).symmetric_difference(Blade::vector(1)),
        ];
        let bump = |x: usize| (-(x as f64 - 15.0).powi(2) / 18.0).exp();
        let mut field =
            GridField::from_fn([60, 3], parts, |_, [x, _]: [usize; 2]| bump(x));
        let place = |field: &GridField<f64, 2>| {
            let squares =
                (0..60).map(|x| (x as f64, field.at(parts[0], [x, 0]).powi(2)));
            let (sum, all) =
                squares.fold((0.0, 0.0), |(s, a), (x, y)| (s + x * y, a + y));
            sum / all
        };
        let start = place(&field);
        for _ in 0..40 {
            field.leap(1, 0.5);
            field.leap(2, 0.5);
        }
        assert!((place(&field) - start - 20.0).abs() < 1.0);
    }

    #[test]
    #[should_panic(expected = "outside of the grid")]
    fn a_point_must_belong_to_the_grid() {
        field([3, 4], 306).at(Blade::SCALAR, [3, 0]);
    }

    #[test]
    #[should_panic(expected = "the same grid")]
    fn fields_on_different_grids_have_no_product() {
        field([3, 4], 307).dot(&field([4, 3], 308));
    }
}
