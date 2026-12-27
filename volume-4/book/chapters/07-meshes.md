# Chapter 7 · Meshes

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 5;
> Volume 1, Chapters 3, 7, 8 and 15. *Library:* new module `mesh`. *Programs:*
> `ch07_casting`, `ch07_leaky_scan` (headless).

Volume 1 computed the area of a field from its corners by adding up outer products, and the
corners could be anywhere: the pieces outside the field canceled. The same trick works one
dimension higher. The volume of a cast part, given as a mesh of triangles, is a sum with one
term per triangle, and it does not matter where the origin is.

Much of what engineers want to know about a mesh has this form. Surface area, volume, center
of mass, moments of inertia, even whether a point lies inside: each is a loop over the
triangles that adds a small product. The products are exactly the ones this course has
been building.

**In this chapter you will learn:**

- why the area bivectors of a closed surface add up to zero;
- how to compute volume, center of mass and inertia from the triangles alone;
- how to measure curvature on a surface made of flat pieces;
- how to decide whether a point is inside, even when the mesh has holes.

## Triangles as bivectors

A triangle carries the bivector
$A = \frac12 (\mathbf{b} - \mathbf{a}) \wedge (\mathbf{c} - \mathbf{a})$: its size is the
area, its attitude the plane, its sign the side that faces out. Over a closed mesh,

$$
\sum_{\text{triangles}} A = 0 ,
$$

which is a cheap test for holes and flipped triangles. (It is necessary, not sufficient.)

## Volume and mass

$$
V I = \frac16 \sum_{\text{triangles}} \mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c}
$$

for triangles oriented outward. The center of mass weights each term with
$\frac14 (\mathbf{a} + \mathbf{b} + \mathbf{c})$. The inertia map, a linear map on bivectors
as in Volume 1, Chapter 15, follows from second moments of a tetrahedron.

## Curvature

At a corner of a mesh, the angles of the triangles around it fall short of $2\pi$; the
missing angle is the curvature gathered in that point. Carrying an arrow around the corner,
one rotor per edge, turns it by the same angle. Over a closed surface the missing angles add
up to $2\pi$ times the Euler characteristic, $4\pi$ for anything like a ball, and this too is
a test.

## Inside or outside

A point is inside when the mesh surrounds it, that is, when the solid angles of the triangles
seen from it add up to $4\pi$ instead of zero. With $\mathbf{a}$, $\mathbf{b}$, $\mathbf{c}$
the corners seen from the point, scaled to length 1, the solid angle $\omega$ satisfies

$$
\tan\frac{\omega}{2} \thinspace  I = \frac{\mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c}}{1 + \mathbf{a}\cdot\mathbf{b} + \mathbf{b}\cdot\mathbf{c} + \mathbf{c}\cdot\mathbf{a}} ,
$$

a formula of A. van Oosterom and J. Strackee, *The Solid Angle of a Plane Triangle* (1983). On a scan with holes the sum is no longer a whole multiple of $4\pi$, but it is still
a useful score.

## At work: a casting and a leaky scan

`ch07_casting` weighs a part before it is poured, and finds its principal axes.
`ch07_leaky_scan` classifies points against a mesh with missing triangles.

## Open questions

- A half-edge structure or plain index lists? Index lists, unless curvature needs neighbors
  often.
- Mean curvature needs the cotangent formula. Include it, or stop at Gaussian curvature?
