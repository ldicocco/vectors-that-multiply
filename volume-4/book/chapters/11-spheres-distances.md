# Chapter 11 · Spheres, Distances and Collisions

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 2 and 6;
> Volume 1, Chapter 19. *Library:* new module `round`. *Programs:* `ch11_trilateration`,
> `ch11_clearance` (headless).

Three beacons on a factory floor measure their distance to a vehicle. Each distance is a
sphere around a beacon, and the vehicle is where the spheres meet. In coordinates that means
subtracting quadratic equations until a linear one appears. In conformal geometric algebra
it means writing the spheres down as vectors and taking one outer product.

This is the promise of the conformal model: things with a radius become as simple as planes.
The price is 32 coefficients instead of 16, and numbers of very different size in one
object. The chapter collects problems where the exchange is a good one, and a few where a
square root and an `if` are the better tool.

**In this chapter you will learn:**

- how distances, spheres and circles are read off dot products;
- how to locate a point from distances;
- how to test shapes for contact and compute the clearance between them;
- when the conformal model is worth its cost.

## Distance is a dot product

A point $\mathbf{x}$ becomes $X = \mathbf{x} + \frac12 \mathbf{x}^2 n _\infty + n_0$ with
$n_0 \cdot n _\infty = -1$, and then

$$
X \cdot Y = -\tfrac12 \lVert \mathbf{x} - \mathbf{y} \rVert^2 .
$$

A sphere with center $C$ and radius $\rho$ is $S = C - \frac12 \rho^2 n _\infty$. It satisfies
$S^2 = \rho^2$ and $X \cdot S = \frac12(\rho^2 - d^2)$ for a point at distance $d$ from the
center: positive inside, zero on the surface. For two spheres, $S_1 \cdot S_2$ tells whether
they are apart, touching or crossing.

## Where spheres meet

Two spheres meet in a circle, $S_1 \wedge S_2$; three in a pair of points,
$S_1 \wedge S_2 \wedge S_3$. The square of the result has a sign that says whether the
intersection is real, and the formula is the same when one sphere is a plane. Extracting the
two points needs one square root.

## With more beacons than needed

Four beacons and noisy distances: no point fits exactly. Subtracting the equations gives a
linear least-squares problem, a good start for the methods of Chapter 12.

## Contact and clearance

Spheres as cheap hulls around complicated parts; trees of spheres; capsules around robot
links, whose clearance is a distance between two segments. This last one is done with
ordinary vectors, because the conformal model has no simple object for a segment.

## The bill

Memory and operations for the same tasks in `Cga3`, `Pga3` and plain vectors. Rounding: for
coordinates in the thousands, $\mathbf{x}^2$ swamps the small terms, so the origin has to be
near the action.

## At work: beacons and a robot's elbow

`ch11_trilateration` locates a vehicle and shows what a bad beacon layout does to the error.
`ch11_clearance` watches the distance between an arm and a fence during a motion.

## Open questions

- Reading the two points out of a pair: check the formula and its behavior when the spheres
  just touch.
- Should this chapter use generated code from Chapter 3, or the engine? A dense conformal
  product has 1024 terms, none of them zero by the metric.
