# Generating Code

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
{{#include ../../../bladeworks/src/symbolic.rs:polynomial}}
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
{{#include ../../../bladeworks/src/symbolic.rs:layout}}
```

`element::<Pga3>('a', MOTOR)` is the motor with the coefficients $a_0$ to $a_7$. The layouts
allow names such as `e31`, for $-\mathbf{e}_{13}$, and `e032`. So we can use the signs that
make formulas symmetric, and that the types of Chapter 2 use. The function `blade_named`
finds out the sign by multiplying the basis vectors in the order in which they are written.

With these pieces, a formula for the product of two motors is a product of two motors:

```rust,ignore
let (a, b) = (element::<Pga3>('a', MOTOR), element::<Pga3>('b', MOTOR));
let formulas = read(&(&a * &b), MOTOR);
```

No line of code in this book deserves its generality more than the type parameter of the
engine. It was introduced in Volume 1, Chapter 12, to test with integers. Since then it has
served for derivatives, for counting, and now for writing programs.

## Printing Rust

What remains is to print the formulas:

```rust
{{#include ../../../bladeworks/src/symbolic.rs:function}}
```

The rest, breaking long sums into lines, is not interesting. This is what comes out, in the
file `generated.rs` of the library:

```rust
{{#include ../../../bladeworks/src/generated.rs:compose}}
```

There are the 48 products. You can see the structure of Chapter 2 in them: the first four
lines are the product of two rotors, and the other four contain two such products.

The conformal algebra is no more work than the projective one. Three spheres meet in a pair
of points, and Chapter 11 will need this. Here is the first half:

```rust
{{#include ../../../bladeworks/src/generated.rs:meet_spheres}}
```

The function is generic over `Scalar`, although it was written by a program. So it can be
called with `f32`, with dual numbers for derivatives, and with integers for the test. This is
the test:

```rust
{{#include ../../../bladeworks/src/symbolic.rs:exact_check}}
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
{{#include ../../code/output/ch03_generate.txt:1:3}}
```

Each term consists of three factors and needs two multiplications. The four coefficients
together have 40 terms, so the point costs 80. The second line of the output has one term
less. What happened there?

In the 12 terms, $x_0$ occurs four times:

$$
(a_0^2 + a_1^2 - a_2^2 - a_3^2)\,x_0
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
{{#include ../../../bladeworks/src/symbolic.rs:sandwich}}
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
{{#include ../../../bladeworks/src/symbolic.rs:matrix}}
```

So the matrix of a rigid motion is the sandwich with the point taken out. The generator
prints it as a function too. Products that occur in several entries are computed once, at the
beginning:

```rust
{{#include ../../../bladeworks/src/generated.rs:point_matrix}}
```

You can now count what it costs to move a point:

```text
{{#include ../../code/output/ch03_generate.txt:15:18}}
```

Written out term by term, each point costs 60 multiplications, if its weight is 1. The matrix
costs 21 once, and after that 9 for each point. For a single point, matrix and point together
make 30, half of the direct formula. This may surprise you, since the matrix seems to be a
detour. But it computes $a_1a_2$ once, where the direct formula computes it again for every
$x$.

There is a third way, the one of Chapter 2: first $q\,\mathbf{x}$, then the product with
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
{{#include ../../../bladeworks/src/symbolic.rs:up_to_date}}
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
{{#include ../../code/output/ch03_generate.txt:5:13}}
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
