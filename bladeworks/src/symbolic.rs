//! A program that writes products (Volume 4, Chapter 3).
//!
//! Multivectors whose coefficients are polynomials turn a product into formulas, and
//! [`Function`] prints the formulas as Rust. The result is in
//! [`generated`](crate::generated).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write};
use std::ops::{Add, Mul, Neg};

use crate::algebra::{Algebra, Cga3, G3, Pga3};
use crate::blade::Blade;
use crate::multivector::Multivector;
use crate::scalar::Scalar;
use crate::sparse::{Coefficient, Sparse};
use crate::table::blade_product;

// ANCHOR: polynomial
/// An unknown number, such as `a[3]`: a letter and an index.
pub type Variable = (char, usize);

/// A sum of products of variables, with whole-number factors.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Polynomial {
    /// The factor of every product. The variables of a product are sorted.
    terms: BTreeMap<Vec<Variable>, i64>,
}

impl FromIterator<(Vec<Variable>, i64)> for Polynomial {
    fn from_iter<I: IntoIterator<Item = (Vec<Variable>, i64)>>(list: I) -> Self {
        let mut terms = BTreeMap::new();
        for (mut product, factor) in list {
            product.sort_unstable();
            *terms.entry(product).or_insert(0) += factor;
        }
        terms.retain(|_, factor| *factor != 0);
        Self { terms }
    }
}

impl Add for Polynomial {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        self.terms.into_iter().chain(rhs.terms).collect()
    }
}

impl Neg for Polynomial {
    type Output = Self;

    fn neg(self) -> Self {
        self.terms.into_iter().map(|(p, x)| (p, -x)).collect()
    }
}

impl Mul for Polynomial {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let pairs = self
            .terms
            .iter()
            .flat_map(|a| rhs.terms.iter().map(move |b| (a, b)));
        pairs
            .map(|((p, x), (q, y))| ([p.as_slice(), q].concat(), x * y))
            .collect()
    }
}

impl Coefficient for Polynomial {
    fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }
}
// ANCHOR_END: polynomial

impl From<Variable> for Polynomial {
    fn from(variable: Variable) -> Self {
        [(vec![variable], 1)].into_iter().collect()
    }
}

impl From<i64> for Polynomial {
    fn from(number: i64) -> Self {
        [(vec![], number)].into_iter().collect()
    }
}

impl Polynomial {
    /// How many products of variables it has.
    pub fn len(&self) -> usize {
        self.terms.len()
    }

    /// Is it the number zero?
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    // ANCHOR: replace
    /// Replaces a product of variables, such as `a0²`, by something equal to it.
    pub fn replace(&self, product: &[Variable], by: &Self) -> Self {
        let parts = self.terms.iter().map(|(p, &x)| {
            let factor = Self::from(x);
            match without(p, product) {
                Some(rest) => factor * by.clone() * [(rest, 1)].into_iter().collect(),
                None => [(p.clone(), x)].into_iter().collect(),
            }
        });
        parts.fold(Self::default(), Add::add)
    }
    // ANCHOR_END: replace

    /// The polynomial that is multiplied with a variable, if it is linear in it.
    fn factor_of(&self, variable: Variable) -> Self {
        self.terms
            .iter()
            .filter_map(|(p, &x)| Some((without(p, &[variable])?, x)))
            .collect()
    }
}

/// The product without some of its variables, or `None` if one of them is missing.
fn without(product: &[Variable], taken: &[Variable]) -> Option<Vec<Variable>> {
    let mut rest = product.to_vec();
    for variable in taken {
        let place = rest.iter().position(|v| v == variable)?;
        rest.remove(place);
    }
    Some(rest)
}

/// Text such as `a0 b1 - 2 a1 b0`.
impl fmt::Display for Polynomial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.terms.is_empty() {
            return f.write_str("0");
        }
        for (place, (product, &factor)) in self.terms.iter().enumerate() {
            f.write_str(match (place, factor < 0) {
                (0, false) => "",
                (0, true) => "-",
                (_, false) => " + ",
                (_, true) => " - ",
            })?;
            let size = factor.unsigned_abs();
            let names = product.iter().map(|(name, i)| format!("{name}{i}"));
            let number = (size != 1 || product.is_empty()).then(|| size.to_string());
            let words: Vec<_> = number.into_iter().chain(names).collect();
            f.write_str(&words.join(" "))?;
        }
        Ok(())
    }
}

// ANCHOR: layout
/// The order in which the coefficients of an element are stored, as names of blades.
///
/// `e31` is allowed, and stands for `-e13`. The functions that use a layout panic if
/// the algebra has no such blade.
pub type Layout = &'static [&'static str];

/// The numbers of a motor: those of a rotor, and those of `e0123` times a rotor.
pub const MOTOR: Layout = &["", "e23", "e31", "e12", "e0123", "e10", "e20", "e30"];
/// The numbers of a rotor of space.
pub const ROTOR: Layout = &["", "e23", "e31", "e12"];
/// The numbers of a plane.
pub const PLANE: Layout = &["e1", "e2", "e3", "e0"];
/// The numbers of a line.
pub const LINE: Layout = &["e23", "e31", "e12", "e01", "e02", "e03"];
/// The numbers of a point, with the weight at the end.
pub const POINT: Layout = &["e032", "e013", "e021", "e123"];
/// The numbers of a sphere, a plane or a point of conformal space.
pub const SPHERE: Layout = &["e1", "e2", "e3", "e4", "e5"];
/// The numbers of a circle, the outer product of two spheres.
pub const CIRCLE: Layout = &[
    "e23", "e31", "e12", "e14", "e24", "e34", "e15", "e25", "e35", "e45",
];
/// The numbers of a pair of points, the outer product of three spheres.
pub const PAIR: Layout = &[
    "e123", "e234", "e314", "e124", "e235", "e315", "e125", "e145", "e245", "e345",
];

/// The blade with a name such as `e31`, and its sign.
///
/// # Panics
///
/// Panics if the algebra has no such basis vector.
fn blade_named<A: Algebra>(name: &str) -> (i8, Blade) {
    let digits = name.trim_start_matches(char::is_alphabetic).chars();
    digits.fold((1, Blade::SCALAR), |(sign, blade), digit| {
        let index = A::BASIS.iter().position(|(name, _)| name.ends_with(digit));
        let index = index.expect("the name of a basis vector");
        let vector = Blade::from_bits(1 << index);
        let (swapped, product) = blade_product::<A>(blade, vector);
        (sign * swapped, product)
    })
}

/// An element whose coefficients are the variables `name[0]`, `name[1]` and so on.
pub fn element<A: Algebra>(name: char, layout: Layout) -> Sparse<A, Polynomial> {
    let blades = layout.iter().map(|text| blade_named::<A>(text));
    blades
        .enumerate()
        .map(|(i, (sign, blade))| {
            let variable = Polynomial::from((name, i));
            (blade, if sign == 1 { variable } else { -variable })
        })
        .collect()
}

/// The coefficients of an element, in the order of a layout.
pub fn read<A: Algebra>(
    element: &Sparse<A, Polynomial>,
    layout: Layout,
) -> Vec<Polynomial> {
    let blades = layout.iter().map(|text| blade_named::<A>(text));
    blades
        .map(|(sign, blade)| {
            let x = element.get(blade).cloned().unwrap_or_default();
            if sign == 1 { x } else { -x }
        })
        .collect()
}
// ANCHOR_END: layout

// ANCHOR: numbers
/// The coefficients of a multivector in the order of a layout.
pub fn to_layout<A: Algebra, T: Scalar>(
    element: Multivector<A, T>,
    layout: Layout,
) -> Vec<T> {
    let blades = layout.iter().map(|name| blade_named::<A>(name));
    blades
        .map(|(sign, blade)| match sign {
            1 => element[blade],
            _ => -element[blade],
        })
        .collect()
}

/// The multivector with these coefficients, given in the order of a layout.
pub fn from_layout<A: Algebra, T: Scalar>(
    numbers: &[T],
    layout: Layout,
) -> Multivector<A, T> {
    let blades = layout.iter().map(|name| blade_named::<A>(name));
    blades
        .zip(numbers)
        .map(|((sign, blade), &x)| (blade, if sign == 1 { x } else { -x }))
        .collect()
}
// ANCHOR_END: numbers

// ANCHOR: function
/// A function of arrays, ready to be printed.
#[derive(Clone, Debug)]
pub struct Function {
    /// Its name.
    pub name: &'static str,
    /// The first sentence of its documentation.
    pub about: &'static str,
    /// The letter and the length of every argument.
    pub arguments: Vec<(char, usize)>,
    /// One formula for each number of the result.
    pub results: Vec<Polynomial>,
}

/// The function in Rust, for any type of numbers.
impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let list = |(name, length): &(char, usize)| format!("{name}: &[T; {length}]");
        let arguments: Vec<_> = self.arguments.iter().map(list).collect();
        writeln!(f, "// ANCHOR: {}", self.name)?;
        writeln!(f, "/// {}", self.about)?;
        writeln!(f, "pub fn {}<T: Scalar>(", self.name)?;
        writeln!(f, "    {},", arguments.join(", "))?;
        writeln!(f, ") -> [T; {}] {{\n    [", self.results.len())?;
        for formula in &self.results {
            let terms = formula.terms.iter().map(|(product, &factor)| {
                let names = product.iter().map(|(name, i)| format!("{name}[{i}]"));
                (names.collect::<Vec<_>>().join(" * "), factor)
            });
            f.write_str(&lines(&sum(terms), 8))?;
        }
        writeln!(f, "    ]\n}}\n// ANCHOR_END: {}", self.name)
    }
}
// ANCHOR_END: function

/// The terms of a sum with their signs, such as `["a", "- b"]`.
///
/// # Panics
///
/// Panics for factors other than 1 and -1, which the callers have taken out.
fn sum(terms: impl Iterator<Item = (String, i64)>) -> Vec<String> {
    let mut words: Vec<String> = terms
        .enumerate()
        .map(|(place, (text, factor))| match (place, factor) {
            (0, 1) => text,
            (0, -1) => format!("-{text}"),
            (_, 1) => format!("+ {text}"),
            (_, -1) => format!("- {text}"),
            _ => panic!("the factor {factor} of {text} is not a sign"),
        })
        .collect();
    if words.is_empty() {
        words.push("T::ZERO".into());
    }
    words
}

/// Breaks a sum into lines of a source file. The last one ends with a comma.
fn lines(words: &[String], indent: usize) -> String {
    let mut text = String::new();
    let mut column = usize::MAX;
    for word in words {
        if column.saturating_add(word.len() + 1) > 86 {
            let deeper = if text.is_empty() { 0 } else { 4 };
            let start = if text.is_empty() { "" } else { "\n" };
            write!(text, "{start}{:1$}", "", indent + deeper).expect("a string grows");
            column = indent + deeper;
        } else {
            text.push(' ');
            column += 1;
        }
        text.push_str(word);
        column += word.len();
    }
    text + ",\n"
}

// ANCHOR: matrix
/// A linear map that depends on an element `a`: a sandwich `a x ã`, as a matrix.
#[derive(Clone, Debug)]
pub struct Matrix {
    /// Its name.
    pub name: &'static str,
    /// The first sentence of its documentation.
    pub about: &'static str,
    /// The number of coefficients of `a`.
    pub length: usize,
    /// The entries, row by row, as polynomials in the coefficients of `a`.
    pub rows: Vec<Vec<Polynomial>>,
}

impl Matrix {
    /// Reads the entries off formulas that are linear in the variables `x`.
    fn from_formulas(formulas: &[Polynomial], columns: usize) -> Vec<Vec<Polynomial>> {
        let row = |formula: &Polynomial| {
            (0..columns).map(|i| formula.factor_of(('x', i))).collect()
        };
        formulas.iter().map(row).collect()
    }

    /// The products of two coefficients that occur in the matrix, each of them once.
    pub fn products(&self) -> BTreeSet<&[Variable]> {
        let entries = self.rows.iter().flatten();
        entries
            .flat_map(|entry| entry.terms.keys())
            .map(Vec::as_slice)
            .filter(|product| !product.is_empty())
            .collect()
    }
}
// ANCHOR_END: matrix

/// The function in Rust. Every product of two coefficients is computed once.
impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let columns = self.rows.first().map_or(0, Vec::len);
        let short = |product: &[Variable]| {
            let digits = product.iter().map(|(_, i)| i.to_string());
            format!("p{}", digits.collect::<String>())
        };
        writeln!(f, "// ANCHOR: {}", self.name)?;
        writeln!(f, "/// {}", self.about)?;
        writeln!(f, "pub fn {}<T: Scalar>(", self.name)?;
        writeln!(f, "    a: &[T; {}],", self.length)?;
        writeln!(f, ") -> [[T; {columns}]; {}] {{", self.rows.len())?;
        for product in self.products() {
            let names = product.iter().map(|(name, i)| format!("{name}[{i}]"));
            let names = names.collect::<Vec<_>>().join(" * ");
            writeln!(f, "    let {} = {names};", short(product))?;
        }
        f.write_str("    let twice = |x: T| x + x;\n    [\n")?;
        for row in &self.rows {
            f.write_str("        [\n")?;
            for entry in row {
                f.write_str(&lines(&entry_words(entry, short), 12))?;
            }
            f.write_str("        ],\n")?;
        }
        writeln!(f, "    ]\n}}\n// ANCHOR_END: {}", self.name)
    }
}

/// An entry of a matrix: the terms with the factors 1 and -1, then those with 2 and -2.
fn entry_words(
    entry: &Polynomial,
    short: impl Fn(&[Variable]) -> String,
) -> Vec<String> {
    let short = &short;
    let part = |even: bool| {
        let chosen = entry
            .terms
            .iter()
            .filter(move |(_, factor)| (**factor % 2 == 0) == even);
        chosen.map(move |(product, &factor)| {
            let text = if product.is_empty() {
                "T::ONE".into()
            } else {
                short(product)
            };
            (text, if even { factor / 2 } else { factor })
        })
    };
    let doubled: Vec<_> = part(true).collect();
    if doubled.is_empty() {
        return sum(part(false));
    }
    // `1 - 2x - 2y` reads better as `1 - twice(x + y)`.
    let sign = if doubled.iter().all(|&(_, x)| x < 0) {
        -1
    } else {
        1
    };
    let inside = sum(doubled.into_iter().map(|(text, x)| (text, x * sign))).join(" ");
    let twice = (format!("twice({inside})"), sign);
    sum(part(false).chain([twice]))
}

/// The product of two elements as a function.
fn product<A: Algebra>(
    name: &'static str,
    about: &'static str,
    [a, b, result]: [Layout; 3],
    product: impl Fn(
        &Sparse<A, Polynomial>,
        &Sparse<A, Polynomial>,
    ) -> Sparse<A, Polynomial>,
) -> Function {
    let element = |name, layout| element::<A>(name, layout);
    Function {
        name,
        about,
        arguments: vec![('a', a.len()), ('b', b.len())],
        results: read(&product(&element('a', a), &element('b', b)), result),
    }
}

/// The regressive product `A ∨ B` with polynomials as coefficients.
fn vee<A: Algebra>(
    a: &Sparse<A, Polynomial>,
    b: &Sparse<A, Polynomial>,
) -> Sparse<A, Polynomial> {
    let volume = (1 << A::BASIS.len()) - 1;
    let swap = |element: &Sparse<A, Polynomial>, back: bool| {
        let terms = element.terms().map(move |(blade, x)| {
            let missing = Blade::from_bits(volume ^ blade.bits());
            let sign = if back {
                missing.order_sign(blade)
            } else {
                blade.order_sign(missing)
            };
            (missing, if sign == 1 { x.clone() } else { -x.clone() })
        });
        terms.collect::<Sparse<A, Polynomial>>()
    };
    swap(&swap(a, false).wedge(&swap(b, false)), true)
}

// ANCHOR: sandwich
/// The formulas of the sandwich `a x ã` for a motor `a`.
pub fn sandwich(x: Layout) -> Vec<Polynomial> {
    let motor = element::<Pga3>('a', MOTOR);
    let moved = &(&motor * &element('x', x)) * &motor.reverse();
    read(&moved, x)
}

/// The same formulas for a motor of length 1: `a0² = 1 - a1² - a2² - a3²`.
pub fn unit_sandwich(x: Layout) -> Vec<Polynomial> {
    let square = |i| [('a', i); 2].to_vec();
    let rest = [
        (vec![], 1),
        (square(1), -1),
        (square(2), -1),
        (square(3), -1),
    ];
    let rest = rest.into_iter().collect();
    let formulas = sandwich(x);
    formulas
        .iter()
        .map(|p| p.replace(&square(0), &rest))
        .collect()
}
// ANCHOR_END: sandwich

/// The products of the module [`generated`](crate::generated).
pub fn products() -> Vec<Function> {
    vec![
        product::<G3>(
            "compose_rotors",
            "The product of two rotors: `1, e23, e31, e12`.",
            [ROTOR; 3],
            |a, b| a * b,
        ),
        product::<Pga3>(
            "compose",
            "The product of two motors: a rotor, and `e0123` times a rotor.",
            [MOTOR; 3],
            |a, b| a * b,
        ),
        product::<Pga3>(
            "meet_planes",
            "The line in which two planes meet.",
            [PLANE, PLANE, LINE],
            Sparse::wedge,
        ),
        product::<Pga3>(
            "meet_plane_line",
            "The point in which a plane and a line meet.",
            [PLANE, LINE, POINT],
            Sparse::wedge,
        ),
        product::<Pga3>(
            "join_points",
            "The line through two points.",
            [POINT, POINT, LINE],
            vee,
        ),
        product::<Pga3>(
            "join_line_point",
            "The plane through a line and a point.",
            [LINE, POINT, PLANE],
            vee,
        ),
        product::<Cga3>(
            "meet_spheres",
            "The circle in which two spheres meet.",
            [SPHERE, SPHERE, CIRCLE],
            Sparse::wedge,
        ),
        product::<Cga3>(
            "meet_circle_sphere",
            "The pair of points in which a circle and a sphere meet.",
            [CIRCLE, SPHERE, PAIR],
            Sparse::wedge,
        ),
    ]
}

/// The matrices of the module [`generated`](crate::generated).
pub fn matrices() -> Vec<Matrix> {
    let matrix = |name, about, x: Layout| Matrix {
        name,
        about,
        length: MOTOR.len(),
        rows: Matrix::from_formulas(&unit_sandwich(x), x.len()),
    };
    vec![
        matrix(
            "point_matrix",
            "The matrix that moves points like a motor of length 1.",
            POINT,
        ),
        matrix(
            "line_matrix",
            "The matrix that moves lines like a motor of length 1.",
            LINE,
        ),
    ]
}

/// The complete source of the module [`generated`](crate::generated).
pub fn source() -> String {
    let products = products().into_iter().map(|f| f.to_string());
    let matrices = matrices().into_iter().map(|m| m.to_string());
    let functions: Vec<_> = products.chain(matrices).collect();
    format!(
        "//! Products written by a program (Volume 4, Chapter 3). Do not edit this file.\n\
         //!\n\
         //! `cargo run --example generate` in `bladeworks/` writes it again. The orders of the\n\
         //! coefficients are the layouts in [`symbolic`](crate::symbolic).\n\n\
         use crate::scalar::Scalar;\n\n{}",
        functions.join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::blades;
    use crate::random::Random;
    use crate::rigid::{Line, Motor, Point};
    use crate::space::{Rotor3, Vector3};
    use crate::{assert_close, generated};

    // ANCHOR: up_to_date
    #[test]
    fn the_generated_file_is_up_to_date() {
        assert!(
            source() == include_str!("generated.rs"),
            "run `cargo run --example generate` in bladeworks/"
        );
    }
    // ANCHOR_END: up_to_date

    #[test]
    fn polynomials_follow_the_rules() {
        let [a, b] = [0, 1].map(|i| Polynomial::from(('a', i)));
        let sum = a.clone() + b.clone();
        let difference = a.clone() + -b.clone();
        assert_eq!((sum * difference).to_string(), "a0 a0 - a1 a1");
        assert!((a.clone() * b.clone() + -(b.clone() * a.clone())).is_empty());
        let square = a.clone() * a.clone();
        let one = Polynomial::from(1);
        let replaced = square.replace(&[('a', 0); 2], &(one + -(b.clone() * b)));
        assert_eq!(replaced.to_string(), "1 - a1 a1");
        assert_eq!(replaced.len(), 2);
        assert_eq!(Polynomial::default().to_string(), "0");
    }

    // ANCHOR: exact_check
    /// Whole numbers in the order of a layout, and the same element for the engine.
    fn numbers<A: Algebra, const N: usize>(
        random: &mut Random,
        layout: Layout,
    ) -> ([i64; N], Multivector<A, i64>) {
        let numbers = std::array::from_fn(|_| random.digit());
        (numbers, from_layout(&numbers, layout))
    }

    #[test]
    fn generated_products_agree_exactly_with_the_engine() {
        let mut random = Random::new(47);
        // One line for each product: the function, its layouts, and the engine's
        // method.
        macro_rules! check {
            ($algebra:ty, $function:ident, $a:ident $b:ident $c:ident, $engine:expr) => {{
                let (a, x): (_, Multivector<$algebra, i64>) = numbers(&mut random, $a);
                let (b, y): (_, Multivector<$algebra, i64>) = numbers(&mut random, $b);
                let result = generated::$function(&a, &b);
                assert_eq!(from_layout::<$algebra, _>(&result, $c), $engine(x, y));
            }};
        }
        for _ in 0..200 {
            check!(G3, compose_rotors, ROTOR ROTOR ROTOR, Mul::mul);
            check!(Pga3, compose, MOTOR MOTOR MOTOR, Mul::mul);
            check!(Pga3, meet_planes, PLANE PLANE LINE, Multivector::wedge);
            check!(Pga3, meet_plane_line, PLANE LINE POINT, Multivector::wedge);
            check!(Pga3, join_points, POINT POINT LINE, Multivector::vee);
            check!(Pga3, join_line_point, LINE POINT PLANE, Multivector::vee);
            check!(Cga3, meet_spheres, SPHERE SPHERE CIRCLE, Multivector::wedge);
            check!(Cga3, meet_circle_sphere, CIRCLE SPHERE PAIR, Multivector::wedge);
        }
    }
    // ANCHOR_END: exact_check

    #[test]
    fn matrices_move_like_the_motor() {
        let mut random = Random::new(48);
        for _ in 0..100 {
            let rotor = Rotor3::exp(random.vector3().plane() * 0.3);
            let motor = Motor::from_parts(rotor, random.vector3());
            let by = |matrix: &[[f64; 4]; 4], x: [f64; 4]| {
                matrix.map(|row| row.iter().zip(x).map(|(a, x)| a * x).sum::<f64>())
            };
            let Vector3 { x, y, z } = random.vector3();
            let moved = by(
                &generated::point_matrix(&motor.coefficients()),
                [x, y, z, 2.0],
            );
            let expected = motor.apply(Point {
                weight: 2.0,
                vector: Vector3::new(x, y, z),
            });
            assert_close!(moved[3], 2.0);
            assert_close!(Vector3::new(moved[0], moved[1], moved[2]), expected.vector);

            let line = Line::through(random.vector3(), random.vector3());
            let ([a, b, c], [d, e, f]) = (line.direction.into(), line.moment.into());
            let moved = generated::line_matrix(&motor.coefficients()).map(|row| {
                row.iter().zip([a, b, c, d, e, f]).map(|(a, x)| a * x).sum()
            });
            let [a, b, c, d, e, f]: [f64; 6] = moved;
            let expected = motor.apply(line);
            assert_close!(Vector3::new(a, b, c), expected.direction);
            assert_close!(Vector3::new(d, e, f), expected.moment);
        }
    }

    #[test]
    fn a_product_of_coefficients_is_a_motor() {
        let mut random = Random::new(49);
        let mut motor = || {
            let rotor = Rotor3::exp(random.vector3().plane() * 0.3);
            Motor::from_parts(rotor, random.vector3())
        };
        let (a, b) = (motor(), motor());
        let product = generated::compose(&a.coefficients(), &b.coefficients());
        for (x, y) in product.into_iter().zip((a * b).coefficients()) {
            assert_close!(x, y);
        }
    }

    #[test]
    fn layouts_name_every_blade_once() {
        for (layout, grades) in [
            (MOTOR, vec![0, 2, 4]),
            (PLANE, vec![1]),
            (LINE, vec![2]),
            (POINT, vec![3]),
        ] {
            let mut found: Vec<_> =
                layout.iter().map(|n| blade_named::<Pga3>(n).1).collect();
            found.sort_unstable();
            let mut expected = blades::<Pga3>();
            expected.retain(|blade| grades.contains(&blade.grade()));
            expected.sort_unstable();
            assert_eq!(found, expected);
        }
    }
}
