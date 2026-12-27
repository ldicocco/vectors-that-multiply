# Chapter 7 · Simulating Waves

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 3, 5 and 6, and Volume 2,
> Chapters 3 and 17. *Library:* `calculus::grid`. *Programs:* `ch07_pulse`, `ch07_waveguide` (headless);
> viewer `waveguide`.

In 1966 Kane Yee published a scheme for Maxwell's equations that is still the workhorse of
antenna and chip design. He stored the electric field on the edges of a grid and the
magnetic field on the faces, and he let the two leapfrog in time. The arrangement looks like
a clever trick. After Chapter 3 it looks like the only sensible choice: a vector belongs on
edges, an area on faces, and the discrete $\nabla \wedge$ connects them exactly.

**In this chapter you will learn:**

- Yee's scheme as the grid calculus of Chapter 3 with a leapfrog in time;
- why magnetic charge stays exactly zero, forever;
- how large a time step may be, and what happens beyond it;
- how to feed a wave in, and how to let it out;
- why waves on a grid travel at slightly wrong speeds.

## The scheme

Faraday's law moves the values on the faces, Ampère's law the values on the edges:

$$
\partial_t (I\mathbf{B}) = -\nabla \wedge \mathbf{E}, \qquad
\partial_t \mathbf{E} = \nabla \times \mathbf{B} - \mathbf{J}
$$

Each update uses the newest values of the other field, half a step apart in time. This is
the leapfrog of Volume 2, with $\mathbf{E}$ and $\mathbf{B}$ in the roles of position and
momentum, and it inherits the long-term stability; Chapter 18 explains why.

## What is exact and what is not

Magnetic charge is a sum over the faces of a cell, and every update changes it by a boundary
of a boundary: zero in exact arithmetic. The speed of the waves, on the other hand, depends
on direction and on the number of cells per wavelength. The program measures both, and the
text keeps the two kinds of error apart.

## The largest step

Information may not cross more than a cell per step. In $d$ dimensions with a square grid,
$c\thinspace  \Delta t \le \Delta x / \sqrt{d}$. A run just beyond the limit shows how an instability
looks: a checkerboard that grows without bound.

## Walls, sources, open ends

Metal is the simplest boundary: the tangential part of $\mathbf{E}$ is zero, so its edges
are never updated. A soft source adds a current. An open end needs an absorbing layer; we
use a simple one with gradually increasing loss and measure how much it reflects.

## At work: a waveguide

`ch07_pulse` sends a pulse along a line, reflects it from glass and compares with Fresnel.
`ch07_waveguide` drives a metal channel at several frequencies and finds the cutoff below
which no wave passes, at half a wavelength per width. The viewer shows the field as a moving
height map. In computer science this is a stencil computation: the chapter measures array
layouts and splits the grid among threads with the standard library.

## Open questions

- Two dimensions with one polarization are enough for every example here. Does a 3D version
  earn its place?
- Snapshots of long simulations may differ in the last digits between platforms; print few
  digits.
- A perfectly matched layer would absorb better, but its derivation needs a chapter of its
  own.
