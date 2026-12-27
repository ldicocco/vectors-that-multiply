# Chapter 7 · Rigid Bodies

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 2 to 4.
> *Library:* `mechanics` (`Inertia`, `RigidBody`, `RigidBody::free_step`). *Programs:*
> `ch07_flip`, `ch07_symmetric_top` (headless); viewer: a tumbling body.

Throw a book into the air, spinning it about its longest or its shortest axis, and it comes
down spinning about the same axis. Spin it about the axis in between and it does something odd:
halfway through, it flips over. A wing nut in a space station does the same, again and again,
at regular intervals, with nothing touching it.

A rigid body has only three ways to turn, no force acts on it, and still its motion is this
rich. The equation behind it is one of the shortest in mechanics.

**In this chapter you will learn:**

- how inertia turns a rate of turning into an angular momentum, as a map from planes to planes;
- how to derive the equation $\dot M = \Omega \times M$ in two lines;
- how to see a free motion as the intersection of a sphere and an ellipsoid;
- why the middle axis is unstable, and how a symmetric top moves exactly.

## Inertia

For a body that turns with rate $\Omega$, add up $\mathbf{x}\wedge m\thinspace (\mathbf{x}\rfloor\Omega)$ over
all its parts. The result is a linear map $\mathcal{I}$ from bivectors to bivectors. There are
three perpendicular planes in which it is a plain multiplication: the principal planes. The
library's `Inertia` stores the three numbers and names them by plane (`yz`, `zx`, `xy`), not by
axis, because a moment of inertia belongs to a plane of turning.

## The equation of motion

In space the angular momentum of a free body is constant. The body's own frame turns, and in it
the same bivector is $M = \widetilde{R}\thinspace L\thinspace R$. Differentiate, with
$\dot R = -\frac12 R\thinspace \Omega$ and the body's rate $\Omega = \mathcal{I}^{-1}(M)$:

$$
\dot M = \Omega \times M , \qquad \Omega \times M = \tfrac12(\Omega M - M\Omega) .
$$

The $\times$ between bivectors is the commutator product, *minus* the plane of the cross product
of their axes; in vectors the equation is the familiar $\dot{\vec M} = \vec M \times \vec\Omega$.
In components these are Euler's equations. With a torque $N_B$ in the body's frame, add it on the
right.

## Two conserved quantities

The size of $M$ and the energy $\frac12\thinspace \Omega\cdot\mathcal{I}(\Omega)$ (the dot of two bivectors
is `Bivector3::inner`) are constant. In the three-dimensional space of bivectors these are a sphere
and an ellipsoid, and $M$ moves along their intersection. A figure with the curves on the sphere
explains the flying book at a glance: circles around two of the axes, crossing curves at the
middle one. This is a phase portrait, and Chapter 18 will say in which sense.

## The symmetric top

If two principal moments are equal, $A$, and the third is $C$ (for the plane $\mathbf{e} _{12}$),
the motion is a product of two steady rotations:

$$
R(t) = e^{-Lt/(2A)}\enspace R_0\enspace e^{-\omega_3\left(1 - C/A\right)\mathbf{e}_{12}\thinspace t/2} .
$$

The first factor is the precession, about the plane of $L$, the second a rotation in the body.
Here $\omega_3$ is the constant part of the rate in $\mathbf{e} _{12}$. With angles, the same
result takes pages.

## At work: the flipping wing nut

`ch07_flip` starts a body very close to rotation about its middle axis and prints the times
between flips. `ch07_symmetric_top` compares the formula above with `free_step`; in a trial they
agreed to eleven digits. For computer science: attitude and momentum as the state, not attitude
and rate, because then the conserved quantity is stored and not computed.

## Open questions

- Principal planes of a real body: `LinearMap::principal_axes` of Volume 1, Chapter 15 finds them.
  Here: only bodies with known axes, or one example that starts from that chapter's bracket?
- Derive the formula for the period of the flips, or only measure it?
