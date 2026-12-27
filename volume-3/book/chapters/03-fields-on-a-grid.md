# Chapter 3 · Fields on a Grid

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 1 and 2.
> *Library:* `calculus::grid`. *Programs:* `ch03_exact_zero`, `ch03_poisson` (headless).

The obvious way to put a field on a computer is to store all its components at the points of
a grid and to replace derivatives by differences. It works, more or less. But identities
that were exact become approximate, and errors that should not exist, such as magnetic
charge, build up while the simulation runs.

There is a better way, and geometric algebra suggests it. A vector field wants to be summed
along edges, a bivector field over faces, a density over cells. So store them there: numbers
on points, circulations on edges, fluxes on faces, contents on cells. The fundamental
theorem of Chapter 2 then *defines* the derivative on the grid, and "the boundary of a
boundary is empty" makes $\nabla \wedge \nabla = 0$ exact, up to nothing but rounding.

**In this chapter you will learn:**

- where on a grid each grade of a field lives, and why;
- the discrete curl as a sum around a boundary, and why applying it twice gives zero;
- where the metric enters, and where it does not;
- how to solve Poisson's equation by relaxation, and by conjugate gradients;
- how to tell a structural error from a truncation error.

## Points, edges, faces, cells

A grid cell with its parts, one picture. An index scheme for the edges in each direction, in
Rust: one array per blade of the algebra, addressed by the bit pattern of Volume 1, Chapter
10. A face is the blade $\mathbf{e} _{12}$ at a point; its boundary edges are the two blades
    with one bit removed. The bookkeeping of signs is the reordering sign we already have.

## The difference that is exactly zero

The discrete $\nabla \wedge$ sums over a boundary with signs. Applied twice, each value
appears twice with opposite signs. With whole numbers the test is an equality, the same
style as the exact laws of Volume 1, Chapter 12.

## The other half

The divergence needs lengths and areas, so it needs the metric, and it lives on a second
grid shifted by half a cell. Going from one grid to the other is the grid version of
multiplying by $I$. All the approximation is here. This split, exact topology and
approximate metric, is the central idea of discrete exterior calculus, and the chapter names
it as such.

## Poisson's equation

$$
\nabla^2 \phi = -\rho
$$

This is the equation of electrostatics and of heat at rest. Relaxation replaces each value
by the average of its neighbors plus a source term. It is six lines of code and slow;
conjugate gradients need twenty and are fast. Both are written over iterators, without a
matrix.

## At work: a shielded cable

`ch03_exact_zero` shows the exact identity, and the drift of the naive scheme beside it.
`ch03_poisson` computes the potential in a square coaxial cable, prints the convergence of
both solvers, and compares a round cable with its formula. In computer science the same
structure is a sparse matrix that is never stored.

## Open questions

- One generic grid over dimensions, or separate types for 2D and 3D? Const generics on
  stable Rust may make the generic one hard to read.
- Boundary conditions deserve more space than a sketch admits.
- Meshes of triangles are the natural next step; they belong to Volume 4, Chapter 7.
