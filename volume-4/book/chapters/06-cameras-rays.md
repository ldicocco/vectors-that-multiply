# Chapter 6 · Cameras and Rays

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 2;
> Volume 1, Chapters 17, 18 and 19. *Library:* `rigid`, new module `camera`. *Programs:*
> `ch06_projection`, `ch06_borescope` (headless, writes an image).

A camera is a point and a plane. The image of something in the world is found by drawing a
line from it to the point and marking where the line meets the plane. That sentence is the
whole theory of the pinhole camera, and in projective geometric algebra it is also the
formula: join, then meet.

A ray tracer runs the sentence backward. It starts at the point, goes through a pixel and
asks what the line meets first. Both directions need the same two operations, and neither
needs a formula for each kind of object. What the algebra does not give for free is speed
and the nearest hit, and the chapter shows what has to be added.

**In this chapter you will learn:**

- how to write projection as a join followed by a meet;
- what happens to points at infinity, and why vanishing points need no special case;
- how to intersect a ray with a plane, a triangle and a sphere;
- how a few dozen lines turn that into an image.

## Join, then meet

With camera center $C$, image plane $\pi$ and a point $X$ of the world,

$$
X' = (C \vee X) \wedge \pi .
$$

The same formula projects a line $L$ to $(C \vee L) \wedge \pi$, the line in which the plane
through $C$ and $L$ cuts the image. Pixel coordinates follow from the camera's own frame,
which a motor carries through the world.

## Intrinsics and lenses

Focal length and image center as a map of the image plane; how this relates to the 3×4
camera matrix used in computer vision. Lens distortion is not a projective map, and no
algebra makes it one: it stays a separate step.

## Rays

A ray is a line with a starting point and a direction. For a triangle with corners $A$, $B$
and $C$, the signs of $L \vee (A \vee B)$ and its two companions tell on which side of each
edge the ray passes. The same three numbers, divided by their sum, are the barycentric
coordinates of the hit. A sphere is easier in `Cga3`, where the meet of line and sphere is a
pair of points whose square says whether they are real.

## Light

Reflection is the mirror of Volume 1, Chapter 6. Refraction is a rotation in the plane of
incidence by an angle from Snell's law. A minimal path tracer adds random directions, and
seeded randomness keeps the image reproducible.

## At work: looking into a bore

`ch06_projection` projects a calibration board and compares with a camera matrix.
`ch06_borescope` renders the inside of a drilled hole as an inspection camera would see it,
and writes the image file by hand.

## Open questions

- Sign conventions for the join in `Pga3`: fix them in Volume 1, Chapter 14, and test the
  triangle criterion for both orientations.
- Which image format needs no dependency and displays on GitHub? Perhaps a small PNG
  writer without compression.
- Is a path tracer too much for one chapter? Direct light with shadows may be enough.
