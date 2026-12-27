# Chapter 19 · Gauge Fields and Gravity: An Outlook

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 15 to 17. *Library:* none planned.
> *Programs:* `ch19_local_phase`, `ch19_curvature` (headless).

A potential can be changed without changing the field; Chapter 4 called that a blemish. A
wave function can be turned by a constant angle without changing anything measurable;
Chapter 17 drew the conservation of charge from it. The two freedoms belong together. If we
insist that the angle may be chosen independently at every point, a field that compensates
the choice becomes necessary, and it is the electromagnetic one.

The idea has proved to be extraordinarily fruitful. The forces inside the atomic nucleus are
described by it, and gravity can be. This chapter is an outlook: it explains the principle
in full, one application in detail, and then reports on work that goes beyond this book.

**In this chapter you will learn:**

- what it means to make a symmetry local;
- how electromagnetism follows from a rotation that varies from place to place;
- why potentials matter even where the field is zero;
- what curvature is, by carrying a vector around a loop;
- how gravity has been formulated as a gauge theory in flat spacetime, and how that relates
  to Einstein's theory.

## From global to local

Let $\psi' = \psi\thinspace  e^{\alpha I\sigma_3}$ with an angle that depends on the place. The
derivative produces an additional term, $\nabla\alpha\thinspace  \psi I\sigma_3$, and the Dirac
equation is spoiled. It is repaired if $eA$ changes at the same time to $eA - \nabla\alpha$.
This can be read as a derivation: demanding local freedom *requires* a vector field that
couples in just this way. The current is conserved, the coupling is fixed, and what remains
to be measured is the charge.

## The effect of a potential

In the experiment proposed by Yakir Aharonov and David Bohm in 1959, electrons pass on both
sides of a region with a magnetic field that they never enter, and the interference pattern
shifts. What counts is the integral of $A$ around the loop, which is the flux inside.

## Curvature

Carry a vector around a triangle on a sphere, never turning it, and it comes back turned by
an angle equal to the enclosed area divided by the squared radius. Curvature is a map from
areas to rates of turning, bivectors to bivectors. For electromagnetism the same
construction, walking around a small loop and comparing, gives $F$.

## Gravity

Anthony Lasenby, Chris Doran and Stephen Gull published a theory of gravity in 1998 that
uses gauge fields on a flat spacetime and the algebra of Chapter 8. One field allows
positions to be relabeled, the other rotors to vary from place to place. For the cases that
have been tested, such as light bending, planetary orbits and gravitational waves, it is
reported to agree with general relativity. Differences concern the interior of black holes,
global questions and the role of spin.

This is a research program of a small group. General relativity in its usual geometric form
is the standard theory, and its literature is incomparably larger. The chapter describes
what the flat formulation makes easier to calculate, and leaves its physical claims to the
reader's further study.

## At work: loops

`ch19_local_phase` checks the compensation numerically on a random wave function.
`ch19_curvature` transports a vector around loops on a sphere with rotors and measures the
area.

## Open questions

- Which statements about gauge theory gravity can be made without being an expert? Have this
  section read by one.
- The strong and weak forces need larger symmetry groups. Name them in one paragraph,
  without an algebraic model.
- Is the outlook better placed after the capstone?
