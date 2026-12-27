# Chapter 22 · Fast, Tested and Public

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 10 to 13, and the
> library as Chapter 21 leaves it. *Library:* every module. *Programs:* `ch22_measure`
> (headless; prints ratios, not times).

The library works. Its tests check the laws of the algebra in exact arithmetic, and the
hand-written types agree with the general engine. Two things stand between it and a stranger
who wants to use it: it is slow where speed is easy to have, and nobody outside this book knows
how to call it.

This chapter is about the last stretch of a library's life before its first release, and it is
the most Rust-centered chapter of the volume. The rule is the same in both halves: do not guess.
Measure before you optimize, and let a compiler, a test or a tool check every promise you make
to your users.

**In this chapter you will learn:**

- how to measure without fooling yourself;
- how to move the table of signs from run time to compile time, on stable Rust;
- when a hand-written type beats a general one, and by how much;
- documentation whose examples are tests;
- what a version number promises, and how to publish a crate.

## Measuring

What a benchmark must avoid: work that the optimizer removes, debug builds, a single run. A
small timer with `std::hint::black_box` is enough for ratios; the section names the usual
benchmark crates and says what they add. Volume 4 has an appendix on measuring in earnest.

## A table made by the compiler

`blade_product` counts swaps for every pair of blades, every time two multivectors meet. The
answer never changes, so the compiler can compute it once. An array whose length depends on the
algebra is not allowed on stable Rust, as Chapter 12 found out; an associated constant of the
largest size needed is:

```rust
// Illustration, not part of the library.
struct Table<A>(PhantomData<A>);

impl<A: Algebra> Table<A> {
    const SIGNS: [[i8; 32]; 32] = { /* loops over the blades, in a const block */ };
}
```

Functions of traits cannot be called in constants, but `A::BASIS` can be read and `Blade`'s
methods are `const fn`, which is why Chapter 10 declared them so. A test compares the table with
`blade_product` in every algebra. Then the measurement: general engine before, after, and the
types of Part II.

## What the numbers say

A general product in `Pga3` visits 256 pairs of blades; a motor times a motor needs 48
multiplications. The gap is structural, and no trick inside the loop closes it. Knowing the
grades in advance does, as `Rotor3` shows. Volume 4 generates such types; this chapter stops at
the point where the reason is clear.

## Documentation that cannot lie

Examples in doc comments are compiled and run by `cargo test`. `missing_docs` is already on. A
page of documentation needs a first sentence that says what the thing is, a unit or a sign
convention where there is one, and an example that shows the usual call. The sign conventions of
Appendix C belong in the crate's front page.

## A public interface

What to export, what to keep private, and why `Rotor3`'s hidden field was a good decision. What
counts as a breaking change; why `Algebra` can still grow and what `#[non_exhaustive]` is for.
Optional features for `f32` and for serialization, with the rule that a feature only adds. The
minimum supported Rust version, which CI already checks.

## Publishing

The metadata in `Cargo.toml`, `cargo publish --dry-run`, `cargo package --list`, licenses, a
changelog. A published version can be yanked but never replaced.

## At work: the checklist

The chapter ends with the checklist it followed for `bladeworks` itself, item by item, with the
places where the first attempt was wrong.

## Open questions

- Whether `bladeworks` is published at all, and under which name; the name was free on
  crates.io on 27 December 2026, and nothing reserves it.
- Printed ratios vary between machines, so `ch22_measure` cannot have an exact snapshot. Print
  counts of operations, and put times in the text with the machine they were taken on.
- `f32`: many users of geometry want it. It needs `Scalar` and `Real` implementations and a
  tolerance other than `1e-9`.
