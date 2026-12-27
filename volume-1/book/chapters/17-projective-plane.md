# Chapter 17 · The Projective Plane: Points and Lines

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 11, 13, 14 and 16.
> *Library:* new module `pga2`. *Programs:* `ch17_points_and_lines`, `ch17_survey`
> (headless); a view is optional.

Everything so far has gone through the origin. A vector is an arrow from zero, a bivector is a
plane through zero, and a rotor turns the world around zero. Real lines do not cooperate: the
edge of a table, the path of a ray and the wall of a room are somewhere.

The remedy is one extra basis vector, $\mathbf{e}_0$, with an unusual property: it squares to
zero. In return, lines get a position, points become the places where lines cross, and moving
a figure is as easy as turning it. Parallel lines stop being an exception: they meet too, in a
point that is infinitely far away and that the algebra handles like any other. This is
projective geometric algebra, and its rules are the ones you know.

**In this chapter you will learn:**

- how a line $ax + by + c = 0$ becomes a vector, and a point a bivector;
- intersection and join, without a special case for parallel lines;
- how to read distances and angles off a product;
- why the dual of Chapter 14 fails here, and the complement that replaces it;
- rotations around any point, and translations, as products of two mirrors.

## Lines are vectors

A line is a mirror, and mirrors are vectors (Chapter 16):

$$
\ell = a\thinspace \mathbf{e}_1 + b\thinspace \mathbf{e}_2 + c\thinspace \mathbf{e}_0
$$

Only the direction $(a, b)$ counts in $\ell^2 = a^2 + b^2$, because $\mathbf{e}_0^2 = 0$. The
product of two unit lines contains the cosine of their angle, $\ell_1 \cdot \ell_2 = \cos\theta$. The vector $\mathbf{e}_0$ alone is the line at infinity.

## Points are where lines cross

The lines $x = p$ and $y = q$ cross in

$$
P = (\mathbf{e}_1 - p\thinspace \mathbf{e}_0) \wedge (\mathbf{e}_2 - q\thinspace \mathbf{e}_0) = \mathbf{e}_{12} + p\thinspace \mathbf{e}_{20} + q\thinspace \mathbf{e}_{01}
$$

so a point is a bivector with three coordinates, the homogeneous coordinates of computer
graphics. The coefficient of $\mathbf{e} _{12}$ is a weight; if it is zero, the point is at
infinity: two parallel lines meet in a direction. A unit point satisfies $P^2 = -1$. It is the
"imaginary unit" of its own location.

## Distance and join

A line and a point multiply to the point's signed distance:

$$
\ell \wedge P = (a p + b q + c)\thinspace  I, \qquad I = \mathbf{e}_{012}
$$

for a unit line and a unit point. The join of two points needs a dual, and $I$ has no inverse
here, since $I^2 = 0$. The *complement* of a blade works instead: the missing factors, with the
sign that makes blade ∧ complement $= I$. With it, $P \vee Q$ is the line through both points,
and its size is their distance.

## Moving things

Two crossing lines give a rotation by twice their angle around the crossing point; two parallel
lines give a translation by twice their distance:

$$
R = e^{-\theta P/2}, \qquad T = 1 - \tfrac12\thinspace \mathbf{e}_0\thinspace \mathbf{t}
$$

$R$ turns around the unit point $P$, and $T$ moves by the vector $\mathbf{t}$. Both act on
points and lines alike, by the same sandwich.

## At work: surveying a site

`ch17_survey` returns to the plot of land of Chapter 3. Positions are found by intersecting
lines of sight from known stations; the third line never passes exactly through the crossing of
the first two, and the triangle of error is measured with $\ell \wedge P$. **Computer science:**
the segment intersection of Chapter 3, rewritten without a division until the last step.

## Common confusions

Lines as vectors and points as bivectors looks upside down to anyone who learned homogeneous
coordinates with points as vectors. Both conventions exist in the literature; the text will show
the other one in a table and say why this course chose mirrors. A reflected point comes back
with a negative weight: it is the same point, with the opposite sense of rotation.

## Open questions

- The name and home of the complement: next to `dual` in Chapter 14's module, or here.
- Types: `Line2` and `Point2` as wrappers around `Multivector<Pga2>`, for clearer signatures?
  The wrappers would prepare Volume 4, Chapter 2.
- Fix the orientation of the join once (the library uses $P \vee Q$ from $P$ to $Q$) and test
  it, since the literature disagrees.
