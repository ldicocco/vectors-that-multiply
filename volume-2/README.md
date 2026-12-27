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

**Status:** complete in its first edition: 21 chapters, 3 appendices, and the programs that
belong to them.

The library is [`bladeworks`](../bladeworks/), mainly its modules `mechanics`, `lagrange`
and `phase`. The examples are in [`code/`](code/), a Cargo package of its own. Run them from
`volume-2/code/`, for example with `cargo run --example <name>`; the files in `code/examples/` are named after
their chapters.

You need Volume 1, Parts I to III. The few chapters that use more of it say so.

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md)


**Part I — Newton**

| | Chapter |
|---|---|
| 1 | [The Question](book/chapters/01-the-question.md) |
| 2 | [Motion and Turning Frames](book/chapters/02-turning-frames.md) |
| 3 | [Stepping Through Time](book/chapters/03-stepping-through-time.md) |
| 4 | [Torque and Angular Momentum](book/chapters/04-angular-momentum.md) |
| 5 | [Orbits](book/chapters/05-orbits.md) |
| 6 | [The Square Root of an Orbit](book/chapters/06-square-root-of-an-orbit.md) |
| 7 | [Rigid Bodies](book/chapters/07-rigid-bodies.md) |
| 8 | [Screws](book/chapters/08-screws.md) |

**Part II — Lagrange**

| | Chapter |
|---|---|
| 9 | [Least Action](book/chapters/09-least-action.md) |
| 10 | [Derivatives by Multivectors](book/chapters/10-multivector-derivatives.md) |
| 11 | [Lagrangians with Rotors](book/chapters/11-rotor-lagrangians.md) |
| 12 | [Symmetry and Conservation](book/chapters/12-symmetry.md) |
| 13 | [Constraints](book/chapters/13-constraints.md) |
| 14 | [Small Oscillations](book/chapters/14-small-oscillations.md) |

**Part III — Hamilton**

| | Chapter |
|---|---|
| 15 | [Phase Space Is a Plane](book/chapters/15-phase-plane.md) |
| 16 | [Many Degrees of Freedom](book/chapters/16-many-degrees-of-freedom.md) |
| 17 | [Integrators That Keep the Area](book/chapters/17-symplectic-integrators.md) |
| 18 | [Hamilton's Rigid Body](book/chapters/18-hamiltons-rigid-body.md) |
| 19 | [Order, Chaos and Waves](book/chapters/19-order-chaos-waves.md) |

**Part IV — Putting It Together**

| | Chapter |
|---|---|
| 20 | [Capstone: A Mechanics Laboratory](book/chapters/20-capstone-laboratory.md) |
| 21 | [The Verdict](book/chapters/21-the-verdict.md) |

**Appendices**

| | Chapter |
|---|---|
| A | [Mechanics Formulas](book/chapters/A-mechanics-formulas.md) |
| B | [Integrators at a Glance](book/chapters/B-integrators.md) |
| C | [Calculus of Variations in Five Pages](book/chapters/C-variations.md) |
<!-- toc:end -->
