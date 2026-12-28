# Chapter 1 · Anatomy of a Geometric Algebra Library

The engine of Volume 1 fits on a page. For every pair of nonzero coefficients it finds the
resulting blade with an exclusive or, looks up the sign, and adds the product in the right
place. That is all a geometric product is, and it was the right design for learning. But a
robot controller composes motors thousands of times per second. For each product of two of
them, the engine visits sixteen by sixteen places to find the 48 that matter:

![All pairs of blades of `Pga3`, ordered by grade. A product of two motors needs 48 of 256.](../images/ch01-pairs.svg)

Every geometric algebra library is an answer to the question of what to do about that. Some
precompute the signs, some store only what can be different from zero, some generate code,
and some translate everything into matrices. The answers differ in speed. They also differ
in the mistakes that the compiler can catch, and in how much of the algebra a user can still
reach. This chapter lays the designs side by side and measures the starting point, so that
the rest of Part I can say what each step has gained.

**In this chapter you will learn:**

- the four usual ways to represent a multivector: dense, sparse, typed and as a matrix;
- what each of them costs for the same product;
- where the time in a product goes, and which part of it can be avoided;
- how to compare two designs without fooling yourself;
- the baseline of `bladeworks`, which the next chapters try to beat.

## Four representations

Take one product, for example that of two rotors of space. What has to be in memory before
it can be computed?

**Dense.** The type `Multivector<A>` of Volume 1 stores a coefficient for every blade of the
algebra, $2^n$ of them, whether it is zero or not. One type holds everything: vectors,
rotors, motors, spheres, and sums that nobody has a name for. Its product is one loop for
all algebras. In exchange, most of what it stores is usually zero. A motor fills 8 of 16
places in `Pga3`, and a sphere 5 of 32 in `Cga3`.

**Sparse.** One can store a list of terms instead, each with its blade and its coefficient.
The library now has such a type, and we need it soon for something else:

```rust
/// An element of the algebra `A`, stored as its nonzero terms.
#[derive(Clone, Debug, PartialEq)]
pub struct Sparse<A, T = f64> {
    terms: BTreeMap<Blade, T>,
    algebra: PhantomData<A>,
}

/// Adds up terms; several terms with the same blade are summed.
impl<A: Algebra, T: Coefficient> FromIterator<(Blade, T)> for Sparse<A, T> {
    fn from_iter<I: IntoIterator<Item = (Blade, T)>>(list: I) -> Self {
        let mut terms = BTreeMap::new();
        for (blade, x) in list {
            let sum = match terms.remove(&blade) {
                Some(before) => before + x,
                None => x,
            };
            if !sum.is_zero() {
                terms.insert(blade, sum);
            }
        }
        Self {
            terms,
            algebra: PhantomData,
        }
    }
}

impl<A: Algebra, T: Coefficient> Sparse<A, T> {
    /// The terms, ordered by the bit patterns of their blades.
    pub fn terms(&self) -> impl Iterator<Item = (Blade, &T)> {
        self.terms.iter().map(|(&blade, x)| (blade, x))
    }

    /// The coefficient of a blade, or `None` if there is no such term.
    pub fn get(&self, blade: Blade) -> Option<&T> {
        self.terms.get(&blade)
    }

    /// Multiplies term by term and keeps the products that `keep` accepts, as in
    /// [`Multivector`].
    fn product(&self, rhs: &Self, keep: impl Fn(u32, u32, u32) -> bool) -> Self {
        let pairs = self
            .terms()
            .flat_map(|a| rhs.terms().map(move |b| (a, b)))
            .filter_map(|((a, x), (b, y))| {
                let (sign, blade) = blade_product::<A>(a, b);
                let kept = keep(a.grade(), b.grade(), blade.grade());
                let product = || x.clone() * y.clone();
                match sign {
                    1 if kept => Some((blade, product())),
                    -1 if kept => Some((blade, -product())),
                    _ => None,
                }
            });
        pairs.collect()
    }

    /// The outer product.
    pub fn wedge(&self, rhs: &Self) -> Self {
        self.product(rhs, |r, s, k| k == r + s)
    }

    /// Every product written backward.
    pub fn reverse(&self) -> Self {
        let sign = |blade: Blade, x: T| if blade.reverse_sign() == 1 { x } else { -x };
        self.terms()
            .map(|(blade, x)| (blade, sign(blade, x.clone())))
            .collect()
    }
}

/// The geometric product.
impl<A: Algebra, T: Coefficient> Mul for &Sparse<A, T> {
    type Output = Sparse<A, T>;

    fn mul(self, rhs: Self) -> Sparse<A, T> {
        self.product(rhs, |_, _, _| true)
    }
}
```

The product is the one you know: all pairs of terms, the sign from the table, and equal
blades added up. The list is a `BTreeMap`, so the terms are always in the same order. There
is one difference in the requirements. The dense type copies its numbers freely and asks for
`Scalar`, which includes `Copy`. The sparse one asks for less:

```rust
/// What the coefficients of a sparse multivector must be able to do.
///
/// Unlike [`Scalar`], it does not ask for `Copy`.
pub trait Coefficient:
    Clone + Add<Output = Self> + Mul<Output = Self> + Neg<Output = Self>
{
    /// Is this zero, so that the term can be left out?
    fn is_zero(&self) -> bool;
}

impl<T: Scalar> Coefficient for T {
    fn is_zero(&self) -> bool {
        *self == T::ZERO
    }
}
```

So its coefficients may own memory. In Chapter 3 they will be polynomials, and in Chapter 5
exact sums of floats. For ordinary numbers in small algebras it is a bad deal. Every product
allocates memory for its result, and that alone takes longer than the whole arithmetic.
Sparse multivectors are at their best where dense ones are impossible: an algebra with 30
basis vectors has $2^{30}$ blades, more than a billion, and each dense element would take
8 gigabytes.

**Typed.** The types `Vector3`, `Bivector3` and `Rotor3` of Volume 1, Part II have fields
for the coefficients that can be different from zero, and no others. *Which grades are
there* is part of the type, and is decided before the program runs. The price is the number
of types and of products between them. Each has to be written, by a person (Chapter 2) or by
a program (Chapter 3).

**Matrices.** Volume 1, Chapter 9 found three matrices that multiply like
$\mathbf{e}_1$, $\mathbf{e}_2$ and $\mathbf{e}_3$, the matrices of Pauli. With them, every
multivector of space is a 2×2 matrix of complex numbers, and the geometric product is the
product of matrices:

```rust
/// A complex number, `re + i im`.
#[derive(Clone, Copy)]
struct Complex<T> {
    re: T,
    im: T,
}

/// A multivector of space as a 2×2 matrix of complex numbers, as in Volume 1, Chapter
/// 9.
#[derive(Clone, Copy)]
struct Matrix<T>([[Complex<T>; 2]; 2]);

impl<T: Scalar> Matrix<T> {
    /// `e1`, `e2` and `e3` are the matrices of Pauli, and `e123` is `i`.
    fn of(m: Multivector<G3, T>) -> Self {
        let [s, x, y, xy, z, xz, yz, xyz] =
            std::array::from_fn(|bits| m[Blade::from_bits(bits as u32)]);
        Self([
            [
                Complex {
                    re: s + z,
                    im: xyz + xy,
                },
                Complex {
                    re: x - xz,
                    im: yz - y,
                },
            ],
            [
                Complex {
                    re: x + xz,
                    im: yz + y,
                },
                Complex {
                    re: s - z,
                    im: xyz - xy,
                },
            ],
        ])
    }

    fn times(self, rhs: Self) -> Self {
        let entry = |row: usize, column: usize| {
            let term = |k: usize| {
                let (a, b) = (self.0[row][k], rhs.0[k][column]);
                let re = a.re * b.re - a.im * b.im;
                let im = a.re * b.im + a.im * b.re;
                Complex { re, im }
            };
            let (p, q) = (term(0), term(1));
            Complex {
                re: p.re + q.re,
                im: p.im + q.im,
            }
        };
        Self([[entry(0, 0), entry(0, 1)], [entry(1, 0), entry(1, 1)]])
    }
}
```

There is such a matrix representation for each of our algebras. It lets you use the fast
matrix libraries that exist already. But look at the entries. The scalar part and the
$\mathbf{e}_3$ part are mixed into the same number, and to read off a grade you have to take
the matrix apart again.

## The same product, four times

The program `ch01_four_ways` multiplies the same elements in all four ways and checks that
the results agree. The numbers are of the type `Counted`, which you know from Volume 1,
Chapter 22: it counts how often it is multiplied. The first pair of columns is for two
elements with all eight coefficients, the second for two rotors:

```text
                 any two elements     two rotors
                 numbers   times      numbers   times
dense                  8      64            8      16
sparse                 8      64            4      16
matrix                 8      32            8      32
typed                  –       –            4      16

all results agree: true
```

For arbitrary elements, the matrices win with half of the multiplications. That is no error.
Multiplying complex numbers in a table is a cleverer way to compute the same 64 products of
coefficients, just as there are clever ways to multiply large matrices. For large algebras
the advantage grows. A library that must multiply *arbitrary* elements of a 10-dimensional
algebra should use matrices, or one of the fast methods that correspond to them.

For rotors the picture turns around. The matrix does not know that half of the coefficients
are zero. It cannot see it either, because every entry of the matrix of a rotor is
different from zero. The other three need 16 multiplications: the dense product because it
tests for zero, the sparse one because the zeros are not in its list, and the typed one
because nobody ever wrote the superfluous products down.

And in practice, we nearly always multiply elements of a known kind. In this volume, hardly
any task starts from a multivector in which all grades are present. For the design of a
library, this is the most important observation, and the next two chapters start from it.

| | Memory for a motor | Any element? | Grades visible? | What the compiler checks |
|---|---|---|---|---|
| dense | 128 bytes | yes | yes, at run time | the algebra |
| sparse | a list, on the heap | yes | yes, at run time | the algebra |
| typed | 64 bytes | no | yes, in the type | the algebra and the grades |
| matrix | 256 bytes | yes | no | the size of the matrix |

(The matrix in the last row is a 4×4 matrix of complex numbers with 16 bytes each. There are
smaller representations for motors, but not one that shows the grades.)

## Where the time goes

Two motors need 48 multiplications. A modern processor core can start several of them in
each cycle, and has more than three billion cycles per second. So the arithmetic alone
should take only a few nanoseconds. The engine takes about seventy. What does it do in the
rest of the time?

To find out, we take the product apart and remove one task after the other. Here are two
simpler versions of the product of two motors, stored densely as 16 numbers:

```rust
// The product of two motors, with less and less to decide.
let motors: Vec<[f64; 16]> = inputs
    .motors
    .iter()
    .map(|m| std::array::from_fn(|i| m[Blade::from_bits(i as u32)]))
    .collect();
let signs: [[f64; 16]; 16] = std::array::from_fn(|a| {
    std::array::from_fn(|b| {
        let [a, b] = [a, b].map(|bits| Blade::from_bits(bits as u32));
        f64::from(algebra::blade_product::<Pga3>(a, b).0)
    })
});
let all_pairs = |x: &[f64; 16], y: &[f64; 16]| {
    let mut sum = [0.0; 16];
    for (a, (x, signs)) in x.iter().zip(&signs).enumerate() {
        for (b, (y, sign)) in y.iter().zip(signs).enumerate() {
            sum[a ^ b] += sign * x * y;
        }
    }
    sum
};
let list = motor_pairs();
let listed = |x: &[f64; 16], y: &[f64; 16]| {
    let mut sum = [0.0; 16];
    for &(a, b, c, sign) in &list {
        sum[c] += sign * x[a] * y[b];
    }
    sum
};
```

The first one, `all_pairs`, multiplies all 256 pairs and never asks whether a number is
zero. The table contains the signs as floats, with 0 where the product vanishes. The second,
`listed`, runs through a list of the 48 pairs that count, prepared before the measurement:

```rust
/// All pairs of blades of two motors whose product is not zero: the places of the two
/// factors and of the result, and the sign.
fn motor_pairs() -> Vec<(usize, usize, usize, f64)> {
    let even = || blades::<Pga3>().into_iter().filter(|b| b.grade() % 2 == 0);
    even()
        .flat_map(|a| even().map(move |b| (a, b)))
        .map(|(a, b)| (a, b, table::blade_product::<Pga3>(a, b)))
        .filter(|(_, _, (sign, _))| *sign != 0)
        .map(|(a, b, (sign, c))| (a.index(), b.index(), c.index(), f64::from(sign)))
        .collect()
}
```

A third version has no loop at all. The 48 products are written out in the source. It stems
from Chapter 3, where a program writes it.

| Product of two motors | Median | Fastest to slowest |
|---|---|---|
| the engine: test for zero, look up the sign | 69 ns | 67 to 71 |
| all 256 pairs, no test | 91 ns | 85 to 95 |
| the list of 48 pairs | 33 ns | 32 to 33 |
| 48 products, written out | 4.9 ns | 4.7 to 5.1 |

(Apple M4 Pro, Rust 1.101, release build. How these numbers are made is described in
Appendix B.)

Look at the last two rows. They compute the same 48 products (the list version also
multiplies each by its sign), and one takes almost seven times as long as the other. The
difference is *finding* the numbers. The list has to be read from memory, the three places
in it have to be checked against the length of the arrays, and, worst of all, the compiler
does not know that two neighboring entries of the list write to different places. So it must
do one after the other. When the products are written out, all places are known. The
compiler puts the numbers into registers, and lets the processor compute several of them at
the same time.

This confirms what Volume 1 suspected: *the multiplications are not the problem*. A better
loop is not going to help much either. The gain comes from having no loop.

## A fair comparison

It is easy to win a comparison if you are allowed to set it up. These are the rules for the
rest of this volume:

- **The same task.** Two programs are compared by what a user wants, such as "move a
  thousand points", not by an operation that only one of them has.
- **The same result.** The results are compared, by the program itself or by a test of the
  library.
- **The same numbers.** Single precision against single precision.
- **Counts and times.** Counts are the same on every machine and are checked in the tests of
  the book. Times are measured on one machine, which is named, and are not checked. The
  programs print them only if you start them with the word `times`.
- **Overlap is a tie.** Every time comes with the fastest and the slowest of 21 samples. If
  the ranges of two programs overlap, neither has won.

There is a sixth rule that no program can check. The author of a comparison knows one side
better than the other. In this volume that side is geometric algebra, and the ordinary
solutions with vectors and matrices deserve the more suspicious look whenever they lose.

## At work: the baseline

Four tasks will come back at the end of the next chapters. They are written once, for any
type of numbers, so that the same code can be counted and timed:

```rust
/// A task with its name.
type Task<T> = (&'static str, fn(&Inputs<T>));

/// The four tasks, each of them a thousand times.
impl<T: Scalar> Inputs<T> {
    const TASKS: [Task<T>; 4] = [
        ("compose two motors", Self::compose),
        ("move a point", Self::move_points),
        ("meet a line in a plane", Self::meet),
        ("meet three spheres", Self::meet_spheres),
    ];

    fn compose(&self) {
        let pairs = self.motors.iter().zip(self.motors.iter().rev());
        finish(pairs.map(|(&a, &b)| a * b))
    }

    fn move_points(&self) {
        let motor = self.motors[0];
        let points = self.points.iter();
        finish(points.map(|&point| motor * point * motor.reverse()))
    }

    fn meet(&self) {
        let pairs = self.planes.iter().zip(&self.lines);
        finish(pairs.map(|(&plane, &line)| plane.wedge(line)))
    }

    fn meet_spheres(&self) {
        let triples = self.spheres.iter().zip(self.spheres.iter().cycle().skip(1));
        let triples = triples.zip(self.spheres.iter().rev());
        finish(triples.map(|((&a, &b), &c)| a.wedge(b).wedge(c)))
    }
}

/// Computes all results. The compiler must not drop them, although nobody reads them.
fn finish<R>(results: impl Iterator<Item = R>) {
    results.for_each(|result| {
        black_box(result);
    });
}
```

The first three use `Pga3`: compose two motors, move a point with $M P \widetilde{M}$, and
find the point in which a line meets a plane. The last one is conformal: three spheres meet
in two points, and the outer product of three vectors of `Cga3` finds them, as a surveyor
does with three distances. Two details matter for measuring. Every task works on a thousand
different inputs, since a single one would be cached in every possible way. And every result
goes through `black_box`, or the compiler would notice that nobody reads it, and leave out
the work.

```text
for one item              pairs of blades   multiplications
compose two motors                    256                48
move a point                          512                68
meet a line in a plane                256                12
meet three spheres                   2048                50
```

The middle column counts the pairs that the engine visits and the right one those that it
multiplies. For the spheres, 50 multiplications hide among 2048 candidates. The times:

| For one item | Median | Fastest to slowest |
|---|---|---|
| compose two motors | 69 ns | 67 to 71 |
| move a point | 147 ns | 117 to 179 |
| meet a line in a plane | 41 ns | 36 to 47 |
| meet three spheres | 228 ns | 217 to 260 |

The times follow the middle column more than the right one. Meeting a line in a plane needs
only 12 multiplications, a quarter of what the motors need, but more than half of their
time.

Is this slow? It depends on what you do. A program that finds the position of a satellite
once per second can compute with this engine for the rest of its life. All programs of
Volumes 1 to 3 did, and their longest runs take seconds. A laser scanner that delivers a
million points per second would need a seventh of a second for each second of data, only to
move the points once. That is a processor core at work for something that should cost nearly
nothing.

So speed is not a virtue in itself. It decides which tasks a tool can be used for. The
engine stays, for another reason too: it is so simple that one can trust it, and it will be
the judge for all the faster code to come.

## Common confusions

**"Sparse is efficient because zeros cost nothing."** Zeros cost little in an array of 16
numbers. Lists cost a lot: memory has to be allocated, and the processor cannot guess where
the next term is. Sparse structures pay off when nearly everything is zero *and* the size is
large.

**"Matrices are faster since the hardware is made for them."** The hardware is made for long
rows of independent numbers. Whether they are entries of a matrix or coefficients of a motor
is unknown to it. Chapter 4 makes use of this.

**"The engine with a table is the end of the line for general code."** A loop over all pairs
is. General *source* code is not: it can be specialized for each type before the program
runs, by the compiler or by a generator.

## Summary

- A multivector can be stored densely, as a list of terms, in a type for its grades, or as a
  matrix. Dense storage is simple, lists serve large algebras and unusual coefficients,
  types know their grades, and matrices are best for arbitrary elements.
- For two rotors, the matrix needs 32 multiplications and the others 16. For arbitrary
  elements of the same algebra it is 32 against 64.
- In a small product most of the time goes into finding the numbers, not into multiplying
  them. Two motors take 69 ns in the engine and 5 ns if the 48 products are written out.
- A comparison names the task, checks the results, counts, gives the spread of the times,
  and names the machine.
- The slow engine remains as the reference for tests.

## Exercises

1. How many numbers does a dense multivector of `Cga3` store, and how many of them are used
   by a sphere, a circle, a pair of points and a motor? *Hint:* the grades are 1, 2, 3, and
   0, 2, 4 together. The numbers of blades are those in Pascal's triangle.

2. Count the additions in `ch01_four_ways` as well. Who needs the fewest for two rotors?
   *Hint:* `count` already returns them. Not every addition is necessary: the first one adds
   to zero.

3. `all_pairs` is slower than the engine, although it does nothing but arithmetic. Estimate
   how many operations it does, and compare with the 48 that are needed. *Hint:* each of the
   256 pairs has two multiplications and one addition.

4. Write the product of two sparse multivectors so that it collects all terms in a `Vec`,
   sorts them by blade and adds neighbors. Is it faster than the `BTreeMap` for small
   algebras? *Hint:* `sort_unstable_by_key` and `chunk_by`. Measure with
   `volume_4::timing::measure`.

5. In an algebra with 30 basis vectors that square to 1, multiply
   $1 + \mathbf{e}_1\mathbf{e} _{30}$ by itself with `Sparse`. What do you expect? What would
   the dense type need? *Hint:* the macro `algebra!` accepts such an algebra, and
   `Blade::from_bits(1 | 1 << 29)` is the plane. For more than five basis vectors, the signs
   come from the counting of Volume 1, Chapter 10 instead of the table.

6. Take a library from Appendix A that you can build, and find out which of the four
   representations it uses. *Hint:* look at the definition of its type for a rotor or a
   motor, and at what is stored in it.
