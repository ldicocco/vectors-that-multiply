# Chapter 1 · The Vector Derivative

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Volume 1, Chapters 13, 20
> and 21. *Library:* new module `calculus`. *Programs:* `ch01_one_derivative` (headless).

A thermometer reading at every point of a room is a field of numbers. The wind at every
point is a field of vectors. Ask how either one changes, and the answer depends on the
direction you walk: a derivative in space needs a direction.

Vector calculus answers with three operations that look unrelated. The gradient takes
numbers to vectors, the divergence vectors to numbers, the curl vectors to vectors, the last
with the right-hand rule that Volume 1 worked so hard to avoid. They are three pieces of one
object. If we collect the derivatives along the axes into a vector, we may multiply with it,
and the geometric product does what it always does: it returns a part that lowers the grade
and a part that raises it.

**In this chapter you will learn:**

- what a partial derivative is, and how the derivative in any direction follows from three;
- why the vector derivative $\nabla$ deserves to be called a vector;
- how divergence and curl are the two halves of one product, $\nabla \mathbf{v}$;
- why $\nabla$ can be undone, unlike the divergence and the curl alone;
- how the Cauchy–Riemann equations of complex analysis say $\nabla f = 0$;
- how to compute all this exactly with dual numbers.

## Slopes in every direction

Partial derivatives from scratch: freeze all coordinates but one. The directional derivative
$\mathbf{a} \cdot \nabla$ is linear in $\mathbf{a}$, which is why three slopes suffice. The
gradient of a number field points uphill, and its length is the steepest slope.

## A vector made of derivatives

$$
\nabla = \mathbf{e}_1 \frac{\partial}{\partial x} + \mathbf{e}_2 \frac{\partial}{\partial y} +
\mathbf{e}_3 \frac{\partial}{\partial z}
$$

The definition uses a basis, but the result does not depend on it; the proof is a rotated
frame and two lines. What makes $\nabla$ unlike an ordinary vector: it acts on what stands
to its right, so it does not commute with functions, and the product rule needs a mark for
"differentiate this factor", an overdot.

## One product, two halves

$$
\nabla \mathbf{v} = \nabla \cdot \mathbf{v} + \nabla \wedge \mathbf{v}
$$

The number is the divergence: how much flows out of a point. The bivector is the curl, as an
area: how much and in which plane the field turns. The usual curl vector is its dual,
$\nabla \times \mathbf{v} = -I(\nabla \wedge \mathbf{v})$. Two examples carry the section,
the source $\mathbf{v} = \mathbf{x}$ with $\nabla\mathbf{v} = 3$, and the rotation in the
plane $\mathbf{e} _{12}$ with $\nabla\mathbf{v} = 2\mathbf{e} _{12}$. Neither half determines
the field; together, with the values on a boundary, they do. That is Chapter 2.

## Twice the derivative

$\nabla^2$ is a number-like operator, the Laplacian, because a vector squares to a number.
And $\nabla \wedge \nabla = 0$, because mixed partial derivatives do not depend on their
order. "The curl of a gradient vanishes" and "the divergence of a curl vanishes" are this
one line.

## Complex analysis in one equation

In the plane, take an even field $f = u + I v$. Then

$$
\nabla f = \mathbf{e}_1\left(\frac{\partial u}{\partial x} - \frac{\partial v}{\partial y}\right) +
\mathbf{e}_2\left(\frac{\partial u}{\partial y} + \frac{\partial v}{\partial x}\right)
$$

and $\nabla f = 0$ is the pair of Cauchy–Riemann equations. Powers of
$z = \mathbf{e}_1\mathbf{x}$ satisfy it. The equation $\nabla f = 0$ makes sense in every
dimension, and in four it will be the equation of light.

## At work: measuring a flow

`ch01_one_derivative` samples a vortex, a source and a uniform wind, computes
$\nabla \mathbf{v}$ with dual numbers, and compares it with central differences: the error
of the latter falls with the square of the step until rounding takes over, while the dual
numbers are exact from the start.

## Open questions

- Dual numbers give one directional derivative per evaluation. Is a scalar with three slopes
  worth its own type here, or are three passes clearer?
- The overdot notation is standard but easy to misread. Try to get through this chapter with
  the product rule written out.
- Volume 1, Chapter 21 has already introduced $\nabla$ with `calculus::vector_derivative`,
  divergence, curl and the whirlpool. Start from there and do not repeat it.
