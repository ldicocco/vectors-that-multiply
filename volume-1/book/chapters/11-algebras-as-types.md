# Chapter 11 · Algebras as Types

So far every basis vector had the square 1. That was the rule of Chapter 1: a vector times
itself is its length squared, and lengths of arrows are positive. But the machinery of the
last chapter does not care. When two equal factors meet, it could replace them by another
number just as well.

This small freedom has large consequences. If one basis vector squares to 1 and three others
to $-1$, the algebra describes the spacetime of special relativity. If one squares to 0, the
algebra contains points and lines that need not pass through the origin, and all rigid
motions. So we do not want one engine for each case. We want one engine and a declaration
that says which algebra is meant.

It should not be possible to mix them up. A vector of space and an event of spacetime both
have components, but multiplying them is nonsense, and a compiler can know that.

**In this chapter you will learn:**

- what the signature of an algebra is, and what the squares 1, $-1$ and 0 mean
  geometrically;
- how to describe an algebra by a Rust type that has no values worth storing;
- how traits can carry constants and types, not only methods;
- how a small macro writes the repetitive part;
- why adding velocities close to the speed of light is a multiplication.

## Signatures

A geometric algebra is determined by its basis vectors and their squares. Different basis
vectors always anticommute. Mathematicians count: $p$ vectors with the square 1, $q$ with
$-1$ and $r$ with 0. The triple is the **signature**, and the algebra is called
$\mathcal{G}(p,q,r)$. This explains the name of the algebra of the plane,
$\mathcal{G}(2,0,0)$, and that of space, $\mathcal{G}(3,0,0)$.

The product of two basis blades needs one more step now. The factors that both contain,
which AND finds, do not simply vanish. Each pair leaves its square behind:

```rust
/// The product of two basis blades: a sign (or 0), and the resulting blade.
pub fn blade_product<A: Algebra>(a: Blade, b: Blade) -> (i8, Blade) {
    let square = |index: u32| A::BASIS[index as usize].1;
    let squares: i8 = a.common(b).factors().map(square).product();
    (a.order_sign(b) * squares, a.symmetric_difference(b))
}
```

If one of these squares is 0, the whole product is 0. The function returns the sign, which
can now be 1, $-1$ or 0, and the blade.

The proof of associativity still holds. Whichever way you tidy up a word, the same letters
cancel in pairs, and so the same squares are multiplied.

## Three little algebras

What do the squares mean? The smallest examples have a single basis vector $u$. Their
elements are $a + bu$, two numbers, and we know one of them already: with $u^2 = -1$ they
are the complex numbers. The example `code/examples/ch11_small_algebras.rs` declares all
three:

```rust
algebra! {
    /// Complex numbers: the basis vector squares to -1.
    pub Complex: [i = -1]
}
algebra! {
    /// Split-complex numbers: it squares to 1.
    pub Split: [j = 1]
}
algebra! {
    /// Dual numbers: it squares to 0.
    pub DualNumbers: [eps = 0]
}
```

The names are the usual ones. Complex numbers with $i^2 = -1$, **split-complex** numbers
with $j^2 = 1$, and **dual numbers** with $\varepsilon^2 = 0$. The program computes the
powers of $1 + u$ in each of them:

```text
powers of 1 + u
u² = -1 1 + i,  2 i,  -2 + 2 i,  -4,  -4 - 4 i
u² = 1  1 + j,  2 + 2 j,  4 + 4 j,  8 + 8 j,  16 + 16 j
u² = 0  1 + eps,  1 + 2 eps,  1 + 3 eps,  1 + 4 eps,  1 + 5 eps
```

The first row turns: each multiplication by $1 + i$ is an eighth of a full turn, with a
stretch by $\sqrt2$. After four steps we are at $-4$, on the opposite side.

The second row doubles. Since $(1 + j)^2 = 2(1 + j)$, the element never leaves its
direction. That is a strange property for something that is not an ordinary number. It also
has no inverse: $(1 + j)(1 - j) = 1 - j^2 = 0$.

The third row counts. $(1 + \varepsilon)^n = 1 + n\varepsilon$, because every term with
$\varepsilon^2$ disappears. Look at it once more: the derivative of $x^n$ at $x = 1$ is $n$.
This is not a coincidence, and Chapter 20 turns it into a method that computes derivatives.

There is a common picture. In Chapter 5, the elements $e^{I\theta}$ were the points of a
circle. Put $u$ into the exponential series, and sort the terms with even and odd powers:

$$
e^{\varphi u} = \cos\varphi + u\sin\varphi \qquad \text{if } u^2 = -1
$$

$$
e^{\varphi u} = 1 + \varphi u \qquad \text{if } u^2 = 0
$$

$$
e^{\varphi u} = \cosh\varphi + u\sinh\varphi \qquad \text{if } u^2 = 1
$$

The functions $\cosh$ and $\sinh$ are the series of cosine and sine with all signs positive
(Appendix D). The points lie on a circle, a straight line and a hyperbola:

![The exponentials of a vector u with the square −1, 0 or 1 lie on a circle, a line or a hyperbola.](../images/ch11-three-circles.svg)

So multiplying by $e^{\varphi u}$ moves along a circle, which is a **rotation**; or along a
line, which will turn out to be a **translation**; or along a hyperbola, which is a change
of velocity, a **boost**. The sign of one square decides between three kinds of motion.
Chapter 16 makes this precise, with one formula for all three.

## An algebra is a type

Now to the design. Which algebra a multivector belongs to is known when we write the
program, and it never changes at run time. In Rust, facts of this kind belong into types. We
describe an algebra by a type that implements this trait:

```rust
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
```

A trait can contain more than methods, and this one uses both other possibilities.

**An associated constant.** `BASIS` lists the names and squares of the basis vectors. It is
a constant of the *type*. No value is needed to ask for it: `G3::BASIS` works, and generic
code writes `A::BASIS`.

**An associated type.** A multivector has $2^n$ coefficients, 8 for space and 16 for
spacetime. We want to store them in an array, whose length is part of its type. So each
algebra must say which array type it uses. The type has a parameter of its own, `T`, because
the coefficients may be `f64` or whole numbers or something else. An associated type with a
parameter is called a *generic associated type*.

> [!NOTE]
> The obvious alternative is a struct with constant parameters,
> `Multivector<const P: usize, const Q: usize, const R: usize>`, that contains an array
> `[f64; 1 << (P + Q + R)]`. Stable Rust does not accept a calculation with generic
> parameters in the length of an array, at least not in the version used for this book.
> Naming the algebras is also more readable, and it allows each one to name its basis
> vectors.

The bounds after the colon say what an algebra type must be able to do. They look odd, since
nobody wants to compare or print the type `G3` itself. The reason is `derive`: for a generic
struct `Multivector<A, T>`, the line `#[derive(Clone, Copy, Debug, PartialEq)]` demands the
same traits of `A`. With the bounds in the trait, this is settled once.

## Letting a macro write it

For every algebra we need a struct, the list, the array type, and a function that fills the
array. Only the names and the squares differ. A **macro by example** writes such code from a
pattern:

```rust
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
```

Read the pattern in the first line like this. `$(#[$doc:meta])*` accepts any number of
attributes, and doc comments are attributes. `$visibility:vis $name:ident` accepts `pub G3`.
In the brackets, `$( $vector:ident = $square:expr ),*` accepts a list with commas, such as
`e1 = 1, e2 = 1`. The code below is what the compiler inserts. A `$( … ),*` in it is
repeated for each entry of the list, and `stringify!` turns the name `e1` into the text
`"e1"`.

The length of the array is `1 << n`, where $n$ is the length of a list that the macro writes
out on the spot. It is a calculation, but one without generic parameters, so it is allowed:
the compiler knows the result when it reads the type. `$crate` stands for the library's own
path, so that the macro also works in other crates, as in the example above.

The algebras of this volume are then six declarations:

```rust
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
```

`pub G3` expands to `pub struct G3;`, a struct without fields. It is a **zero-sized type**:
its values occupy no memory, and we will never create one. It is a name that the compiler
can compute with.

## What the compiler now knows

Chapter 12 defines `Multivector<A, T>`, where `A` is one of these types. A multivector of
space and one of spacetime are then *different types*, and mixing them is an error:

```rust
//! A multivector of spacetime is not a multivector of space.

use bladeworks::Multivector;
use bladeworks::algebra::{G3, Sta};

fn length_squared(vector: Multivector<G3>) -> f64 {
    (vector * vector).scalar()
}

pub fn nonsense(event: Multivector<Sta>) -> f64 {
    length_squared(event)
}
```

```text
error[E0308]: mismatched types
  --> compile_fail/ch11_mixed_algebras.rs:12:20
   |
12 |     length_squared(event)
   |     -------------- ^^^^^ expected `Multivector<G3>`, found `Multivector<Sta>`
   |     |
   |     arguments to this function are incorrect
   |
   = note: expected struct `Multivector<G3>`
              found struct `Multivector<Sta>`
note: function defined here
  --> compile_fail/ch11_mixed_algebras.rs:7:4
   |
 7 | fn length_squared(vector: Multivector<G3>) -> f64 {
   |    ^^^^^^^^^^^^^^ -----------------------
```

The check costs nothing when the program runs. A library that stores the signature in a
field would have to compare it in every product, or trust the caller.

With the function `blade_product`, generic code can also ask questions about an algebra.
Which of its blades square to 1, to $-1$, to 0?

```rust
/// Prints which blades of an algebra square to 1, -1 and 0.
fn squares<A: Algebra>(name: &str) {
    println!("{name}");
    for square in [1, -1, 0] {
        let names: Vec<String> = blades::<A>()
            .into_iter()
            .filter(|&blade| blade_product::<A>(blade, blade).0 == square)
            .map(|blade| match blade_name::<A>(blade) {
                name if name.is_empty() => "1".to_owned(),
                name => name,
            })
            .collect();
        if !names.is_empty() {
            println!("  {square:2}: {}", names.join(" "));
        }
    }
}
```

```text
squares of the basis blades
plane
   1: 1 e1 e2
  -1: e12
space
   1: 1 e1 e2 e3
  -1: e12 e13 e23 e123
spacetime
   1: 1 g0 g01 g02 g03 g123
  -1: g1 g2 g3 g12 g13 g23 g012 g013 g023 g0123
projective space
   1: 1 e1 e2 e3
  -1: e12 e13 e23 e123
   0: e0 e01 e02 e03 e012 e013 e023 e0123
```

The function takes the algebra as a type parameter and is called as
`squares::<Sta>("spacetime")`. The table is a map of what lies ahead. A bivector that
squares to $-1$ generates a rotation, one that squares to $1$ a boost, one that squares to 0
a translation. In the plane and in space there are only rotations. In spacetime, `g12`,
`g13`, `g23` are the rotations, and `g01`, `g02`, `g03` the boosts, one for each direction
of space. In projective space the translations are `e01`, `e02` and `e03`.

## At work: velocities that do not add up

Walk forward at 5 km/h in a train that travels at 100 km/h, and a person on the platform
sees you move at 105 km/h. Near the speed of light this rule is wrong. A particle at
$\frac45$ of the speed of light, seen from a rocket that itself flies at $\frac45$, does not
reach $\frac85$. Nothing overtakes light.

Volume 3 derives the correct rule. Here is a preview, because we have just built the algebra
for it. A velocity is a direction in spacetime: so many units of time, so many of space.
Write $\frac45$ as $5 + 4j$, with 5 parts time and 4 parts space, and combine two velocities
by *multiplying* the split-complex numbers:

$$
(5 + 4j)(5 + 4j) = 25 + 16 + 40j = 41 + 40j
$$

The combined speed is $\frac{40}{41}$, about 98% of the speed of light. The general rule
follows in the same way from $(1 + uj)(1 + vj)$: the ratio of the two parts is
$\frac{u + v}{1 + uv}$, which is Einstein's formula. For small velocities the product $uv$
in the denominator is tiny, and the velocities add up as on the train.

```rust
// A speed of 4/5 of the speed of light, as 5 + 4 j: add another one to it.
let speed = Multivector::<Split, i64>::from(5) + Multivector::basis(0) * 4;
let light = Multivector::<Split, i64>::from(1) + Multivector::basis(0);
println!("\n4/5 and 4/5: {}", speed * speed);
println!("4/5 and 1:   {}", speed * light);
```

```text
4/5 and 4/5: 41 + 40 j
4/5 and 1:   9 + 9 j
```

The second line adds the speed of light itself, $1 + j$. The result, $9 + 9j$, is the speed
of light again. The strange element that does not change its direction has a meaning: light
has the same speed for everybody.

In spacetime, light travels along vectors that square to zero although they are not zero.
The program checks two of them:

```rust
// Two directions of length 1 can add up to a direction of length 0.
let [time, x] = [0, 1].map(Multivector::<Sta, i64>::basis);
println!("\n(g0 + g1)² = {}", (time + x) * (time + x));
let [plus, minus] = [3, 4].map(Multivector::<Cga3, i64>::basis);
println!("(e4 + e5)² = {}", (plus + minus) * (plus + minus));
```

```text
(g0 + g1)² = 0
(e4 + e5)² = 0
```

The second one belongs to the conformal algebra, where such vectors represent *points*.
Chapter 19 explains what a point has to do with a ray of light.

## Common confusions

**"If a vector can square to $-1$, what is its length?"** The square is still the useful
quantity, but it is no longer the square of a length measured with a ruler. In spacetime its
sign tells time from space. Chapter 1's rule becomes: a vector times itself is a *number*,
given by the signature.

**"Are the areas of space that square to $-1$ the same as vectors that do?"** They have the
same square, but different grades. The even part of $\mathcal{G}(3,0,0)$ happens to have the
same multiplication table as an algebra with two basis vectors of square $-1$, the
quaternions. Such coincidences are common among small algebras. The grade says what an
element *means*.

**"Why not decide the signature at run time?"** A program for experimenting with algebras
might want to. Then the coefficients would live in a `Vec`, and mismatches would be found
only while running. For physics the algebra is a decision made at the desk.

## Summary

- The signature $(p, q, r)$ counts the basis vectors with squares $1$, $-1$ and $0$. It
  determines the algebra.
- The square of $u$ decides whether $e^{\varphi u}$ follows a circle, a line or a hyperbola:
  rotation, translation or boost.
- A type that implements the trait `Algebra` stands for one algebra. Associated constants
  and associated types carry its data. Its values have size zero.
- A macro by example declares an algebra in one line.
- Mixing algebras is a compile error, and the check has no cost at run time.

## Exercises

1. Which elements $a + bj$ of the split-complex numbers have no inverse? And which dual
   numbers?
   *Hint:* multiply by $a - bu$. The result is a number.

2. Declare an algebra with one time and *one* space direction. Print its table of squares,
   and compare it with that of the plane.
   *Hint:* `[t = 1, x = -1]`. What does the single bivector generate?

3. Compute $(5 + 4j)^3$ by hand. Which speed is it? Why can repeated boosts never reach the
   speed of light?
   *Hint:* $a^2 - b^2$ is multiplied by $5^2 - 4^2 = 9$ at each step. What would it have to
   be for light?

4. Find an algebra with more than one basis vector, of signature $(p, q, 0)$, in which the
   product of all basis vectors squares to $1$ and commutes with all vectors.
   *Hint:* use Exercise 4 of Chapter 10, and count what the $q$ negative squares add. Three
   basis vectors are enough.

5. Write a function `signature::<A>() -> (usize, usize, usize)` that computes $(p, q, r)$
   from `A::BASIS`.
   *Hint:* `iter().filter(…).count()` three times, or one `fold`.
