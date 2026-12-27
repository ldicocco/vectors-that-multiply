# Appendix A · Libraries for Geometric Algebra

`bladeworks` is written to be understood, and there are good reasons to use something else in
your own work. This appendix lists libraries and tools that existed and could be inspected on
**27 December 2026**. For each one it gives the language, the license, the latest release or
the date of the last change, and what the project says about itself.

The list is a starting point, not a ranking. The entries were checked in the package
registries and code repositories; the libraries were not tested against each other for this
appendix. An entry in this list is not a recommendation, and a missing one may only mean that
it could not be verified. Projects change: look at the repository before you decide.

## How to read the tables

- **Last change** is the date of the most recent release, or of the last push to the
  repository when that says more. A library that has not changed for years may be abandoned
  or simply finished; the text says which when the project itself does.
- **License** is what the registry or the repository declares.
- The algebras are named as in this course: $\mathcal{G}(p,q,r)$, with "PGA" for the
  projective and "CGA" for the conformal algebra of space.

## Rust

| Crate | Version, date | License | What it is |
|---|---|---|---|
| `ultraviolet` | 0.10.0, April 2025 | MIT, Apache-2.0 or Zlib | fast linear algebra for graphics, with rotors where others have quaternions |
| `geometric_algebra` | 0.3.0, September 2023 | MIT | a code generator for algebras you describe, with prebuilt projective ones |
| `clifford` | 0.3.0, February 2026 | MIT | rotors, motors and PGA for rotations and rigid transforms |
| `wedged` | 0.1.1, December 2025 | Apache-2.0 | a generic library for geometric algebra |
| `amari-core` | 0.25.0, December 2026 | MIT or Apache-2.0 | the core of a larger family of mathematical crates |
| `ga3` | 0.4.1, December 2026 | MIT or Apache-2.0 | common types for 3D geometric algebra |
| `g3` | 0.1.4, February 2023 | ISC | geometric algebra for computer graphics |

Two of them illustrate designs from this volume. `ultraviolet` is by far the most downloaded
crate of the table, and it is not a geometric algebra library in the full sense: it takes
the one idea that a graphics programmer needs, the rotor, and leaves the rest. Its types are
those of Volume 1, Part II, made fast. `geometric_algebra` takes the way of Chapter 3: its
repository contains a small language for describing an algebra and a pipeline that parses,
optimizes and prints Rust or GLSL.

A search for "geometric algebra" on crates.io finds several dozen more crates. Many are young,
small or experiments. Before you depend on one, read its tests: a library whose tests check
associativity and the reverse of a product on random input has caught the usual mistakes.

> [!TIP]
> If all you need are rotations, you may not need any of these. A linear algebra crate with
> quaternions, such as the one your graphics or robotics framework already uses, does the
> job, and Volume 1, Chapter 9 tells you how to translate.

## C++

| Project | License | Last change | What it is |
|---|---|---|---|
| Klein | MIT | archived, 2024 | PGA of space, hand-optimized with SIMD |
| gafro | MPL-2.0 | January 2026 | geometric algebra for robotics: kinematics, dynamics, optimal control |
| Versor | BSD, 2-clause | November 2025 | generic library with CGA and drawing tools |
| GAL | MIT | 2019 | compile-time expression simplification |

**Klein** (github.com/jeremyong/klein) specializes in one algebra and one task, moving
points, lines and planes, and is a model of what Chapter 4 is after. Its author has archived
the repository for lack of time and says so in the README. **gafro** (github.com/idiap/gafro)
comes from the Idiap research institute and covers the subject of Chapter 9 in depth.
**Versor** (github.com/wolftype/versor) grew out of modeling organic forms.

## Code generators

| Tool | Language | License | Last change |
|---|---|---|---|
| Gaalop | Java | LGPL-3.0 | September 2026 |
| ganja.js | JavaScript | MIT | January 2024 |

**Gaalop**, the "Geometric Algebra Algorithms Optimizer", compiles scripts written in the
language of the visualization program CLUCalc into C++, OpenCL, CUDA and other targets. The
generated code contains no algebra any more, only arithmetic. The project has moved to
github.com/orat/gaalop. **ganja.js** (github.com/enkimute/ganja.js) runs in the browser, gives
JavaScript operators for any algebra, draws points, lines and circles of the projective and
conformal models with very little code, and can print libraries for other languages, Rust
among them. For a first look at a construction there is hardly a faster way.

## Python

| Package | Version, date | License | What it is |
|---|---|---|---|
| `clifford` | 1.5.1, October 2025 | BSD, 3-clause | numerical geometric algebra on NumPy arrays |
| `galgebra` | 0.6.0, April 2026 | BSD, 3-clause | symbolic algebra and calculus on SymPy |
| `kingdon` | 3.3.1, November 2026 | MIT | symbolically optimized products; works with NumPy, SymPy and PyTorch |
| `numga` | 2.0.0, November 2026 | MIT | geometric algebra for NumPy, JAX, PyTorch and WebGPU |

`galgebra` is the one to use beside Volumes 1 to 3 when you want to check a derivation with
symbols instead of numbers. The other three compute with arrays; `kingdon` and `numga` are
made for use with machine learning frameworks as well. The Python package `clifford` and the
Rust crate `clifford` have nothing to do with each other.

## Other languages

| Project | Language | License | Last change |
|---|---|---|---|
| Grassmann.jl | Julia | AGPL-3.0 | December 2026 |
| cl3 | Haskell | BSD, 3-clause | 2022 |

`Grassmann.jl` covers far more than this course, including differential geometry. Note its
license, which is stricter than the others here: read it before you build on the package.
`cl3` implements the algebra of physical space, $\mathcal{G}(3,0,0)$, with its standard
functions.

## Research code for machine learning

The code that accompanies the papers named in Chapter 13:

| Repository | License | Last change |
|---|---|---|
| Qualcomm-AI-research/geometric-algebra-transformer | BSD, 3-clause clear | December 2026 |
| DavidRuhe/clifford-group-equivariant-neural-networks | MIT | August 2026 |
| microsoft/cliffordlayers | MIT | archived, 2024 |

Research code documents an experiment. It is the right place to look up what a paper left
out, and rarely the right thing to build a product on.

## Benchmarks

**ga-benchmark** (github.com/ga-developers/ga-benchmark, GPL-3.0) is a joint effort to compare
seven C++ solutions on the same operations in several algebras. Its last change was in 2021,
so its numbers describe the libraries of that time. Its list of operations and its method are
still worth copying.

## Choosing

Four questions narrow the choice quickly.

1. **Which algebra?** For rotations alone, a quaternion library will do. For rigid motions
   with points, lines and planes, take a library specialized in PGA. Spheres and circles call
   for CGA. For anything else you need a general library or a generator.
2. **Numbers or symbols?** Deriving a formula and running it a million times are different
   jobs, and it is normal to use two tools.
3. **Which conventions?** Look for the signature, the order and orientation of the basis, the
   sign in the exponent of a rotor, and whether planes or points are the vectors of PGA. Then
   write one test that rotates $\mathbf{e}_1$ by a quarter turn.
4. **Will it still build in three years?** Look at the date of the last change, the number of
   people who work on it, and the size of the part you use. The products you need may be few
   enough to generate once and own.

## How the entries were checked

Rust crates: version, date and license from the crates.io registry. Python packages: version
and date from the Python package index, license from the repository. All others: language,
license, last push and archive status from GitHub, and the project's README for the
description. To repeat the check for a Rust crate:

```sh
cargo search geometric-algebra --limit 20
cargo info geometric_algebra
```
