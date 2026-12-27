# Chapter 19 · Circles and Spheres

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 11, 14, 16 and 18.
> *Library:* new module `cga3`. *Programs:* `ch19_trilateration`, `ch19_inversion`
> (headless); a view of two spheres and the circle in which they meet.

A receiver hears three transmitters and knows its distance from each. Where is it? Each
distance puts it on a sphere; three spheres meet in two points, and common sense picks one.
With coordinates, this is three quadratic equations. In this chapter it is an outer product.

The price is two more basis vectors instead of one. The reward is an algebra in which the
distance between two points is a dot product, a sphere is a vector, and the circle where two
spheres meet is their outer product. It also contains one transformation that no matrix of the
earlier chapters could express: inversion in a sphere, which exchanges lines and circles.

**In this chapter you will learn:**

- how a point of space becomes a vector that squares to zero;
- why the dot product of two such points is their distance;
- spheres and planes as vectors, circles and pairs of points as their intersections;
- translations, rotations, scalings and inversions with one formula;
- when 32 coefficients are worth it, and when they are not.

## Points on a cone

The algebra `Cga3` adds $\mathbf{e}_4$ with $\mathbf{e}_4^2 = 1$ and $\mathbf{e}_5$ with
$\mathbf{e}_5^2 = -1$. Two combinations matter more than the vectors themselves, one for the
origin and one for infinity:

$$
\mathbf{n}_o = \tfrac12(\mathbf{e}_5 - \mathbf{e}_4), \qquad \mathbf{n}_\infty = \mathbf{e}_4 + \mathbf{e}_5
$$

Both square to zero, and $\mathbf{n}_o \cdot \mathbf{n} _\infty = -1$. A point $\mathbf{x}$ of space
is lifted to

$$
X = \mathbf{n}_o + \mathbf{x} + \tfrac12\thinspace \mathbf{x}^2\thinspace \mathbf{n}_\infty
$$

and then $X^2 = 0$ and $X \cdot Y = -\frac12\thinspace |\mathbf{x} - \mathbf{y}|^2$. The picture is one
dimension lower: the plane wrapped onto a paraboloid, where a flat cut projects to a circle.

## Spheres, planes, circles

A sphere with center $\mathbf{c}$ and radius $r$ is the vector
$S = C - \frac12 r^2\thinspace \mathbf{n} _\infty$, a point with something subtracted. For any point,

$$
X \cdot S = \tfrac12\left(r^2 - |\mathbf{x} - \mathbf{c}|^2\right)
$$

which is positive inside, zero on the sphere and negative outside. A plane with unit normal
$\mathbf{n}$ at distance $d$ is $\mathbf{n} + d\thinspace \mathbf{n} _\infty$: a sphere whose center has
gone to infinity. Two of these vectors meet in $S_1 \wedge S_2$, a circle, or a line for two
planes; three meet in a pair of points. If they do not intersect, the result is still there,
with a square of the other sign.

## Motions, and one more

Rotors work as before. A translation is
$T = 1 - \frac12\thinspace \mathbf{t}\thinspace \mathbf{n} _\infty$, and a scaling by the factor $s$ is the
exponential of a plane with a positive square:

$$
D = e^{\frac12 \ln(s)\thinspace \mathbf{n}_o \wedge \mathbf{n}_\infty}
$$

The result of a scaling carries a weight, and has to be divided by it. A sphere is a vector, and
vectors are mirrors: reflecting in it is inversion,
$\mathbf{x} \mapsto r^2\thinspace \mathbf{x}/\mathbf{x}^2$ for a sphere around the origin.

## At work: where am I?

- **Computer science and measurement:** `ch19_trilateration` finds a position from three
  distances, shows the pair of points, and then disturbs the distances: when the spheres miss
  each other, the sign of a square says so, with no square root of a negative number on the way.
- **Physics:** `ch19_inversion` finds the image charge of a point charge near a grounded
  sphere, a classical trick of electrostatics that is an inversion.

## When not to use it

A multivector here has 32 coefficients, and lifted points far from the origin mix numbers of
very different size: $\mathbf{x}^2$ grows quadratically, and precision suffers. For points,
lines and rigid motions, `Pga3` does the job with less. The chapter measures the loss of
precision instead of asserting it.

## Open questions

- Names: the literature uses several signs and scales for the two null vectors. This choice
  gives $X \cdot Y = -\frac12 d^2$; Appendix C must list it.
- Direct and dual representations: the chapter uses the dual one only (spheres as vectors).
  Mention that a sphere is also the outer product of four of its points, and stop there?
- Extracting two points from a point pair: a short formula with a square root; test it when
  the points nearly coincide.
