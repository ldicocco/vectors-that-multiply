# Chapter 12 · Multivectors

We have the parts of an engine: blades that multiply with XOR, and algebras that know their
squares. This chapter assembles them. A multivector is a list of numbers, one for each
blade. Multiplying two of them means multiplying every term of one with every term of the
other and adding up. The program for this is about twenty lines long, and it works for the
plane, for space, for spacetime and for algebras that nobody has declared yet.

An engine this general is a good place to get something wrong. So the second half of the
chapter is about trust. We will check algebraic laws in *exact* arithmetic, and then set the
engine against the types of Parts I and II. The two were written in completely different
ways, and they have to agree.

**In this chapter you will learn:**

- how to store a multivector of any algebra;
- which abilities of numbers the algebra needs, and how to state that with a trait;
- how `FromIterator` and iterator chains replace index arithmetic;
- how the product loop works, and what it costs;
- how to test laws without rounding errors;
- when to use the engine, and when to use hand-written types.

## Numbers are a parameter

Until now, coefficients were always `f64`. But the products of the algebra need only
addition, subtraction and multiplication. Whole numbers have those too, and with them a test
can ask for equality instead of closeness. In Chapter 20 the coefficients will be dual
numbers, which carry derivatives along. So the type of the coefficients should be a
parameter, and a trait says what is required of it:

```rust
/// Numbers that can be added, subtracted and multiplied.
///
/// That is all the products of the algebra need, so whole numbers qualify: tests use
/// them to check algebraic laws exactly.
pub trait Scalar:
    Copy
    + PartialEq
    + Debug
    + Display
    + Add<Output = Self>
    + AddAssign
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Neg<Output = Self>
{
    /// The number zero.
    const ZERO: Self;
    /// The number one.
    const ONE: Self;
}

impl Scalar for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
}

impl Scalar for i64 {
    const ZERO: Self = 0;
    const ONE: Self = 1;
}
```

The trait has no methods of its own, only two constants. The rest is a list of **supertraits**:
a type can be a `Scalar` only if it can already do the things in the list. In return, a
function with the bound `T: Scalar` may use all of them. `Add<Output = Self>` demands that
the sum of two such numbers is a number of the same type, which `Add` alone does not
promise.

Division is not on the list. Whole numbers do not have it, in the sense we need, and no
product uses it. A second trait `Real` adds division and functions such as the square root,
for code that needs them.

## Storage

```rust
/// An element of the geometric algebra `A`, with coefficients of type `T`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Multivector<A: Algebra, T: Scalar = f64> {
    /// The coefficient of every blade, indexed by the blade's bit pattern.
    coefficients: A::Coefficients<T>,
}

impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// The multivector with every coefficient zero.
    pub fn zero() -> Self {
        Self {
            coefficients: A::filled(T::ZERO),
        }
    }

    /// The multivector with a single term.
    pub fn term(blade: Blade, coefficient: T) -> Self {
        [(blade, coefficient)].into_iter().collect()
    }

    /// The `index`-th basis vector, counted from 0.
    ///
    /// # Panics
    ///
    /// Panics if the algebra has fewer basis vectors.
    pub fn basis(index: u32) -> Self {
        Self::term(Blade::vector(index), T::ONE)
    }

    /// Every blade with its coefficient.
    pub fn terms(&self) -> impl Iterator<Item = (Blade, T)> {
        (0..)
            .map(Blade::from_bits)
            .zip(self.coefficients.as_ref().iter().copied())
    }
}
```

The struct has two parameters. `A` says which algebra it is, and `T = f64` gives the default
for the second, so that `Multivector<G3>` means a multivector of space with ordinary decimal
numbers. The only field is the array that the algebra has chosen. The coefficient of a blade
stands at the position given by its bits, so finding it needs no search.

The method `terms` lists all blades with their coefficients. The range `(0..)` has no end,
but `zip` stops when the shorter partner does, and that is the array. Nothing in the method
mentions the number of dimensions.

A multivector is created from terms by the standard trait `FromIterator`, the one that
`collect` uses:

```rust
/// Adds up terms; several terms with the same blade are summed.
impl<A: Algebra, T: Scalar> FromIterator<(Blade, T)> for Multivector<A, T> {
    fn from_iter<I: IntoIterator<Item = (Blade, T)>>(terms: I) -> Self {
        let mut sum = Self::zero();
        for (blade, coefficient) in terms {
            sum.coefficients.as_mut()[blade.index()] += coefficient;
        }
        sum
    }
}

impl<A: Algebra, T: Scalar> Index<Blade> for Multivector<A, T> {
    type Output = T;

    fn index(&self, blade: Blade) -> &T {
        &self.coefficients.as_ref()[blade.index()]
    }
}

impl<A: Algebra, T: Scalar> From<T> for Multivector<A, T> {
    fn from(scalar: T) -> Self {
        Self::term(Blade::SCALAR, scalar)
    }
}
```

The implementation *adds* terms of the same blade, and this decision makes the rest short.
Addition of two multivectors is one line: take the terms of both, one list after the other,
and collect.

```rust
impl<A: Algebra, T: Scalar> Add for Multivector<A, T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        self.terms().chain(rhs.terms()).collect()
    }
}

impl<A: Algebra, T: Scalar> Neg for Multivector<A, T> {
    type Output = Self;

    fn neg(self) -> Self {
        self.map(|_, coefficient| -coefficient)
    }
}

impl<A: Algebra, T: Scalar> Sub for Multivector<A, T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl<A: Algebra, T: Scalar> Mul<T> for Multivector<A, T> {
    type Output = Self;

    fn mul(self, scale: T) -> Self {
        self.map(|_, coefficient| coefficient * scale)
    }
}

impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// Changes every coefficient with a function of its blade and its value.
    pub fn map(self, change: impl Fn(Blade, T) -> T) -> Self {
        self.terms()
            .map(|(blade, coefficient)| (blade, change(blade, coefficient)))
            .collect()
    }
}
```

Compare this with the operators for `Vector2` in Chapter 2. There we wrote the components
out, and it was clear and fast. Here we cannot write them out, because we do not know how
many there are. The iterators say what happens to each term, whatever the number.

## The product

Multiply every term with every term:

$$
\Big(\sum_a x_a\thinspace a\Big)\Big(\sum_b y_b\thinspace b\Big) = \sum_{a,b} x_a y_b\thinspace (ab)
$$

The function `blade_product` knows $ab$: a sign and a blade. What remains is to add
$\pm x_a y_b$ in the right place:

```rust
impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// Multiplies term by term and keeps the products that `keep` accepts.
    ///
    /// `keep` receives the grades of the left factor, the right factor and the result.
    fn product(self, rhs: Self, keep: impl Fn(u32, u32, u32) -> bool) -> Self {
        let mut sum = Self::zero();
        for (a, x) in self.terms().filter(|&(_, x)| x != T::ZERO) {
            for (b, y) in rhs.terms().filter(|&(_, y)| y != T::ZERO) {
                let (sign, blade) = blade_product::<A>(a, b);
                if !keep(a.grade(), b.grade(), blade.grade()) {
                    continue;
                }
                let target = &mut sum.coefficients.as_mut()[blade.index()];
                match sign {
                    1 => *target += x * y,
                    -1 => *target += -(x * y),
                    _ => {} // a basis vector with square 0
                }
            }
        }
        sum
    }
}

/// The geometric product.
impl<A: Algebra, T: Scalar> Mul for Multivector<A, T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.product(rhs, |_, _, _| true)
    }
}
```

The parameter `keep` is a filter for the next chapter, in which other products are made by
leaving terms out. The geometric product keeps all of them.

The private method uses a loop with `+=` where the rest of the file uses iterators. It could
be written with `flat_map` and `collect`, but the three cases for the sign would be harder
to follow. Whole numbers of type `i8` cannot be multiplied with a `T`, and a `match` says
exactly what is meant: add, subtract, or nothing.

Terms with the coefficient zero are skipped. A vector of space, stored as a multivector, has
five zeros among its eight coefficients, so this saves more than half of the work for each
factor.

> [!WARNING]
> With floating-point numbers, skipping zeros is not quite the same as multiplying by them.
> Zero times infinity is `NaN`, and the engine never sees that product. For finite numbers
> there is no difference in the value.

The example `code/examples/ch12_engine.rs` calculates with whole numbers in space:

```rust
type M = Multivector<G3, i64>;
let [e1, e2, e3] = [0, 1, 2].map(M::basis);

let a = e1 * 2 + e2;
let b = e1 - e3 * 3;
println!("a b   = {}", a * b);
println!("a b a = {}", a * b * a);
println!("(a + b)(a - b) = {}", (a + b) * (a - b));
println!("a a - b b      = {}", a * a - b * b);
```

```text
a b   = 2 - e12 - 6 e13 - 3 e23
a b a = 3 e1 + 4 e2 + 15 e3
(a + b)(a - b) = -5 + 2 e12 + 12 e13 + 6 e23
a a - b b      = -5
```

`type M = …` saves us from repeating the parameters, and `[0, 1, 2].map(M::basis)` makes the
three basis vectors at once. Check the second line: $\mathbf{a}\mathbf{b}\mathbf{a}$ is a
vector, as you showed in the exercises of Chapter 4. The last two lines show once more that
the order matters. For numbers, $(a+b)(a-b)$ and $a^2 - b^2$ are the same. Here they differ
by the bivector $\mathbf{b}\mathbf{a} - \mathbf{a}\mathbf{b}$.

## At work: the clock that stayed behind

Another algebra needs only another type:

```rust
let [t, x] = [0, 1].map(Multivector::<Sta, i64>::basis);
let event = t * 5 + x * 3;
println!("(5 g0 + 3 g1)² = {}", event * event);
```

```text
(5 g0 + 3 g1)² = 16
```

The vector describes a journey: 5 seconds of time, and 3 light-seconds of distance. Its
square is $5^2 - 3^2 = 16$, because in spacetime the basis vector `g1` squares to $-1$.
Relativity says that the square root of this number is the time shown by a clock that made
the journey, 4 seconds. The people who stayed at home have measured 5. Volume 3 explains
why. The engine has only applied a signature.

## Printing

A formula should look like a formula, sorted by grade, with names such as `e12`:

```rust
impl<A: Algebra, T: Scalar> fmt::Display for Multivector<A, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let by_grade = blades::<A>().into_iter();
        write_terms(f, by_grade.map(|b| (self[b], blade_name::<A>(b))))
    }
}
```

`blades::<A>()` lists the blades sorted by grade, `self[b]` uses the `Index` implementation
from above, and `write_terms` is the function that Chapter 2 wrote for vectors of the plane.
The names come from the declaration of the algebra.

## Testing laws exactly

The tests in `plane.rs` compared both sides of a law with `assert_close!`. With whole
numbers, `assert_eq!` is possible, and a wrong sign cannot hide behind a tolerance. The
function below checks eight laws for one algebra. The coefficients are random digits, so all
numbers stay small and nothing overflows:

```rust
/// Checks laws that hold in every geometric algebra, in exact arithmetic.
fn check_laws<A: Algebra>() {
    let mut random = Random::new(21);
    for _ in 0..20 {
        let [a, b, c] = std::array::from_fn(|_| digits::<A>(&mut random));
        assert_eq!((a * b) * c, a * (b * c));
        assert_eq!(a * (b + c), a * b + a * c);
        assert_eq!((a * b).reverse(), b.reverse() * a.reverse());
        assert_eq!((a * b).involute(), a.involute() * b.involute());
        assert_eq!(a.wedge(b).wedge(c), a.wedge(b.wedge(c)));
        assert_eq!(a.wedge(b).contract(c), a.contract(b.contract(c)));
        assert_eq!((a * b).scalar(), (b * a).scalar());

        let v = a.grade(1);
        assert_eq!(v * b, v.contract(b) + v.wedge(b));
    }
}

#[test]
fn laws_hold_in_every_algebra() {
    check_laws::<G2>();
    check_laws::<G3>();
    check_laws::<Pga2>();
    check_laws::<Pga3>();
    check_laws::<Sta>();
    check_laws::<Cga3>();
}
```

The function is generic, with the algebra as its parameter, and the test calls it for six
algebras. The first law, associativity, is the most valuable one. Most mistakes one can make
in the signs destroy it, though not all: Exercise 3 has one that does not. Some of the laws
use the outer product and the contraction, which Chapter 13 introduces.

What have we shown? For these algebras the laws hold for twenty random triples of
multivectors, each with all blades present. That is strong evidence for the code. The proof
for all algebras was in Chapter 10.

## Two witnesses

The engine satisfies the laws, but is it the *same* algebra as the one of Parts I and II?
The laws alone cannot tell. An engine in which every square had the opposite sign would pass
them too, because it would be a perfectly good geometric algebra, only not the one we want.
The hand-written types convert into multivectors by `From`:

```rust
impl From<Vector2> for Multivector<G2> {
    fn from(v: Vector2) -> Self {
        Self::basis(0) * v.x + Self::basis(1) * v.y
    }
}

impl From<Even2> for Multivector<G2> {
    fn from(z: Even2) -> Self {
        let e12 = Self::basis(0) * Self::basis(1);
        Self::from(z.scalar) + e12 * z.bivector.xy
    }
}
```

For space the conversion writes `e3 * e1 * area.zx`, and the engine turns $\mathbf{e} _{31}$
into $-\mathbf{e} _{13}$ by itself. A test then multiplies in both ways and compares:

```rust
#[test]
fn the_engine_agrees_with_the_hand_written_types() {
    type M2 = Multivector<G2>;
    type M3 = Multivector<G3>;
    let mut random = Random::new(22);
    for _ in 0..100 {
        let (a, b, c) = (random.vector2(), random.vector2(), random.vector2());
        assert_close!(M2::from(a) * M2::from(b), M2::from(a * b));
        assert_close!(M2::from(a * b) * M2::from(c), M2::from(a * b * c));
        assert_close!(M2::from(a * b) * M2::from(b * c), {
            M2::from(a * b * (b * c))
        });

        let (a, b, c) = (random.vector3(), random.vector3(), random.vector3());
        assert_close!(M3::from(a) * M3::from(b), M3::from(a * b));
        assert_close!(M3::from(a * b) * M3::from(c), M3::from(a * b * c));
        assert_close!(M3::from(a.wedge(b)), M3::from(a).wedge(b.into()));
        assert_close!(M3::from(a.contract(b.wedge(c))), {
            M3::from(a).contract(M3::from(b).wedge(c.into()))
        });

        // Even and odd elements with all their parts.
        let (even, odd) = (a * b, a * b * c);
        let (even2, odd2) = (b * c, c * a * b);
        assert_close!(M3::from(even) * M3::from(even2), M3::from(even * even2));
        assert_close!(M3::from(even) * M3::from(odd2), M3::from(even * odd2));
        assert_close!(M3::from(odd) * M3::from(even2), M3::from(odd * even2));
        assert_close!(M3::from(odd) * M3::from(odd2), M3::from(odd * odd2));
    }
}
```

This is the promise from Chapter 7. The products of `space.rs` were derived with the trick
of moving $I$ to the front, one formula at a time. The engine knows only XOR and counting.
If both made a mistake, it would have to be the same mistake. The example shows one such
pair of results:

```rust
// The hand-written space of Part II and the engine give the same product.
let mut random = Random::new(12);
let (u, v) = (random.vector3(), random.vector3());
let by_engine = Multivector::from(u) * Multivector::from(v);
println!("engine:  {by_engine:.3}");
println!("by hand: {:.3}", Multivector::from(u * v));
```

```text
engine:  96.559 - 60.022 e12 + 36.441 e13 + 1.176 e23
by hand: 96.559 - 60.022 e12 + 36.441 e13 + 1.176 e23
```

## What generality costs

```rust
println!(
    "bytes: Vector3 {}, Multivector<G3> {}, Multivector<Sta> {}, G3 {}",
    { size_of::<Vector3>() },
    { size_of::<Multivector<G3>>() },
    { size_of::<Multivector<Sta>>() },
    { size_of::<G3>() }
);
```

```text
bytes: Vector3 24, Multivector<G3> 64, Multivector<Sta> 128, G3 0
```

A vector of space is three numbers, 24 bytes. As a multivector it is eight, 64 bytes. The
algebra itself, `G3`, takes no space, as promised.

Memory is the smaller part of the cost. The engine asks at run time which blades are
present, looks up squares and counts swaps, for a product that the module `space` does in
nine multiplications. Chapter 22 measures the difference and removes a part of it with a
table. Volume 4 removes the rest, by letting the compiler do the work of the loop. Until
then the rule is simple:

- Use `plane` and `space` for programs that calculate a lot in two or three dimensions.
  Their types also say more: a `Rotor3` is a rotation, while a `Multivector<G3>` can be
  anything.
- Use the engine for exploring, for testing, and for algebras that have no hand-written
  types.

## Common confusions

**"Where is the type for a vector now?"** There is none in the engine. A multivector whose
terms all have grade 1 is a vector, but the compiler does not know it. This is the price of
one type for everything, and the main reason why libraries for daily use have many types.
Volume 4, Chapter 2 is about the ways to get both.

**"Why is there `From<T>` but no `2.0 * m`?"** `m * 2.0` works. For the other order we would
have to implement `Mul<Multivector<A, T>>` for *every* `T: Scalar`, and Rust's orphan rule
forbids implementing a foreign trait for a bare type parameter. `Vector2` could do it,
because `f64` is one concrete type.

**"Can the coefficients be complex numbers?"** Yes, if you write the trait implementation.
Think first about whether you need them. Often the algebra has an element that squares to
$-1$ and also has a geometric meaning.

## Summary

- `Multivector<A, T>` stores one coefficient of type `T` for each blade of the algebra `A`,
  indexed by the bits of the blade.
- `Scalar` lists what the products need from numbers: addition, subtraction and
  multiplication, but not division.
- `FromIterator` adds terms of the same blade. Sums, scaling and conversions are then short
  iterator chains.
- The product multiplies all pairs of terms and asks `blade_product` for sign and place.
- Laws are tested exactly with whole numbers, in six algebras. A second test compares the
  engine with the hand-written types.
- The engine is general but slow. For heavy work in a fixed algebra, use specialized types.

## Exercises

1. How many multiplications of coefficients does the engine do for the product of two
   vectors of space? How many for two general multivectors of `Cga3`?
   *Hint:* count the pairs of terms that are not zero.

2. Implement `Sum` for `Multivector<A, T>`, and use it to add a list of forces.
   *Hint:* `fold` with `Self::zero()`, or `flat_map` over the terms of all of them.

3. Break the engine on purpose. Change `>> 1` to `>> 0` at the beginning of `swaps`, and run
   the tests of the library. Which ones fail? Why do the laws still hold?
   *Hint:* the changed function also counts the factors that both blades contain. What does
   that do to the squares? Undo the change afterwards.

4. Add a type for fractions with whole numerator and denominator, and implement `Scalar` for
   it. Then solve $\mathbf{x}\mathbf{b} = M$ exactly.
   *Hint:* `ZERO` is `0/1`. Reduce by the greatest common divisor after each operation, or
   `PartialEq` will be wrong.

5. A journey consists of two parts, $\mathbf{u} = 5\gamma_0 + 3\gamma_1$ and
   $\mathbf{v} = 5\gamma_0 - 3\gamma_1$, there and back. Which time does the traveling clock
   show at the end, and which time does one show that has stayed?
   *Hint:* the traveler's clock adds up the lengths of the parts. The other one shows the
   length of the sum.
