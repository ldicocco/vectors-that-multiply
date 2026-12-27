# Chapter 2 · The Fundamental Theorem

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 1, and Volume 1,
> Chapters 3 and 14. *Library:* `calculus`. *Programs:* `ch02_boundaries` (headless).

Volume 1 measured a field by walking around it: the surveyor's formula adds up small outer
products along the fence and gets the area inside. The fundamental theorem of calculus does
the same on a line, where the "fence" is two points and the sum of all changes in between is
the difference at the ends. Both say that a sum over a region of what changes equals a sum
over its boundary of what is there.

Gauss, Green, Stokes and Cauchy each have a theorem of this kind. This chapter states one
theorem, tests it with a program, and reads the four names off it.

**In this chapter you will learn:**

- how to integrate over a curve or surface that remembers its direction;
- the fundamental theorem of geometric calculus, and why neighboring cells cancel;
- how the theorems of Green, Stokes and Gauss are special cases;
- how Cauchy's integral formula recovers a field from its boundary;
- how to check an integral theorem numerically, and what the error should do.

## Directed integrals

An element of a curve is a small vector $d\mathbf{x}$, an element of a surface a small
bivector, an element of a volume a small multiple of $I$. Integrals add up products of such
elements with the field, and the order of the factors matters. The area formula of Volume 1,
Chapter 3 is the first example: $\frac12 \oint \mathbf{x} \wedge d\mathbf{x}$.

## Why it works

Cut the region into cells. Inside, each edge is walked twice in opposite directions, and the
contributions cancel; what remains is the boundary. For one small cell the theorem is the
definition of $\nabla$. That is a proof in pictures, and the chapter says what a full one
adds.

## The theorem

For a region $V$ with boundary $\partial V$, and any function $L$ that is linear in its
directed argument,

$$
\oint_{\partial V} L(dS) = \int_V \dot{L}(\dot{\nabla}\thinspace  dX)
$$

where the overdot says that $\nabla$ differentiates the field inside $L$, not the volume
element. In space, with the outward normal $\mathbf{n}$, the choice $L(dS) = -I\thinspace  dS\thinspace  F$
gives the form used most often:

$$
\oint_{\partial V} \mathbf{n}\thinspace  F\thinspace  dA = \int_V \nabla F\thinspace  dV
$$

The orientation of the boundary is where signs go wrong. In the plane, walking
counterclockwise, $\oint d\mathbf{x}\thinspace  g = \int \nabla g\thinspace  I\thinspace  dA$ for a number field $g$;
the unit square with $g = y$ is worked out by hand.

## Four famous cases

| Theorem | Region | Which part of the equation |
|---|---|---|
| Fundamental theorem of calculus | interval | the whole of it |
| Green | plane region | number and bivector parts, for a vector field |
| Gauss | volume | the number part of $\nabla \mathbf{v}$ |
| Stokes | curved surface | derivatives along the surface only |

Stokes needs the part of $\nabla$ inside the surface; the projection of Volume 1, Chapter 14
provides it.

## Fields from their boundary

If $\nabla F = 0$ inside, the values on the boundary determine $F$ everywhere. The tool is a
field whose derivative vanishes except at one point:
$\mathbf{x} / \lvert \mathbf{x} \rvert^2$ in the plane and
$\mathbf{x} / \lvert \mathbf{x} \rvert^3$ in space. In the plane this is Cauchy's integral
formula; in space it reads

$$
F(\mathbf{y}) = \frac{1}{4\pi} \oint_{\partial V}
\frac{\mathbf{x} - \mathbf{y}}{\lvert \mathbf{x} - \mathbf{y} \rvert^3}\thinspace  \mathbf{n}\thinspace  F(\mathbf{x})\thinspace  dA
$$

and it is what makes electrostatics solvable from surfaces. The constants $2\pi$ and $4\pi$
are the size of the unit circle and sphere.

## At work: a leak test

`ch02_boundaries` compares both sides for polynomial fields on a square, a disk and a ball,
and prints how the difference falls as the boundary is refined. Then it rebuilds a field
with $\nabla F = 0$ at an inside point from boundary values alone. In computer science the
same cancellation gives the winding number test for "inside or outside" (Volume 4).

## Open questions

- The general statement is short but abstract for this reader. Perhaps start from the form
  with $\mathbf{n}$ and give the general one in a note.
- Orientation of $\partial V$ for general dimension: state one rule and test it in 2D and
  3D.
- The formula for recovering $F$ in space holds in the factor order above (tested on a
  sphere); its counterpart in the plane still needs a test of its orientation (check).
