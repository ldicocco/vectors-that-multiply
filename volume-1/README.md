# Vectors That Multiply, Volume 1: The Algebra of Space

The first volume of [*Vectors That Multiply*](../README.md) develops geometric algebra from
the mathematics of the end of high school and builds a library for it in Rust. Part I stays
in the plane: oriented areas, the geometric product, complex numbers, mirrors. Part II adds
the third dimension: planes, rotors, and their relation to quaternions, matrices and spin.
Part III builds a general engine that multiplies in every geometric algebra. Part IV uses it
for geometry: subspaces, linear maps, points and lines, rigid motions, spheres. Part V adds
derivatives and ends with a satellite.

**Status:** Chapters 1–13 and the appendices are written; Chapters 14–23 are sketches.

The examples are in [`code/`](code/); run them from there, for example
`cargo run --example ch04_products`. The library is in [`bladeworks/`](../bladeworks/).

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md)


**Part I — The Plane**

| | Chapter |
|---|---|
| 1 | [Vectors That Multiply](book/chapters/01-vectors-that-multiply.md) |
| 2 | [Vectors in Rust](book/chapters/02-vectors-in-rust.md) |
| 3 | [Oriented Area](book/chapters/03-oriented-area.md) |
| 4 | [The Geometric Product](book/chapters/04-geometric-product.md) |
| 5 | [Rotations and Complex Numbers](book/chapters/05-rotations-complex-numbers.md) |
| 6 | [Mirrors](book/chapters/06-mirrors.md) |

**Part II — Space**

| | Chapter |
|---|---|
| 7 | [Planes, Volumes and the Cross Product](book/chapters/07-planes-and-volumes.md) |
| 8 | [Rotors](book/chapters/08-rotors.md) |
| 9 | [Quaternions, Matrices and Spin](book/chapters/09-quaternions-matrices-spin.md) |

**Part III — The Engine**

| | Chapter |
|---|---|
| 10 | [Basis Blades as Bits](book/chapters/10-blades-as-bits.md) |
| 11 | [Algebras as Types](book/chapters/11-algebras-as-types.md) |
| 12 | [Multivectors](book/chapters/12-multivectors.md) |
| 13 | [A Family of Products](book/chapters/13-family-of-products.md) |

**Part IV — Geometry**

| | Chapter |
|---|---|
| 14 | [Subspaces: Duality, Meet and Join](book/chapters/14-subspaces.md) *(sketch)* |
| 15 | [Linear Maps](book/chapters/15-linear-maps.md) *(sketch)* |
| 16 | [Versors: One Formula for Every Motion](book/chapters/16-versors.md) *(sketch)* |
| 17 | [The Projective Plane: Points and Lines](book/chapters/17-projective-plane.md) *(sketch)* |
| 18 | [Rigid Motions in Space](book/chapters/18-rigid-motions.md) *(sketch)* |
| 19 | [Circles and Spheres](book/chapters/19-circles-spheres.md) *(sketch)* |

**Part V — Change**

| | Chapter |
|---|---|
| 20 | [Dual Numbers and Derivatives](book/chapters/20-dual-numbers.md) *(sketch)* |
| 21 | [Curves, Fields and a First Look at ∇](book/chapters/21-curves-and-fields.md) *(sketch)* |
| 22 | [Fast, Tested and Public](book/chapters/22-fast-and-public.md) *(sketch)* |
| 23 | [Capstone: A Satellite](book/chapters/23-capstone-satellite.md) *(sketch)* |

**Appendices**

| | Chapter |
|---|---|
| A | [Setup](book/chapters/A-setup.md) |
| B | [Formulas](book/chapters/B-formulas.md) |
| C | [Notation and Dictionary](book/chapters/C-notation.md) |
| D | [Mathematics Refresher](book/chapters/D-mathematics.md) |
| E | [Multiplication Tables](book/chapters/E-tables.md) |
| F | [The Library at a Glance](book/chapters/F-library.md) |
| G | [Glossary](book/chapters/G-glossary.md) |
| H | [Further Reading](book/chapters/H-further-reading.md) |
| I | [Answers to Selected Exercises](book/chapters/I-answers.md) |
<!-- toc:end -->
