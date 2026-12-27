# Chapter 15 · The Dirac Equation

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 9, 11 and 13. *Library:* `spinor`,
> `spacetime`. *Programs:* `ch15_plane_waves`, `ch15_dictionary` (headless).

In 1928 Paul Dirac looked for an equation for the electron that respects relativity and is
of first order in time. He found that he needed four quantities whose products behave in a
peculiar way: each pair anticommutes, one squares to $+1$ and three to $-1$. Numbers cannot
do that, so he used matrices.

We have had such quantities since Chapter 8. They are the basis vectors of spacetime. This
chapter writes Dirac's equation without matrices, in the form that Hestenes found in 1967,
solves it for a free electron, and reads off its magnetic moment. The physics is Dirac's.
The question we can ask better in this language is what the parts of the equation look like
geometrically.

**In this chapter you will learn:**

- why a relativistic wave equation of first order needs vectors that multiply;
- the Dirac–Hestenes equation, and how it translates to the usual one;
- free electrons, spin and the solutions of negative energy;
- where the magnetic moment with $g = 2$ comes from;
- which interpretations are settled, and which are proposals.

## The square root of a wave equation

$E^2 - \mathbf{p}^2 = m^2$ asks for a root. In spacetime the root is the vector $p$ itself,
since $p^2 = m^2$. Dirac's step, seen from here, is to take $\nabla$ seriously as a vector.

## The equation

With an even multivector $\psi$ of spacetime (eight components, as many as four complex
numbers), units with $\hbar = c = 1$, and the relative vector $\sigma_3 = \gamma_3\gamma_0$,

$$
\nabla\psi\thinspace  I\sigma_3 - eA\psi = m\psi\gamma_0
$$

The bivector $I\sigma_3 = \gamma_2\gamma_1$ on the right plays the role of the unit
imaginary, as in Chapter 13. The particular choices of $\gamma_0$ and $\sigma_3$ on the
right do not matter: another choice is absorbed by a constant rotor.

## A free electron

Try $\psi = \psi_0\thinspace  e^{-I\sigma_3\thinspace  p \cdot x}$. The equation becomes
$p\psi_0 = m\psi_0\gamma_0$, and it is solved by a boost: $\psi_0 = L$ with
$p = mL\gamma_0\widetilde{L}$. A wave function at rest, turned into motion. In general
$\psi = \sqrt{\rho}\thinspace  e^{I\beta/2} R$; the density $\rho$ and the rotor $R$ have a clear
meaning, the angle $\beta$ is still discussed. Waves with the opposite sign in the exponent
lead to the positron, and to the limits of a one-particle theory.

## What can be observed

The current $\psi\gamma_0\widetilde{\psi}$ and the spin $\psi\gamma_3\widetilde{\psi}$ are
vectors made by a sandwich. The current is conserved, and its time part is never negative.

## The magnetic moment

Squaring the equation in a field leaves a term with $F\psi$. In the limit of small speeds it
is Pauli's equation of Chapter 14 with $g = 2$. The number follows from the first-order
equation in any notation; it is not a result of geometric algebra. The measured value is
larger by about a tenth of a percent, which needs quantum field theory.

## Interpretations

Hestenes reads the bivector $I\sigma_3$ as the plane of a real rotation and connects it to
the rapid trembling motion of the electron. This is a proposal, held by a minority. The
mathematics of the chapter does not depend on it.

## At work: checking the dictionary

`ch15_dictionary` compares the equation with the matrix form on random spinors, entry by
entry. `ch15_plane_waves` builds a wave packet in one dimension and moves it with rotor
steps.

## Open questions

- The hydrogen atom is the classical test, but its solution is long. A numerical solution of
  the radial equation, or a pointer?
- The table between $\psi$ and Dirac's columns depends on the matrix representation.
  Appendix B fixes the standard one; the chapter must keep to it, and to its warning about
  lower and upper indices.
