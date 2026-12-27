# Chapter 21 · Curves, Fields and a First Look at ∇

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 5, 7, 13 and 20.
> *Library:* new module `calculus`. *Programs:* `ch21_track`, `ch21_whirlpool` (headless).

A railway engineer who lays a curve cares about two things: how fast the direction changes, and
in which plane. The first is a number, the curvature; the second is usually described by an arrow
perpendicular to the track, pointing out of the ground, where nothing is happening. You know by
now what this course will say about that arrow. The change of direction happens in a plane, and
the natural answer is a bivector.

The second half of the chapter goes from curves to fields: a temperature at every point of a
plate, a velocity at every point of a river. Their derivatives are described by three
operations, gradient, divergence and curl, that look unrelated when you first meet them. They
are one operation. The symbol $\nabla$ is a vector, and vectors multiply.

**In this chapter you will learn:**

- velocity, acceleration and curvature, with the curvature as a bivector;
- how a frame carried along a curve turns, and what its rate of turning means;
- the gradient as the vector that contains all slopes;
- divergence and curl as the two halves of one geometric product;
- what this chapter leaves for Volume 3.

## Curves

For a position $\mathbf{x}(t)$, the velocity $\mathbf{v} = \dot{\mathbf{x}}$ and the acceleration
$\mathbf{a} = \dot{\mathbf{v}}$ multiply to a number and an area. The number,
$\mathbf{v} \cdot \mathbf{a}$, says how the speed changes; the area says how the direction
changes. Divided by the right power of the speed it is the curvature, and it no longer depends
on how fast you travel:

$$
K = \frac{\mathbf{v} \wedge \mathbf{a}}{|\mathbf{v}|^3}
$$

Its size is one over the radius of the circle that fits best, and its plane is the plane of that
circle. A helix is the worked example. Derivatives come from dual numbers (Chapter 20).

## Frames along a curve

A frame that follows the curve turns at some rate $\Omega$, a bivector with
$\dot{\mathbf{e}}_k = \mathbf{e}_k \rfloor \Omega$. The textbook formulas of Frenet, with
curvature and torsion, are the components of $\Omega$ (check the signs). A second frame, which
never turns around its own direction, is the better choice for a cable or a camera path, and the
difference between the two is a small lesson in choosing coordinates.

## The vector ∇

The slope of a temperature $f$ in the direction $\mathbf{u}$ is
$\mathbf{u} \cdot \nabla f$, where $\nabla f$ collects the slopes along the axes:

$$
\nabla = \mathbf{e}_1 \frac{\partial}{\partial x} + \mathbf{e}_2 \frac{\partial}{\partial y} + \mathbf{e}_3 \frac{\partial}{\partial z}
$$

Partial derivatives are introduced here, as ordinary derivatives with the other variables held
still. Applied to a field of vectors, $\nabla$ multiplies as every vector does:

$$
\nabla F = \nabla \cdot F + \nabla \wedge F
$$

The number is the divergence, how much flows out; the bivector is the rotation, how much and in
which plane the flow turns. The curl of the textbooks is its dual,
$\nabla \times F = -I(\nabla \wedge F)$. Two examples with an answer you can predict: for
$F = \mathbf{x}$ in space, $\nabla F = 3$; for a body turning at the rate $\Omega$, whose points
move with $\mathbf{x} \rfloor \Omega$, the result is $2\Omega$, twice the rate of turning.

## At work: a track and a whirlpool

- **Physics and engineering:** `ch21_track` computes the sideways acceleration along a railway
  curve that begins abruptly and along one that begins gently, and shows why real tracks use the
  second.
- **Physics:** `ch21_whirlpool` compares a turning disk with a whirlpool in which the speed
  falls off as $1/r$: everything circulates, but $\nabla \wedge F = 0$ away from the center. A
  small floating wheel would travel around without turning.

## What is left for later

That $\nabla$ can be inverted, that all integral theorems are one theorem, and that Maxwell's
equations become one equation: Volume 3, Part I and Volume 3, Chapter 5. Here $\nabla$ is only
defined and used.

## Open questions

- $\nabla$ acts on what stands to its right, but multivectors do not commute, so the order
  matters. Say it once with an example, and leave the notation for the other cases to Volume 3.
- A function `vector_derivative` for fields given as `Fn(Vector3) -> Vector3`, with dual numbers
  inside: `Vector3` holds `f64` only, so the field must be written on `Multivector<G3, T>`.
- Is the comparison of the two frames too much for one chapter?
