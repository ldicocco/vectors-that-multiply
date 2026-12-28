# Fast, Tested and Public

The library works. Its tests check the laws of the algebra in exact arithmetic, and the
hand-written types agree with the general engine. Two things stand between it and a stranger
who wants to use it: it is slow where speed is easy to have, and nobody outside this book
knows how to call it.

This chapter is about the last stretch of a library's life before its first release, and it
is the most Rust-centered chapter of the volume. The rule is the same in both halves: do not
guess. Measure before you optimize, and let a compiler, a test or a tool check every promise
you make to your users.

**In this chapter you will learn:**

- how to measure without fooling yourself;
- how to move the table of signs from run time to compile time, on stable Rust;
- when a hand-written type beats a general one, and by how much;
- documentation whose examples are tests;
- what a version number promises, and what to check before a crate is published.

## Count first

How much work is a product? Before we take out a stopwatch, we can count. The engine of
Chapter 12 accepts any `Scalar`, so let us give it a number that counts how often it is
multiplied:

```rust
{{#include ../../code/examples/ch22_measure.rs:counted}}
```

The other operators are written as usual, and the engine does not notice anything:

```rust
{{#include ../../code/examples/ch22_measure.rs:count}}
```

```text
{{#include ../../code/output/ch22_measure.txt}}
```

The first numbers are $4^n$, all pairs of blades. In `Pga3`, a quarter of the 256 pairs
contains $\mathbf{e}_0$ twice and drops out. The last three show how much is gained if we
know which grades there are. Two rotors need 16 multiplications and not 64, and two motors
need 48. The engine finds out by looking for zeros.

A count is the same on every machine, so it can be part of a test. But it is not a time.
Reading memory, testing conditions and waiting for the previous result cost time as well,
and a modern processor does several multiplications at once if it can. For that you need the
stopwatch.

## Measuring

A small timer is enough for a first impression. Three details in it are important:

```rust
{{#include ../../code/examples/ch22_measure.rs:timer}}
```

- **`black_box`.** The compiler removes calculations whose result nobody uses, and it
  computes constant results in advance. Without precautions you measure an empty loop, and
  it is very fast. The function `std::hint::black_box` returns its argument, but the
  compiler has to assume that anything might happen to it. So the inputs go through it, as
  well as the result.
- **Many runs.** One product takes a few nanoseconds, less than reading the clock. The timer
  repeats it 100,000 times and divides.
- **The best of 15.** Other programs, interrupts and a processor that is just waking up can
  only make a run slower. So the fastest one is closest to what the code itself needs. The
  mean would be the better choice if you want to know what your users experience.

A fourth detail is not in the code: **use `--release`.** Without optimization the numbers
say nothing about the program that you will ship.

> [!NOTE]
> For serious work, use one of the benchmark crates, such as `criterion` or `divan`. They
> choose the number of repetitions, estimate how reliable the result is, and compare it with
> the previous one. This library has no dependencies, not even for its tests, so the example
> does it by hand.

Printing times would make the output of the example different on every computer. So it
prints the counts, and the times only if you ask for them:

```sh
cargo run --release --example ch22_measure times
```

## A table made by the compiler

For each pair of blades, the function `blade_product` from Chapter 11 counts swaps and
multiplies squares. It does so each time two multivectors meet, and the answer never
changes. There are at most $32 \cdot 32$ of them in our algebras. That is a table, and the
compiler could fill it in.

Chapter 11 showed one difficulty. An array whose length depends on the algebra,
`[...; 1 << A::BASIS.len()]`, is not possible with a type parameter on stable Rust. There is
a simple way around it: make the table as large as the largest algebra needs. The unused
rows cost a kilobyte of memory for each algebra, and nothing else.

The second difficulty is where to put it. A `static` or a `const` outside of a function
cannot depend on a type parameter. An *associated* constant can. So we need a type to which
it belongs, and this type has no other purpose:

```rust
{{#include ../../../bladeworks/src/table.rs:table}}
```

`SIGNS` is computed when the program is compiled, once for each algebra that is used. The
code in it looks old-fashioned. In a constant, the compiler runs only `const fn` and a part
of the language: no `for` loops, because they call the trait `Iterator`, and no functions of
the trait `Algebra`. But it may read the constant `A::BASIS`, and the methods of `Blade` are
`const fn`. Chapter 10 had declared them so for this moment.

`PhantomData<A>` is needed because Rust rejects a type parameter that is not used. It is a
type without a size that says "as if there were an `A` here".

The new function has the same name and the same signature as the old one:

```rust
{{#include ../../../bladeworks/src/table.rs:product}}
```

So the engine changes in a single line, `use crate::table::blade_product;`. The listing in
Chapter 12 is still correct word for word. The comparison with 5 costs nothing, since it is
known at compile time as well. For larger algebras the old function does the work.

And the old function has a second life. It is slow and obviously right, and the new one is
fast and not so obvious. So the first one tests the second, for *all* pairs of blades in
seven algebras:

```rust
{{#include ../../../bladeworks/src/table.rs:agreement}}
```

An optimization needs a test like this one. Keep the simple version, and compare.

## What the numbers say

These are the times on an Apple M4 Pro with Rust 1.101, in nanoseconds for one operation.
Yours will be different, and the ratios will be similar:

| Operation | Counting swaps | With the table |
|---|---|---|
| `G3`, all blades | 203 | 36 |
| `Pga3`, all blades | 870 | 165 |
| `Cga3`, all blades | 3620 | 635 |
| two rotors, `Versor<G3>` | 55 | 12 |
| two motors, `Versor<Pga3>` | 242 | 60 |
| a motor moves a point | 615 | 225 |

One changed line makes the full products five times faster. You can repeat the first column:
change the line back to `use crate::algebra::blade_product;` and run the example.

Now compare with the types that were written by hand:

| Operation | Time |
|---|---|
| two rotors, `Rotor3` | 2.0 |
| `Rotor3::rotate` for a vector | 3.2 |
| a 3×4 matrix moves a point | 2.3 |

Two rotors need the same 16 multiplications in both cases, but the engine takes six times as
long. *The multiplications are not the problem.* The engine has to look at eight
coefficients, test which of them are zero, look up the sign of each pair, and find out where
the result belongs. In `Rotor3` all of these questions were answered when the program was
written. The compiler sees 16 multiplications with fixed places and can arrange them so that
the processor does several at a time.

The last comparison is the one to remember for practical work. The engine needs a hundred
times longer to move a point than a matrix does. If you have a million points, call
`to_matrix` once.

Could we improve the engine further? Certainly, but no trick inside the loop will answer the
question *which grades are there* before the program runs. This has to be part of the type,
as it is for `Rotor3`. Volume 4 generates such types for any algebra, and measures again.
For this volume we stop here. The engine is five times faster, and as easy to read as
before.

> [!IMPORTANT]
> All of this is only interesting if the product of multivectors is what your program waits
> for. Find that out first, with a profiler. Making something twice as fast that takes 1% of
> the time is a waste of your time.

## Documentation that cannot lie

A comment can be wrong for years. A code example in a documentation comment cannot, because
`cargo test` compiles and runs it. You saw one in Chapter 20:

```rust
{{#include ../../../bladeworks/src/dual.rs:derivative}}
```

The three slashes make it documentation, and the block between the backticks is a **doc
test**. It shows the usual call, it says what the result is, and it fails if that changes.
The README of the crate is included at the top of `lib.rs` with
`#![doc = include_str!("../README.md")]`. It becomes the front page of the documentation,
and its example is tested like the others.

What should the text say? For this library, the following rules were useful:

- The first sentence says what the thing *is* or what the function returns. Tools show it
  alone in lists.
- If there is a sign, a unit or an order, say which one. "The rotation by an angle around a
  point" is not enough before we know which way is positive.
- Say when the result is `None`.
- Do not repeat the signature in words.

The compiler helps with completeness. The line `missing_docs = "warn"` in `Cargo.toml`
reports every public item without a comment. It cannot tell a good comment from a useless
one.

## What is public, and what is not

Everything that is `pub` is a promise. A stranger may use it, and will be annoyed if it
changes. So the question for each item is not "could somebody need this?" but "do I want to
keep this?".

The best decision of this kind was made in Chapter 8. The field of `Rotor3` is private:

```rust
{{#include ../../code/compile_fail/ch22_private_field.rs:private}}
```

```text
{{#include ../../code/compile_fail/ch22_private_field.stderr}}
```

Without this rule, any function that gets a `Rotor3` would have to ask whether it really is
a rotation. With it, only the module `space` has to be careful. There is a second advantage.
Nobody outside can depend on how the rotor is stored, so we may change that later.

`Vector3`, on the other hand, has public fields. Any three numbers are a vector, there is
nothing to protect, and `v.x` is what everybody expects.

### What breaks a user's program?

Rust has a convention for version numbers, called *semantic versioning*. Cargo relies on it
when it chooses versions. If a change can break a program that uses the library, the first
number has to grow. As long as it is 0, the second number plays this role. Which changes are
of this kind is not always obvious:

- To remove or rename something public breaks programs. So does a changed type, or an
  additional parameter.
- To add a function is allowed. To add a method *without a default* to a trait that others
  implement is not. That is why `Algebra` consists of only three items: whoever declares an
  algebra has to provide them.
- To add a public field to a struct breaks everybody who writes
  `Screw { axis, angle, slide }`. The attribute `#[non_exhaustive]` reserves the right to do
  so. In exchange, others can no longer build the struct directly. For `Screw` the three
  fields are complete, so it does without.
- To add a type parameter breaks every program that names the type, unless the parameter has
  a default. `Dual` once had none. It now is `Dual<T = f64>`, and because of the default,
  old programs still compile.

The smallest compiler version that the library accepts is a promise too. It is the
`rust-version` in `Cargo.toml`, and it is true only because a job on the server compiles the
library with exactly this version. If you develop with the latest compiler, you will use a
new function of the standard library sooner or later without noticing.

### Things we do not have

Two features are missing that users of a geometry library will ask for.

One is full support for **`f32`**. Graphics cards and many files use the smaller numbers.
The products only need `Scalar`, and the library implements it for `f32`. Volume 4, Chapter
4 uses it. But `Real` requires `From<f64>`, so that constants can be written in formulas,
and Rust has no such conversion for `f32`, because it can lose digits. We would need another
way to write constants, and tests with another tolerance than $10^{-9}$. This is a change of
a public trait, and one reason why the version number begins with 0.

The other one is **serialization**, writing values to files, usually with the crate `serde`.
That would be a dependency. In Cargo it can be optional, a *feature* that users switch on.
There is one rule for features: a feature may only add things. If two parts of a program use
the library, one with and one without the feature, Cargo compiles it once, with the feature.
So it must not change anything for the other one.

## At work: the checklist

Is `bladeworks` ready to be published? We tested it on the library itself, item by item. The
most useful command is this one. It lists what a user would get:

```sh
cargo package --list
```

Here is the list, with the places where the first attempt was wrong:

1. **The package is complete.** It was not. The files with the licenses are in the main
   directory of the repository, *outside* the package, so nobody who downloads the crate
   would have received them. Both licenses demand that. Now there are copies in
   `bladeworks/`.
2. **Links work everywhere.** One did not. The README of the crate linked to `../README.md`.
   This is correct on GitHub, and leads nowhere on the pages of crates.io or in the
   documentation. It is a full address now.
3. **The conventions are on the front page.** They were in Appendix C of this book, where no
   user of the crate would look. The README now has a section with the signs and the order
   of factors.
4. **The traits agree with each other.** There was a real mistake in `Dual`. It was compared
   for equality with both numbers, but sorted by the first one only. So for two different
   dual numbers with the same value, neither `<` nor `>` nor `==` was true. The
   documentation of `PartialOrd` demands that they agree. No test had looked for it. It came
   to light when the chapter about dual numbers had to explain the order.
5. **There is a changelog.** There was none. A user who updates does not want to read all
   commits, but to know what changes for them.
6. **Everything public is meant to be.** The module `random` is a little generator for tests
   and examples. It has no place in the interface of a geometry library, but the examples of
   this book use it. It stays for now, and the item stays open.
7. **Tests, lints, documentation, the oldest compiler:** all of these run on a server for
   every change, not only on the machine of the author.
8. **The name is free, and the metadata are complete:** description, license, repository,
   keywords.

The last step is `cargo publish --dry-run`, and then the same without the last word. We did
not take it for a long time. While the book was being written, the library was a part of it
and changed with it. The line `publish = false` in the file `Cargo.toml` made sure that
nobody published it by accident. When the first edition was complete, we removed the line.
`bladeworks` 0.1.0 has been [on crates.io](https://crates.io/crates/bladeworks) since 28
December 2026.

This is a decision with consequences, because **a published version cannot be replaced**. If
you find a mistake in version 0.1.0, you can publish 0.1.1. You can also *yank* the old
version, so that no new program chooses it. But it stays available forever, because the
programs that already use it must still compile. It is a good reason to go through the list
before and not afterwards.

## Common confusions

**"Is `unsafe` code needed for speed?"** Not here. The library forbids it with a line in
`Cargo.toml`. The table and the types bring much more than avoiding a few checks of array
bounds would.

**"Should everything be `const fn`?"** Only what has to be used in constants. `const fn` is
a promise as well: you cannot take it back without breaking programs.

**"Does `#[inline]` make code faster?"** It allows the compiler to insert the body of a
function in *other crates*. For generic functions it can do so anyway. Measure, before you
spread the attribute.

**"My benchmark says 0.0 nanoseconds."** Then the compiler has removed your code. Look where
a `black_box` is missing.

## Summary

- Count operations for a result that is the same everywhere. Measure times with `black_box`,
  many repetitions and `--release`.
- An associated constant that depends on a type parameter gives every algebra its own table,
  computed by the compiler. This made the full products of the engine five times faster.
- The rest of the difference comes from questions that are asked at run time. A type that
  knows its grades does not ask them.
- Keep the simple version of what you optimize, and test one against the other.
- Examples in documentation are tests. Private fields are what makes an invariant reliable.
- Before publishing, look at what is in the package, and remember that a version is forever.

## Exercises

1. Remove the calls of `black_box` from the timer and from its arguments, and run the
   measurement again. Which results change, and which do not?
   *Hint:* which calculations could the compiler do in advance?

2. `Counted` counts multiplications. Extend it so that additions are counted as well, and
   compare the product of two motors with the product of two 3×4 matrices.
   *Hint:* use two counters. For the matrices, write the product as a function that is
   generic over `Scalar`.

3. The table contains the values 1, $-1$ and 0. Is it symmetric? Which entries of the table
   for `G3` change their sign if you exchange row and column? *Hint:* Exercise 3 of Chapter
   10 has a rule for $ab$ and $ba$.

4. Write a doc test for `Rotor3::between` that shows what happens for opposite directions.
   Is it a good example for the documentation?
   *Hint:* `cargo test --doc` runs only these tests.

5. Which of the following changes would break a user's program? A method `Vector3::angle_to`
   is added. `Orbit::at` returns a `Result` instead of an `Option`. `Vector3` gets a private
   field. `Rotor3` stores its four numbers in a different order. The trait `Real` gets a
   method `tan` with a default.
   *Hint:* what can the user write today that would no longer compile?

6. Take a small crate of your own, run `cargo package --list`, and go through the checklist.
   *Hint:* it is rare to find nothing.
