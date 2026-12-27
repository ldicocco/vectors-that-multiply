# Vectors That Multiply, Volume 3: Fields, Spacetime and Quanta

The third volume of [*Vectors That Multiply*](../README.md) lets geometric algebra fill space.
Part I adds the vector derivative and the one integral theorem behind Gauss, Green, Stokes
and Cauchy, and puts fields on a grid. Part II is electromagnetism, from charges at rest to
the single Maxwell equation, light and a wave simulation. Part III is special relativity: the
algebra of spacetime, boosts as rotations, and charges whose frames are turned by a field.
Part IV treats spin, two-state systems and the Dirac equation without matrices. Part V derives
fields from an action, in the forms of Lagrange and of Hamilton, and ends with a charged
particle and its spin in a trap.

**Status:** complete in its first edition: 20 chapters, 2 appendices, and the programs that
belong to them.

The library is [`bladeworks`](../bladeworks/), mainly its modules `calculus`, `grid`,
`fields`, `spacetime` and `spinor`. The examples are in [`code/`](code/), a Cargo package of
its own. Run them from `volume-3/code/`, for example with `cargo run --example <name>`; the
files in `code/examples/` are named after their chapters.

You need Volume 1, and for Part V also Volume 2, Chapters 9 to 12 and Chapter 15.

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md)


**Part I — Geometric Calculus**

| | Chapter |
|---|---|
| 1 | [The Vector Derivative](book/chapters/01-vector-derivative.md) |
| 2 | [The Fundamental Theorem](book/chapters/02-fundamental-theorem.md) |
| 3 | [Fields on a Grid](book/chapters/03-fields-on-a-grid.md) |

**Part II — Electromagnetism**

| | Chapter |
|---|---|
| 4 | [Static Fields](book/chapters/04-static-fields.md) |
| 5 | [Maxwell in One Equation](book/chapters/05-maxwell.md) |
| 6 | [Light](book/chapters/06-light.md) |
| 7 | [Simulating Waves](book/chapters/07-simulating-waves.md) |

**Part III — Spacetime**

| | Chapter |
|---|---|
| 8 | [The Algebra of Spacetime](book/chapters/08-spacetime.md) |
| 9 | [Boosts Are Rotations](book/chapters/09-boosts.md) |
| 10 | [Relativistic Motion](book/chapters/10-relativistic-motion.md) |
| 11 | [The Field in Spacetime](book/chapters/11-field-in-spacetime.md) |
| 12 | [Charges in Fields](book/chapters/12-charges-in-fields.md) |

**Part IV — Quanta**

| | Chapter |
|---|---|
| 13 | [Spin](book/chapters/13-spin.md) |
| 14 | [Two-State Systems](book/chapters/14-two-state-systems.md) |
| 15 | [The Dirac Equation](book/chapters/15-dirac.md) |

**Part V — Fields from an Action**

| | Chapter |
|---|---|
| 16 | [Lagrangians for Fields](book/chapters/16-field-lagrangians.md) |
| 17 | [Symmetry, Energy and Momentum](book/chapters/17-field-symmetry.md) |
| 18 | [Hamiltonian Fields](book/chapters/18-hamiltonian-fields.md) |
| 19 | [Gauge Fields and Gravity: An Outlook](book/chapters/19-gauge-and-gravity.md) |
| 20 | [Capstone: A Particle in a Trap](book/chapters/20-capstone-trap.md) |

**Appendices**

| | Chapter |
|---|---|
| A | [Units and Sign Conventions](book/chapters/A-conventions.md) |
| B | [Tensors, Forms and Multivectors](book/chapters/B-translation.md) |
<!-- toc:end -->
