# Vectors That Multiply, Volume 2: Mechanics: Newton, Lagrange, Hamilton

The second volume of [*Vectors That Multiply*](../README.md) takes the algebra and the
library of Volume 1 into classical mechanics, and tests them there. Part I treats motion
with forces: turning frames, integrators, orbits, rigid bodies and screws. Part II starts
again from the principle of least action, with rotors as coordinates. Part III does it a
third time with energy and phase space, where Hamilton's equations become the single line
ẋ = I ∇H. Part IV builds one laboratory with all three methods and gives a verdict.

The volume has a question: geometric algebra is good at geometry, but is it also a good
language for Lagrangian and Hamiltonian mechanics? Chapter 1 asks it, Chapter 21 answers
it, and the chapters in between collect the evidence, for and against.

**Status:** in progress. Chapters 11 and 15 and Appendix A are written, because they carry
the riskiest claims and had to come first. The other chapters are sketches: plans with
draft prose, whose key formulas have been checked numerically unless they are marked
"(check)".

The library is [`bladeworks`](../bladeworks/), mainly its module `mechanics`. The examples
are in [`code/`](code/), a Cargo package of its own. Run them from `volume-2/code/`, for
example with `cargo run --example <name>`; the files in `code/examples/` are named after
their chapters.

You need Volume 1, Parts I to III. The few chapters that use more of it say so.

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md)


**Part I — Newton**

| | Chapter |
|---|---|
| 1 | [The Question](book/chapters/01-the-question.md) *(sketch)* |
| 2 | [Motion and Turning Frames](book/chapters/02-turning-frames.md) *(sketch)* |
| 3 | [Stepping Through Time](book/chapters/03-stepping-through-time.md) *(sketch)* |
| 4 | [Torque and Angular Momentum](book/chapters/04-angular-momentum.md) *(sketch)* |
| 5 | [Orbits](book/chapters/05-orbits.md) *(sketch)* |
| 6 | [The Square Root of an Orbit](book/chapters/06-square-root-of-an-orbit.md) *(sketch)* |
| 7 | [Rigid Bodies](book/chapters/07-rigid-bodies.md) *(sketch)* |
| 8 | [Screws](book/chapters/08-screws.md) *(sketch)* |

**Part II — Lagrange**

| | Chapter |
|---|---|
| 9 | [Least Action](book/chapters/09-least-action.md) *(sketch)* |
| 10 | [Derivatives by Multivectors](book/chapters/10-multivector-derivatives.md) *(sketch)* |
| 11 | [Lagrangians with Rotors](book/chapters/11-rotor-lagrangians.md) |
| 12 | [Symmetry and Conservation](book/chapters/12-symmetry.md) *(sketch)* |
| 13 | [Constraints](book/chapters/13-constraints.md) *(sketch)* |
| 14 | [Small Oscillations](book/chapters/14-small-oscillations.md) *(sketch)* |

**Part III — Hamilton**

| | Chapter |
|---|---|
| 15 | [Phase Space Is a Plane](book/chapters/15-phase-plane.md) |
| 16 | [Many Degrees of Freedom](book/chapters/16-many-degrees-of-freedom.md) *(sketch)* |
| 17 | [Integrators That Keep the Area](book/chapters/17-symplectic-integrators.md) *(sketch)* |
| 18 | [Hamilton's Rigid Body](book/chapters/18-hamiltons-rigid-body.md) *(sketch)* |
| 19 | [Order, Chaos and Waves](book/chapters/19-order-chaos-waves.md) *(sketch)* |

**Part IV — Putting It Together**

| | Chapter |
|---|---|
| 20 | [Capstone: A Mechanics Laboratory](book/chapters/20-capstone-laboratory.md) *(sketch)* |
| 21 | [The Verdict](book/chapters/21-the-verdict.md) *(sketch)* |

**Appendices**

| | Chapter |
|---|---|
| A | [Mechanics Formulas](book/chapters/A-mechanics-formulas.md) |
| B | [Integrators at a Glance](book/chapters/B-integrators.md) *(sketch)* |
| C | [Calculus of Variations in Five Pages](book/chapters/C-variations.md) *(sketch)* |
<!-- toc:end -->
