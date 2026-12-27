# Multivectors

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
{{#include ../../../bladeworks/src/scalar.rs:scalar}}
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
{{#include ../../../bladeworks/src/multivector.rs:multivector}}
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
{{#include ../../../bladeworks/src/multivector.rs:collect}}
```

The implementation *adds* terms of the same blade, and this decision makes the rest short.
Addition of two multivectors is one line: take the terms of both, one list after the other,
and collect.

```rust
{{#include ../../../bladeworks/src/multivector.rs:linear}}
```

Compare this with the operators for `Vector2` in Chapter 2. There we wrote the components
out, and it was clear and fast. Here we cannot write them out, because we do not know how
many there are. The iterators say what happens to each term, whatever the number.

## The product

Multiply every term with every term:

$$
\Big(\sum_a x_a\,a\Big)\Big(\sum_b y_b\,b\Big) = \sum_{a,b} x_a y_b\,(ab)
$$

The function `blade_product` knows $ab$: a sign and a blade. What remains is to add
$\pm x_a y_b$ in the right place:

```rust
{{#include ../../../bladeworks/src/multivector.rs:product}}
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
{{#include ../../code/examples/ch12_engine.rs:space}}
```

```text
{{#include ../../code/output/ch12_engine.txt:1:4}}
```

`type M = …` saves us from repeating the parameters, and `[0, 1, 2].map(M::basis)` makes the
three basis vectors at once. Check the second line: $\mathbf{a}\mathbf{b}\mathbf{a}$ is a
vector, as you showed in the exercises of Chapter 4. The last two lines show once more that
the order matters. For numbers, $(a+b)(a-b)$ and $a^2 - b^2$ are the same. Here they differ
by the bivector $\mathbf{b}\mathbf{a} - \mathbf{a}\mathbf{b}$.

## At work: the clock that stayed behind

Another algebra needs only another type:

```rust
{{#include ../../code/examples/ch12_engine.rs:spacetime}}
```

```text
{{#include ../../code/output/ch12_engine.txt:5:5}}
```

The vector describes a journey: 5 seconds of time, and 3 light-seconds of distance. Its
square is $5^2 - 3^2 = 16$, because in spacetime the basis vector `g1` squares to $-1$.
Relativity says that the square root of this number is the time shown by a clock that made
the journey, 4 seconds. The people who stayed at home have measured 5. Volume 3 explains
why. The engine has only applied a signature.

## Printing

A formula should look like a formula, sorted by grade, with names such as `e12`:

```rust
{{#include ../../../bladeworks/src/multivector.rs:display}}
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
{{#include ../../../bladeworks/src/multivector.rs:exact_laws}}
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
{{#include ../../../bladeworks/src/multivector.rs:from_plane}}
```

For space the conversion writes `e3 * e1 * area.zx`, and the engine turns $\mathbf{e}_{31}$
into $-\mathbf{e}_{13}$ by itself. A test then multiplies in both ways and compares:

```rust
{{#include ../../../bladeworks/src/multivector.rs:agreement}}
```

This is the promise from Chapter 7. The products of `space.rs` were derived with the trick
of moving $I$ to the front, one formula at a time. The engine knows only XOR and counting.
If both made a mistake, it would have to be the same mistake. The example shows one such
pair of results:

```rust
{{#include ../../code/examples/ch12_engine.rs:compare}}
```

```text
{{#include ../../code/output/ch12_engine.txt:6:7}}
```

## What generality costs

```rust
{{#include ../../code/examples/ch12_engine.rs:sizes}}
```

```text
{{#include ../../code/output/ch12_engine.txt:8:8}}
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
