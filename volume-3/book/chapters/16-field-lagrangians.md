# Chapter 16 · Lagrangians for Fields

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 11 and 15, and Volume 2, Chapters 9 to 11.
> *Library:* `calculus`. *Programs:* `ch16_string`, `ch16_stationary_field` (headless).

Hang a hundred small masses on a row of springs. Volume 2 tells you what to do: write
kinetic minus potential energy, one term per mass and per spring, and ask for the path that
makes the action stationary. Now use a thousand masses, a million. The index that counts
them becomes a position, the sum becomes an integral, and what was a list of coordinates is
a field. Nothing else changes. That is the content of this chapter, and the rest is harvest.

**In this chapter you will learn:**

- how the Lagrangian of a chain becomes a Lagrangian density;
- the Euler–Lagrange equation for a field, and where the boundary terms go;
- Maxwell's equation from a density with two terms;
- the density behind the Dirac equation;
- how a program can test that a field makes an action stationary.

## From beads to a string

$$
L = \sum_n \left(\tfrac12 m\thinspace  \dot{u}_n^2 - \tfrac12 k\thinspace  (u_{n+1} - u_n)^2\right)
\quad\longrightarrow\quad
\mathcal{L} = \tfrac12 \left(\frac{\partial u}{\partial t}\right)^2 - \tfrac12 \left(\frac{\partial u}{\partial x}\right)^2
$$

in units in which the wave speed is 1. In spacetime both terms are one:
$\mathcal{L} = \frac12 (\nabla u)^2$. An action that every observer agrees on is a number
built from vectors, which is a strong hint for what other Lagrangians may look like.

## Varying a field

Shift the field by a small amount that vanishes at the boundary, integrate by parts (that is
Chapter 2), and read off the factor. The result for a scalar field,

$$
\nabla \cdot \frac{\partial \mathcal{L}}{\partial(\nabla u)} = \frac{\partial \mathcal{L}}{\partial u}
$$

and the version for multivector fields, for which Volume 2, Chapter 10 has the derivative
rules.

## The electromagnetic field

$$
\mathcal{L} = \tfrac12 \langle F^2 \rangle - A \cdot J, \qquad F = \nabla \wedge A
$$

The first term is $\frac12(\mathbf{E}^2 - \mathbf{B}^2)$, the only simple number that all
observers share and that does not change sign in a mirror. Varying $A$ gives
$\nabla \cdot F = J$. The other half, $\nabla \wedge F = 0$, is not an equation of motion:
it holds because $F$ has a potential. The two halves of $\nabla F = J$ thus have different
origins, which the compact form hides. Together with $-m\int d\tau - q\int A \cdot dx$ for a
particle, the same action gives the Lorentz force.

## The electron

$$
\mathcal{L} = \langle \nabla\psi\thinspace  I\gamma_3\widetilde{\psi} - eA\psi\gamma_0\widetilde{\psi} - m\psi\widetilde{\psi} \rangle
$$

gives the equation of Chapter 15. The density is zero for every solution, a curiosity with
consequences in Chapter 17. Varying $A$ in the sum of both densities yields the current: the
electron becomes a source of the field.

## At work: a string and a test

`ch16_string` minimizes a discrete action for a string between two times and compares with
the wave equation. `ch16_stationary_field` takes an exact solution of Maxwell's equations on
a grid, disturbs it, and shows that the action changes only in second order, the same test
as in Volume 2, Chapter 11.

## Open questions

- A stationary action is not a minimum for long times, so "minimize" fails for the string
  beyond half a period. Choose the times accordingly, or solve for stationarity.
- Is the multivector derivative worth its cost here, or do component variations with a
  clever choice suffice?
