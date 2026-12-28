# Chapter 3 · Generating Code

Writing out the product of two motors by hand means copying 48 terms without a single wrong
sign. You would not want to do it twice. All the information is in the table of blades that
Volume 1 computes in a few lines. So let a program that knows the table write the Rust.

Code generation has a bad name, earned by build steps that nobody understands. Done with
care, it is one of the more honest tools there are. The generator of this chapter is short.
Its output is a file that you can open and read, and tests compare it with the slow engine in
exact integers. A wrong sign has nowhere to hide.

**In this chapter you will learn:**

- how to turn a product of multivectors into formulas, with the engine you already have;
- how to print formulas as Rust;
- why the matrix of a motion falls out of the same calculation;
- how a condition such as $M\widetilde{M} = 1$ makes formulas shorter;
- where generated code belongs: in a file, a build script or a macro.

![The generator, and the test that watches it.](../images/ch03-generator.svg)

## Numbers that are formulas

What is the first coefficient of the product of two rotors? If you ask the engine with
numbers, it answers with a number. We want the formula. So we should ask with letters.

The engine does not care what its coefficients are, as long as they can be added, multiplied
and negated. So here is a type of coefficients that remembers everything that is done to it:

```rust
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
```

A `Polynomial` is a sum of products of variables, such as $a_0b_1 - 2a_1b_0$. The products
are sorted, so that $a_0b_1$ and $b_1a_0$ are recognized as the same. When two terms cancel,
they disappear. That is all the symbolic algebra we need.

A polynomial owns memory, so it cannot be `Copy`, and the dense `Multivector` refuses it.
The sparse one of Chapter 1 accepts it. This was the reason to write it.

Now build a multivector whose coefficients are letters. For this, we have to decide in which
order the numbers of a type are stored. The generated functions work on plain arrays, and a
*layout* is a list with the names of the blades:

```rust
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
```

`element::<Pga3>('a', MOTOR)` is the motor with the coefficients $a_0$ to $a_7$. The layouts
allow names such as `e31`, for $-\mathbf{e} _{13}$, and `e032`. So we can use the signs that
make formulas symmetric, and that the types of Chapter 2 use. The function `blade_named`
finds out the sign by multiplying the basis vectors in the order in which they are written.

With these pieces, a formula for the product of two motors is a product of two motors:

```rust
let (a, b) = (element::<Pga3>('a', MOTOR), element::<Pga3>('b', MOTOR));
let formulas = read(&(&a * &b), MOTOR);
```

No line of code in this book deserves its generality more than the type parameter of the
engine. It was introduced in Volume 1, Chapter 12, to test with integers. Since then it has
served for derivatives, for counting, and now for writing programs.

## Printing Rust

What remains is to print the formulas:

```rust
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
```

The rest, breaking long sums into lines, is not interesting. This is what comes out, in the
file `generated.rs` of the library:

```rust
/// The product of two motors: a rotor, and `e0123` times a rotor.
pub fn compose<T: Scalar>(
    a: &[T; 8], b: &[T; 8],
) -> [T; 8] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] - a[2] * b[3] + a[3] * b[2],
        a[0] * b[2] + a[1] * b[3] + a[2] * b[0] - a[3] * b[1],
        a[0] * b[3] - a[1] * b[2] + a[2] * b[1] + a[3] * b[0],
        a[0] * b[4] - a[1] * b[5] - a[2] * b[6] - a[3] * b[7] + a[4] * b[0]
            - a[5] * b[1] - a[6] * b[2] - a[7] * b[3],
        a[0] * b[5] + a[1] * b[4] - a[2] * b[7] + a[3] * b[6] + a[4] * b[1]
            + a[5] * b[0] - a[6] * b[3] + a[7] * b[2],
        a[0] * b[6] + a[1] * b[7] + a[2] * b[4] - a[3] * b[5] + a[4] * b[2]
            + a[5] * b[3] + a[6] * b[0] - a[7] * b[1],
        a[0] * b[7] - a[1] * b[6] + a[2] * b[5] + a[3] * b[4] + a[4] * b[3]
            - a[5] * b[2] + a[6] * b[1] + a[7] * b[0],
    ]
}
```

There are the 48 products. You can see the structure of Chapter 2 in them: the first four
lines are the product of two rotors, and the other four contain two such products.

The conformal algebra is no more work than the projective one. Three spheres meet in a pair
of points, and Chapter 11 will need this. Here is the first half:

```rust
/// The circle in which two spheres meet.
pub fn meet_spheres<T: Scalar>(
    a: &[T; 5], b: &[T; 5],
) -> [T; 10] {
    [
        a[1] * b[2] - a[2] * b[1],
        -a[0] * b[2] + a[2] * b[0],
        a[0] * b[1] - a[1] * b[0],
        a[0] * b[3] - a[3] * b[0],
        a[1] * b[3] - a[3] * b[1],
        a[2] * b[3] - a[3] * b[2],
        a[0] * b[4] - a[4] * b[0],
        a[1] * b[4] - a[4] * b[1],
        a[2] * b[4] - a[4] * b[2],
        a[3] * b[4] - a[4] * b[3],
    ]
}
```

The function is generic over `Scalar`, although it was written by a program. So it can be
called with `f32`, with dual numbers for derivatives, and with integers for the test. This is
the test:

```rust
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
```

Look at what is compared: random *whole* numbers, exactly, with the dense engine and its
table. If a formula had a wrong sign or a wrong index, the difference would not be small. It
would be a wrong number, sooner or later in one of the runs.

## A sandwich

The most frequent operation is not a single product. It is the sandwich
$M P \widetilde{M}$ that moves a point. Let the program calculate it with letters: $a_0$ to
$a_7$ for the motor, and $x_0$ to $x_3$ for the point, where $x_3$ is its weight. The first
coefficient of the result has 12 terms:

```text
x' for any motor:   12 terms
x' for length 1:    11 terms
-2 a0 a2 x2 + 2 a0 a3 x1 + 2 a0 a5 x3 + 2 a1 a2 x1 + 2 a1 a3 x2 - 2 a1 a4 x3 - 2 a2 a2 x0 - 2 a2 a7 x3 - 2 a3 a3 x0 + 2 a3 a6 x3 + x0
```

Each term consists of three factors and needs two multiplications. The four coefficients
together have 40 terms, so the point costs 80. The second line of the output has one term
less. What happened there?

In the 12 terms, $x_0$ occurs four times:

$$
(a_0^2 + a_1^2 - a_2^2 - a_3^2)\thinspace x_0
$$

But the numbers $a_0$ to $a_7$ do not come from anywhere. They belong to a motor, and it has
length 1:

$$
a_0^2 + a_1^2 + a_2^2 + a_3^2 = 1
$$

So the bracket is $1 - 2a_2^2 - 2a_3^2$. This is the form that you find in every textbook for
the matrix of a quaternion. The generator gets it by a substitution. It replaces $a_0^2$ by
$1 - a_1^2 - a_2^2 - a_3^2$ wherever it occurs:

```rust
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
```

This is the place where a generator would like to become a computer algebra system. Which
substitution makes the formulas shorter? In general that is a hard question. Here somebody
who knows the subject has answered it, in one line. For the few conditions that occur in
geometry, this is enough.

## The matrix was there all along

Look again at the formula for the new $x_0$. Every term contains exactly one $x$. That has to
be so, because a sandwich is linear in the thing in the middle. We can collect what is
multiplied with $x_0$, with $x_1$, with $x_2$ and with $x_3$, and these four sums depend on
the motor only. They are one row of a matrix.

```rust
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
```

So the matrix of a rigid motion is the sandwich with the point taken out. The generator
prints it as a function too. Products that occur in several entries are computed once, at the
beginning:

```rust
/// The matrix that moves points like a motor of length 1.
pub fn point_matrix<T: Scalar>(
    a: &[T; 8],
) -> [[T; 4]; 4] {
    let p01 = a[0] * a[1];
    let p02 = a[0] * a[2];
    let p03 = a[0] * a[3];
    let p05 = a[0] * a[5];
    let p06 = a[0] * a[6];
    let p07 = a[0] * a[7];
    let p11 = a[1] * a[1];
    let p12 = a[1] * a[2];
    let p13 = a[1] * a[3];
    let p14 = a[1] * a[4];
    let p16 = a[1] * a[6];
    let p17 = a[1] * a[7];
    let p22 = a[2] * a[2];
    let p23 = a[2] * a[3];
    let p24 = a[2] * a[4];
    let p25 = a[2] * a[5];
    let p27 = a[2] * a[7];
    let p33 = a[3] * a[3];
    let p34 = a[3] * a[4];
    let p35 = a[3] * a[5];
    let p36 = a[3] * a[6];
    let twice = |x: T| x + x;
    [
        [
            T::ONE - twice(p22 + p33),
            twice(p03 + p12),
            twice(-p02 + p13),
            twice(p05 - p14 - p27 + p36),
        ],
        [
            twice(-p03 + p12),
            T::ONE - twice(p11 + p33),
            twice(p01 + p23),
            twice(p06 + p17 - p24 - p35),
        ],
        [
            twice(p02 + p13),
            twice(-p01 + p23),
            T::ONE - twice(p11 + p22),
            twice(p07 - p16 + p25 - p34),
        ],
        [
            T::ZERO,
            T::ZERO,
            T::ZERO,
            T::ONE,
        ],
    ]
}
```

You can now count what it costs to move a point:

```text
multiplications to move a point of weight 1 with a motor
all terms written out           60
the matrix                      21
each point after that            9
```

Written out term by term, each point costs 60 multiplications, if its weight is 1. The matrix
costs 21 once, and after that 9 for each point. For a single point, matrix and point together
make 30, half of the direct formula. This may surprise you, since the matrix seems to be a
detour. But it computes $a_1a_2$ once, where the direct formula computes it again for every
$x$.

There is a third way, the one of Chapter 2: first $q\thinspace \mathbf{x}$, then the product with
$\widetilde{q}$, then the shift. As the library writes it, it takes 51 multiplications.

This is worth remembering whenever somebody claims that motors are more efficient than
matrices, or the other way round. *Composing* two motors takes 48 multiplications, and
composing two motions as 3×4 matrices 36. A motor has 8 numbers to store, a matrix 12.
*Applying* a motion to many points is cheapest with a matrix. They are two forms of the same
map, the generator derives one from the other, and a program can use both.

## Where does generated code live?

There are three usual places.

**A file in the repository.** A command writes it, and from then on it is a file like any
other. This library does it so:

```sh
cd bladeworks && cargo run --example generate
```

You can read the file, search in it, and see in a pull request what has changed. The danger
is that somebody edits it by hand, or changes the generator and forgets the file. A test
prevents both:

```rust
#[test]
fn the_generated_file_is_up_to_date() {
    assert!(
        source() == include_str!("generated.rs"),
        "run `cargo run --example generate` in bladeworks/"
    );
}
```

**A build script.** Cargo runs a file `build.rs` before it compiles the crate, and the crate
includes what the script has written. Then the code can never be out of date. In exchange,
everybody who uses your crate must compile the generator and run it at least once, and what
it wrote lies in a directory with a long name where nobody looks. This is the right place if
the code depends on the machine, for example on a library that is installed there.

**A procedural macro.** This is a function that the compiler calls with a piece of source
code and that returns another one. A user could write `product!(Pga3, MOTOR * MOTOR)`
wherever a product is needed. That is comfortable, and the library `geometric_algebra` of
Appendix A shows how far one can take the idea of describing algebras in a small language.
But a macro needs a crate of its own, and in practice other crates that parse Rust. Its
output is invisible unless one asks for it.

The course prefers the first. The rule behind it is simple. If the output changes less often
than the program is compiled, compute it once and keep it.

## What the compiler adds

The generated functions contain nothing but array accesses and arithmetic. One thing happens
to them in a release build that is useful to know: *inlining*. The compiler copies such a
function to the place where it is called. If some of the arguments are known there, it
computes with them in advance. If a motor is a pure translation, written as a constant in
your program, the products with its 1 disappear. Those with its zeros stay, since $0\cdot x$
is not 0 for every float: $x$ may be infinite. A generator that knows the zeros does better
(Exercise 5).

There is another limit. Look at $a_0b_0 - a_1b_1 - a_2b_2 - a_3b_3$. It could be computed as
$(a_0b_0 - a_1b_1) - (a_2b_2 + a_3b_3)$, with two of the three additions independent of each
other. The compiler does not do this, because floating-point addition is not associative, and
the last digit would be different. For the same reason, it does not replace $xy + z$ by the
single instruction *fused multiply-add*, which rounds once instead of twice. Your program
says what is to be computed, and the compiler keeps to the letter.

And terms that cancel are invisible to it. The compiler could never have found the
condition $M\widetilde{M} = 1$, since it is nowhere in the program. It knows the arithmetic,
and the generator knows the geometry. That is a good division of labor.

## At work: the tasks once more

The generator writes ten functions, two of them for matrices. These are the eight products,
with the number of terms:

```text
function              terms
compose_rotors           16
compose                  48
meet_planes              12
meet_plane_line          12
join_points              12
join_line_point          12
meet_spheres             20
meet_circle_sphere       30
```

And these are the times, together with those of the types from Chapter 2:

| For one item | Engine | By hand | Generated |
|---|---|---|---|
| compose two motors | 69 ns | 5.3 ns (5.1 to 5.3) | 4.9 ns (4.9 to 5.0) |
| meet a line in a plane | 41 ns | 1.25 ns (1.20 to 1.25) | 1.29 ns (1.24 to 1.38) |
| meet three spheres | 228 ns | – | 3.9 ns (3.6 to 3.9) |
| move a point, one motion for all | 147 ns | 4.7 ns (4.4 to 4.8) | 1.63 ns (1.55 to 1.64) |
| move a point, each with its own motion | – | 4.7 ns (4.5 to 4.8) | 4.8 ns (4.5 to 4.8) |

(Apple M4 Pro, Rust 1.101. The two columns on the right show the median and the spread, and
the engine's times are those of Chapter 1.)

Between handwritten and generated code there is little to choose in the first two rows. The
generated product of two motors is 7% faster, and in the second row there is a tie. This is
good news for both. The structure $q + pI$ that made the code of Chapter 2 readable costs
next to nothing, and the generator does not lose anything by ignoring it. For the spheres
nobody has written the products by hand, and nobody needs to. The generated ones are almost
sixty times faster than the engine.

In the last two rows the generated function is the matrix. If one motion moves all the
points, the matrix is made once and wins clearly. If each point has a motion of its own, it
has to be made each time. Then the advantage is gone, and there is a tie. A program that
moves the parts of a machine, with ten thousand points on each part, is in the first
situation. One that moves a million molecules, each with three atoms, is closer to the
second.

## Common confusions

**"Generated code is unreadable."** This one is as readable as a formula. What makes
generated code hard to read is a generator that takes a shortcut, such as names like `t1` to
`t97`.

**"Symbolic algebra finds the best formula."** Ours finds *a* formula, without terms that
cancel. The best one is another matter. The matrix of a rotation can be had with fewer
multiplications and more additions, and it is not clear that this would be faster.

**"Then we do not need the engine any more."** The generator runs on its sparse sister, and
the test runs on it. It is the source from which the fast code is made.

## Summary

- An engine that is generic over its numbers can compute with letters. The result is a
  formula for each coefficient of a product.
- A generator has three parts: a polynomial, a layout that names the coefficients, and a
  function that prints.
- A sandwich is linear in its middle. Taking out the middle gives a matrix: 21
  multiplications for a motor, and 9 more for each point.
- A condition such as $M\widetilde{M} = 1$ has to be put in by somebody who knows it. The
  compiler cannot know.
- A generated file in the repository, together with a test that it is up to date, is easy to
  read and to review.
- Generated and handwritten products are equally fast. The generator makes it cheap to have
  many of them.

## Exercises

1. Multiply the dual numbers $a_0 + a_1\varepsilon$ and $b_0 + b_1\varepsilon$ with the
   sparse engine and letters. *Hint:* declare an algebra with one basis vector that squares
   to 0, and a layout with two names.

2. Generate the commutator product of two lines, and compare with `Line::commutator`. *Hint:*
   $\frac12(ab - ba)$. Without the factor $\frac12$, all terms have the factor 2, and
   `Function` accepts only 1 and $-1$. The commutator consists of the terms of $ab$ that
   change their sign in $ba$. So take the terms of grade 2 of $ab$.

3. How many terms has the product of two general elements of `Cga3`? How many lines would the
   function have? *Hint:* $4^5$, and no pair is zero. Would you want to have this function?

4. Generate the matrix that moves a plane. How does it differ from the one for points?
   *Hint:* a layout and a call of `unit_sandwich` are enough. Compare the last row of one
   with the last column of the other.

5. The motor of a translation has $a_0 = 1$ and $a_1 = a_2 = a_3 = a_4 = 0$. Use `replace`
   to simplify the product of a translation and a general motor. How many multiplications
   are left? *Hint:* replace a variable by the empty polynomial.

6. Write a build script that generates functions for a crate of your own. What has to be a
   build dependency? *Hint:* write the functions of `symbolic::products()` to a file in the
   directory in the variable `OUT_DIR`, after a line `use bladeworks::Scalar;`. Then use
   `include!(concat!(env!("OUT_DIR"), "/generated.rs"))`.
