# Chapter 18 · Hamiltonian Fields

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 7 and 16, and Volume 2, Chapters 15 to 17.
> *Library:* `mechanics`, `calculus::grid`. *Programs:* `ch18_lattice`, `ch18_soliton` (headless); viewer `soliton`.

In 1834 John Scott Russell followed a single hump of water on horseback along a canal near
Edinburgh. It did not spread and it did not fade. To see such a wave on a computer, one
needs a simulation that does not spread or fade things by itself, and Volume 2 has taught
what that takes: an integrator that respects the area in phase space. A field has a phase
space too. It has one plane for every point of the grid.

**In this chapter you will learn:**

- the momentum of a field, and its Hamiltonian;
- phase space with thousands of planes, and why that is not frightening;
- how the leapfrog of Chapter 7 is a symplectic integrator;
- solitons, and what makes them different from ordinary waves;
- what the choice of a time direction costs.

## From density to Hamiltonian

For a scalar field with
$\mathcal{L} = \frac12(\partial_t u)^2 - \frac12(\partial_x u)^2 - V(u)$ the momentum
density is $\pi = \partial_t u$, and

$$
H = \int \left(\tfrac12 \pi^2 + \tfrac12 (\partial_x u)^2 + V(u)\right) dx
$$

On a grid the integral is a sum, every point has a pair $(u_n, \pi_n)$, and Hamilton's
equations are those of Volume 2, Chapter 16, one plane for each point. The bracket of two
quantities adds up the areas in all planes; as the grid is refined, the sum becomes an
integral.

## A field algorithm for free

Splitting $H$ into the part with $\pi$ and the part with $u$ gives leapfrog, and leapfrog
applied to Maxwell's equations gives Yee's scheme: $\mathbf{A}$ and $-\mathbf{E}$ are the
conjugate pair. The good long-time behavior seen in Chapter 7 is thereby explained: the
scheme follows a slightly different Hamiltonian almost exactly.

## A wave that keeps its shape

The sine-Gordon equation $\partial_t^2 u - \partial_x^2 u + \sin u = 0$ describes a row of
coupled pendulums. It has the solution

$$
u(t, x) = 4 \arctan e^{\gamma (x - vt)}, \qquad \gamma = \frac{1}{\sqrt{1 - v^2}}
$$

a twist of one full turn that travels at any speed below that of light, contracted as
relativity demands. Two of them pass through each other and keep their shape. A twist cannot
be undone, and counting twists gives a conserved number that no symmetry provides.

## What the Hamiltonian view costs

It singles out a time. The Lagrangian of Chapter 16 treated all observers alike; here one of
them runs the clock. The predictions are still relativistic, but the formulas no longer show
it. Covariant versions of the Hamiltonian method exist, in which every direction of
spacetime has its momentum, and geometric algebra is a natural language for them. The text
points to this work without teaching it.

## At work: solitons in a row

`ch18_lattice` simulates the string with leapfrog and with Runge–Kutta over many periods and
compares the energy. `ch18_soliton` collides two twists and measures the shift the collision
leaves behind. The viewer shows the row of pendulums.

## Open questions

- The electromagnetic case has a constraint (Gauss's law) that the simple treatment skips.
  Show that the scheme preserves it.
- The pair $(\mathbf{A}, -\mathbf{E})$ follows from $\mathbf{E} = -\partial_t\mathbf{A}$
  with no scalar potential. Say what this choice of gauge hides.
- Does the bracket deserve the outer product notation here, as in Volume 2, or only the sum?
