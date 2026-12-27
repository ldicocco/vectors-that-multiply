# Chapter 14 · Small Oscillations

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 9; Volume 1,
> Chapters 5 and 15. *Library:* to be decided (a small symmetric eigenvalue solver).
> *Programs:* `ch14_coupled`, `ch14_molecule` (headless).

A bridge in the wind, a carbon dioxide molecule in infrared light, a building in an earthquake:
each is a complicated system near a position of rest, disturbed a little. Near rest every smooth
potential looks like a parabola, and all these systems obey the same equations.

Their motion is a superposition of a few simple patterns, the *normal modes*, in which all parts
swing with one frequency. Finding them is a problem of linear algebra. Geometric algebra plays a
supporting role here, and the chapter is in the volume because mechanics is not complete
without it.

**In this chapter you will learn:**

- how to approximate a system near equilibrium;
- what normal modes are and how to find them;
- how plane rotations solve a symmetric eigenvalue problem;
- how to recognize motions that are not oscillations at all.

## Near a position of rest

Expand to second order: $T = \frac12\dot q^{\mathsf T}\mathsf{M}\thinspace \dot q$ and
$V = \frac12 q^{\mathsf T}\mathsf{K}\thinspace q$ with symmetric matrices. The equation of motion is
$\mathsf{M}\ddot q = -\mathsf{K}q$. The second derivatives of $V$ come from automatic
differentiation.

## Modes

Look for $q(t) = u\cos\omega t$. That requires $\mathsf{K}u = \omega^2\mathsf{M}u$. After scaling
each coordinate with the root of its mass it is an ordinary symmetric eigenvalue problem, and the
modes are perpendicular directions in the scaled space. In these directions the system falls
apart into independent oscillators, each a rotation in its own phase plane (Chapter 15).

## Finding modes by turning

Jacobi's method: pick the largest entry off the diagonal, and rotate in the plane of its row and
column so that it disappears. Repeat. Each step is a rotation in one coordinate plane of a space
with many dimensions, and the product of all of them carries the axes to the modes. Here the
algebra gives the picture; the program works on a matrix.

## Two pendulums and a spring

Two modes, together and against each other, with slightly different frequencies. Start only one
pendulum, and the energy wanders to the other and back: beats.

## Motions with frequency zero

A free molecule can translate and rotate without any restoring force. These motions show up as
eigenvalues equal to zero: three translations and three rotations, two for a molecule on a line.
Counting them is a good test of a program. In the language of Chapter 8 they are the six
components of a screw.

## At work: carbon dioxide

`ch14_molecule` computes the two stretching modes along the axis of CO₂ in the model with springs
of stiffness $k$ between neighbors. With the masses $m$ of oxygen and $M$ of carbon,
$\omega_1^2 = k/m$ and $\omega_2^2 = (k/m)(1 + 2m/M)$, plus one zero for translation. The ratio
is compared with the measured spectrum, and the disagreement is discussed.
`ch14_coupled` prints the beats of two pendulums.

## Open questions

- The solver is a tool for one chapter (and for the principal axes of Chapter 7). A private module
  of the example, or part of the library?
- Look up the measured frequencies in a citable source before quoting them.
