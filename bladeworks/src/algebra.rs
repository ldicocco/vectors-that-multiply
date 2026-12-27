//! Geometric algebras as types (Volume 1, Chapter 11).

use std::fmt::Debug;

use crate::blade::Blade;
use crate::scalar::Scalar;

// ANCHOR: algebra
/// A geometric algebra, given by its basis vectors and their squares.
///
/// The types that implement this trait have no values worth storing. They exist so
/// that the compiler can tell multivectors of different algebras apart.
pub trait Algebra: Copy + Debug + PartialEq + 'static {
    /// The basis vectors: a name such as `e1`, and its square: 1, -1 or 0.
    const BASIS: &'static [(&'static str, i8)];

    /// One coefficient for every blade: an array of length `2^BASIS.len()`.
    type Coefficients<T: Scalar>: Copy + Debug + PartialEq + AsRef<[T]> + AsMut<[T]>;

    /// The array with the same value everywhere.
    fn filled<T: Scalar>(value: T) -> Self::Coefficients<T>;
}
// ANCHOR_END: algebra

// ANCHOR: product
/// The product of two basis blades: a sign (or 0), and the resulting blade.
pub fn blade_product<A: Algebra>(a: Blade, b: Blade) -> (i8, Blade) {
    let square = |index: u32| A::BASIS[index as usize].1;
    let squares: i8 = a.common(b).factors().map(square).product();
    (a.order_sign(b) * squares, a.symmetric_difference(b))
}
// ANCHOR_END: product

// ANCHOR: blades
/// All basis blades of an algebra, sorted by grade.
pub fn blades<A: Algebra>() -> Vec<Blade> {
    let mut blades: Vec<Blade> =
        (0..1 << A::BASIS.len()).map(Blade::from_bits).collect();
    blades.sort_by_key(|blade| blade.grade());
    blades
}

/// The name of a blade, such as `e12`; the scalar has an empty name.
pub fn blade_name<A: Algebra>(blade: Blade) -> String {
    let mut names = blade.factors().filter_map(|i| A::BASIS.get(i as usize));
    let Some((first, _)) = names.next() else {
        return String::new();
    };
    // `e1` and `e2` make `e12`: keep the letter of the first name only.
    names.fold(first.to_string(), |text, (name, _)| {
        text + name.trim_start_matches(char::is_alphabetic)
    })
}
// ANCHOR_END: blades

// ANCHOR: macro
/// Declares a geometric algebra as a type.
#[macro_export]
macro_rules! algebra {
    ($(#[$doc:meta])* $visibility:vis $name:ident: [$($vector:ident = $square:expr),* $(,)?]) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq)]
        $visibility struct $name;

        impl $crate::Algebra for $name {
            const BASIS: &'static [(&'static str, i8)] =
                &[$((stringify!($vector), $square)),*];

            type Coefficients<T: $crate::Scalar> =
                [T; 1 << [$(stringify!($vector)),*].len()];

            fn filled<T: $crate::Scalar>(value: T) -> Self::Coefficients<T> {
                [value; 1 << [$(stringify!($vector)),*].len()]
            }
        }
    };
}
// ANCHOR_END: macro

// ANCHOR: algebras
algebra! {
    /// The plane, 𝒢(2,0,0).
    pub G2: [e1 = 1, e2 = 1]
}
algebra! {
    /// Space, 𝒢(3,0,0).
    pub G3: [e1 = 1, e2 = 1, e3 = 1]
}
algebra! {
    /// The projective plane, 𝒢(2,0,1): points and lines of the plane.
    pub Pga2: [e0 = 0, e1 = 1, e2 = 1]
}
algebra! {
    /// Projective space, 𝒢(3,0,1): points, lines, planes and rigid motions.
    pub Pga3: [e0 = 0, e1 = 1, e2 = 1, e3 = 1]
}
algebra! {
    /// Spacetime, 𝒢(1,3,0): one time direction, three space directions.
    pub Sta: [g0 = 1, g1 = -1, g2 = -1, g3 = -1]
}
algebra! {
    /// Conformal space, 𝒢(4,1,0): spheres, circles and similarities.
    pub Cga3: [e1 = 1, e2 = 1, e3 = 1, e4 = 1, e5 = -1]
}
// ANCHOR_END: algebras

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_join_the_labels() {
        let names: Vec<_> = blades::<G3>().into_iter().map(blade_name::<G3>).collect();
        assert_eq!(names, ["", "e1", "e2", "e3", "e12", "e13", "e23", "e123"]);
        assert_eq!(blade_name::<Sta>(Blade::from_bits(0b1001)), "g03");
    }

    #[test]
    fn unit_blades_square_as_expected() {
        let square =
            |bits| blade_product::<G3>(Blade::from_bits(bits), Blade::from_bits(bits));
        assert_eq!(square(0b001), (1, Blade::SCALAR));
        assert_eq!(square(0b011), (-1, Blade::SCALAR));
        assert_eq!(square(0b111), (-1, Blade::SCALAR));
        let e0 = Blade::vector(0);
        assert_eq!(blade_product::<Pga3>(e0, e0).0, 0);
    }
}
