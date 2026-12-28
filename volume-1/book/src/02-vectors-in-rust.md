# Vectors in Rust

Chapter 1 ran ahead. It multiplied vectors with a library that does not exist yet, as far as
you are concerned. This chapter begins to build it, with the part you already know: vectors
that can be added, scaled and measured with the dot product.

The mathematics here is what you learned at school. The work is in the Rust: a type whose
operators mean what they mean on paper, text that looks like a formula, and a way to test
statements about *all* vectors when numbers in a computer are not exact. These habits pay off
from Chapter 4 on, when the statements stop being obvious.

**In this chapter you will learn:**

- how to give a type the operators `+`, `-` and `*` through standard traits;
- what the dot product measures, and why it gives the work of a force;
- how to combine velocities, and why a ferry steers upstream;
- how to compare floating-point results;
- how to test a law on a thousand random vectors, reproducibly.

## A type for vectors

A vector of the plane is a pair of numbers, its components along two perpendicular unit
vectors $\mathbf{e}_1$ and $\mathbf{e}_2$:

$$
\mathbf{a} = x\,\mathbf{e}_1 + y\,\mathbf{e}_2
$$

The file `bladeworks/src/plane.rs` starts with exactly that:

```rust
{{#include ../../../bladeworks/src/plane.rs:vector}}
```

The derived traits deserve a look. `Clone` and `Copy` make a vector behave like a number:
passing it to a function does not move it away. `Default` gives the zero vector.
`PartialEq` compares component by component, and there is no `Eq`, because `f64` does not
have it either: the value `NaN` is not equal to itself.

The components are public fields. A `Vector2` has no invariant to protect: any two numbers
make a valid vector. Chapter 6 will meet a type where that is not true, and will hide its
field.

## Operators are traits

In Rust, `a + b` calls the method `add` of the trait `std::ops::Add`. A type that implements
the trait gets the operator:

```rust
{{#include ../../../bladeworks/src/plane.rs:linear}}
```

(The file also has `Div<f64>` and `AddAssign`, written in the same way.) Three details are
worth noticing.

**The type of the result is part of the trait.** Each implementation declares its `Output`.
Here it is always `Self`, but nothing says that it must be. In Chapter 4, the output of
`Vector2 * Vector2` will be a different type, and that is exactly what we need.

**Subtraction is defined by addition.** The line `self + -rhs` is the definition from algebra:
$\mathbf{a} - \mathbf{b}$ means $\mathbf{a} + (-\mathbf{b})$. One place knows how components
are added.

**Scaling has two implementations.** On paper, $3\mathbf{a}$ and $\mathbf{a}3$ are the same
and the first looks better. To Rust, `3.0 * a` is a call on the number: it needs
`impl Mul<Vector2> for f64`. We may write that implementation, although `f64` is not our
type, because our type `Vector2` appears in the trait's parameter. Rust's *orphan rule* asks
only that one of them be ours.

There is no implementation for adding a vector and a number. That is not an omission.
Position plus 1 has no meaning until you say in which direction, and the compiler says so.
This program is in `code/compile_fail/`, a directory of programs that must be rejected:

```rust
{{#include ../../code/compile_fail/ch02_vector_plus_number.rs}}
```

```text
{{#include ../../code/compile_fail/ch02_vector_plus_number.stderr}}
```

### Text that reads like a formula

The trait `Display` decides what `{}` prints. Every type of the library prints as a sum of
terms, so the work is done once, in a function that takes pairs of a coefficient and a name:

```rust
{{#include ../../../bladeworks/src/plane.rs:display}}
```

The function `write_terms`, in `bladeworks/src/display.rs`, leaves out terms that are zero,
joins the others with `+` or `-`, and passes the precision of `{:.3}` on to the
coefficients. So `Vector2::new(1.0, -2.5)` prints as `e1 - 2.5 e2`.

## The dot product

The dot product of two vectors is the number

$$
\mathbf{a} \cdot \mathbf{b} = a_1 b_1 + a_2 b_2 = |\mathbf{a}||\mathbf{b}|\cos\theta
$$

where $\theta$ is the angle between them. The first form is how you compute it, the second is
what it means: the length of $\mathbf{b}$ times the length of the shadow that $\mathbf{a}$
casts on the line of $\mathbf{b}$. It is positive when the vectors point roughly the same
way, zero when they are perpendicular, and negative when they point away from each other.

Why are the two forms equal? Look at the triangle with sides $\mathbf{a}$, $\mathbf{b}$ and
$\mathbf{a} - \mathbf{b}$. The components give

$$
|\mathbf{a} - \mathbf{b}|^2 = |\mathbf{a}|^2 + |\mathbf{b}|^2 - 2(a_1 b_1 + a_2 b_2)
$$

and the law of cosines gives the same with $|\mathbf{a}||\mathbf{b}|\cos\theta$ in place of
the bracket.

```rust
{{#include ../../../bladeworks/src/plane.rs:dot}}
```

The method `normalized` returns an `Option<Self>`. The zero vector has no direction, and
there are three common ways to say so: panic, return a vector of `NaN`, or let the type tell
the truth. The library always does the last. `bool::then` turns the condition into the
option: `Some` of the closure's result if the length is positive, `None` otherwise.

## At work: a ferry, and the work it does

A ferry crosses a river 180 m wide. It makes 3 m/s through the water, and the water moves
along the bank at 1.2 m/s. Velocities add as vectors: the velocity over ground is the
velocity through the water plus the velocity of the water.

![A ferry that steers straight across is carried downstream; steering upstream, it arrives opposite its start.](../images/ch02-ferry.svg)

If the captain steers straight across, the ferry lands downstream. To arrive on the opposite
side, the ferry must cancel the current with part of its own speed, which leaves less for
the crossing. By Pythagoras, what is left is $\sqrt{3^2 - 1.2^2}$ m/s. The example
`code/examples/ch02_ferry.rs` computes the heading, and says `None` if the river is faster
than the ferry:

```rust
{{#include ../../code/examples/ch02_ferry.rs:heading}}
```

The rest is vector arithmetic that looks like the formulas:

```rust
{{#include ../../code/examples/ch02_ferry.rs:crossing}}
```

```text
{{#include ../../code/output/ch02_ferry.txt:1:2}}
```

Steering straight is faster by five seconds, and 72 m from where the passengers want to be.

The dot product enters when we ask how much energy the crossing takes. A force does **work**
only along the direction of motion: work is $\mathbf{F} \cdot \mathbf{d}$. The drag of the
water has a component against the motion and one along the bank, and only the first one
counts:

```rust
{{#include ../../code/examples/ch02_ferry.rs:work}}
```

```text
{{#include ../../code/output/ch02_ferry.txt:3:3}}
```

## Comparing numbers that are almost equal

Computers store most decimal fractions inexactly, so `0.1 + 0.2 == 0.3` is `false`. A test
that compares computed vectors with `==` would fail for the wrong reason. The library has a
small trait for values that can be compared up to rounding errors:

```rust
{{#include ../../../bladeworks/src/approx.rs:approx}}
```

`deviation` is the only required method. `is_close` has a default body, so each new type
gets it for free. The macro `assert_close!` panics with both values when they differ too
much, like `assert_eq!`.

> [!WARNING]
> The tolerance `1e-9` is *absolute*. It suits this book, where most numbers are neither huge
> nor tiny. Two distances in meters between stars can agree to fifteen digits and still
> differ by more than `1e-9`, and two charges of electrons are "close" even if one is twice
> the other. For such data, compare relative differences, or choose units in which the
> numbers are near 1.

## A thousand vectors instead of a proof

A law such as $\mathbf{a} + \mathbf{b} = \mathbf{b} + \mathbf{a}$ is a statement about all
vectors. On paper we prove it. In code we can check it for many vectors, chosen at random,
and a mistake in a formula almost never survives a thousand random cases. This is
**property testing**, and it accompanies the whole course.

Random does not have to mean unpredictable. A test that fails only sometimes is a nuisance,
so the library has its own generator, which produces the same numbers for the same seed:

```rust
{{#include ../../../bladeworks/src/random.rs:random}}
```

The algorithm is called SplitMix64. It adds a constant to its state and scrambles the bits;
`wrapping_mul` says that overflow is intended. `Random` has methods for random vectors too.
With them, the tests in `plane.rs` read like the laws they check. Here is one that you will
be able to prove after Chapter 4:

```rust
{{#include ../../../bladeworks/src/plane.rs:property_tests}}
```

A test is not a proof. It can miss a special case, such as parallel vectors or zero. But a
proof does not check the program: it says that the formula is right, not that you typed it
correctly. The course uses both.

## Summary

- `Vector2` is a `Copy` struct with two public components. The operator traits of `std::ops`
  give it `+`, `-` and scaling, with the result type as `Output`.
- Operations without meaning, such as a vector plus a number, are compile errors.
- The dot product measures how far two vectors point the same way. It gives lengths, angles
  and the work of a force.
- Functions that can fail for the zero vector return an `Option`.
- Floating-point results are compared with a tolerance, and laws are tested on many random
  inputs from a seeded generator.

## Exercises

1. Implement `SubAssign` and `Sum` for `Vector2`, so that `a -= b` works and an iterator of
   vectors has a `sum()`.
   *Hint:* `impl std::iter::Sum for Vector2` needs one method, and `fold` with
   `Vector2::default()` does the work.

2. A plane flies at 250 m/s through the air. The wind blows at 30 m/s from the west, and the
   destination lies exactly north-east. Which heading must the pilot take?
   *Hint:* split the wind into a part along the route and a part across it. The dot product
   gives the first. Only the second must be canceled.

3. Write a property test for the Cauchy–Schwarz inequality,
   $|\mathbf{a} \cdot \mathbf{b}| \le |\mathbf{a}||\mathbf{b}|$. Does it need a tolerance?
   *Hint:* think of parallel vectors, where both sides are equal on paper.

4. The test `a_vector_squares_to_its_length_squared` uses `assert_eq!` and not
   `assert_close!`. Why is that allowed here?
   *Hint:* which floating-point operations does each side perform, and in which order?

5. Add a method `distance_to(self, other: Self) -> f64`, and use random vectors to test the
   triangle inequality.
   *Hint:* the triangle inequality can fail by a rounding error when the three points lie on
   a line.
