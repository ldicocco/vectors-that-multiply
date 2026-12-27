# Chapter 5 · Robust Geometry

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Volume 1, Chapters 2, 3
> and 14. *Library:* new module `exact`. *Programs:* `ch05_orientation_map`,
> `ch05_convex_hull` (headless).

Three points, one question: does the path through them turn left or right? Volume 1 answers
it with the sign of $(\mathbf{b} - \mathbf{a}) \wedge (\mathbf{c} - \mathbf{a})$. When the
points are nearly in line, that area is tiny, rounding errors are of the same size, and the
sign is a coin toss.

A slightly wrong length is harmless. A wrong sign is not. An algorithm that builds a convex
hull or a triangulation decides its next step from such signs, and contradictory answers
lead it to a shape that cannot exist, a crash, or a loop that never ends. This chapter is
about getting the sign right every time, while paying for exactness only when it is needed.

**In this chapter you will learn:**

- why rounding errors break algorithms whose formulas are correct;
- how to bound the error of an outer product, and use the bound as a filter;
- exact sums and products of floating-point numbers;
- how to combine both into a test that is fast and always right.

## A picture of the damage

Evaluate the orientation of a point on a very fine grid next to a line, and color the
answers. Instead of two clean halves there is a ragged border with islands on the wrong side.
The figure is drawn from real evaluations.

## Error bounds

Each floating-point operation returns the exact result times $1 + \delta$ with
$|\delta| \le 2^{-53}$. Follow that through the six operations of a 2D outer product of
differences to obtain a bound: if the computed area is larger in size than the bound, its
sign is right. Nearly all calls end here.

## Exact arithmetic with floats

The rounding error of a sum of two floats is itself a float and can be computed. The same
holds for a product, with a fused multiply-add. A number is then a sum of floats that do not
overlap, an *expansion*. This is the approach of Jonathan Richard Shewchuk, *Adaptive
Precision Floating-Point Arithmetic and Fast Robust Geometric Predicates* (1997).

## Four predicates, one operation

Orientation in the plane and in space, and the in-circle and in-sphere tests, are all signs
of an outer product. For the last two, the points are lifted to the conformal space of
Volume 1, Chapter 19: four points lie on one circle exactly when
$P_1 \wedge P_2 \wedge P_3 \wedge P_4 = 0$. With `Expansion` as a `Scalar`, the engine
computes all of them exactly.

## At work: a hull that finishes

`ch05_orientation_map` prints how many signs plain arithmetic gets wrong near a line.
`ch05_convex_hull` builds a hull of nearly collinear survey points with both tests and
validates the result.

## Open questions

- Does a scalar type that owns a `Vec` fit the `Scalar` trait, which requires `Copy`? A
  fixed-size expansion with a proven maximum length may be needed.
- The crates `robust` and `geometry-predicates` exist already. Use one as an independent
  check?
- Underflow and overflow break the exactness argument. State the range in which it holds.
