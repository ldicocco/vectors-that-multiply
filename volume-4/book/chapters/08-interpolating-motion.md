# Chapter 8 · Interpolating Motion

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 2;
> Volume 1, Chapters 8, 16 and 18. *Library:* `rigid`. *Programs:* `ch08_screw_path`,
> `ch08_camera_track` (headless).

A measuring arm reports its pose ten times a second, and you need to know where the probe was
between two reports. For a position the answer is easy: walk along the straight line. For a
pose, position and direction together, there is no straight line to walk along, and
interpolating the twelve numbers of a matrix produces something that is not a rigid motion at
all.

Volume 1 solved the problem for rotations: take the logarithm of the step between two rotors,
scale it, and take the exponential. The same three words solve it for rigid motions, and the
path that comes out is a screw: a turn about a line with a glide along it.

**In this chapter you will learn:**

- how to interpolate between two poses along a screw;
- why there is more than one reasonable path, and how to choose;
- how to build smooth curves through many poses;
- how motors compare with matrices and dual quaternions here.

## The screw between two poses

$$
M(t) = \exp\bigl(t \log(M_1 \widetilde{M_0})\bigr)\thinspace  M_0 , \qquad 0 \le t \le 1 .
$$

The logarithm of a motor is a line, the screw axis, with an angle and a glide. The special
cases (pure translation, a half turn, a tiny step) need care, and each gets a test. The
motors $M$ and $-M$ describe the same pose, so the sign must be chosen first, as for rotors.

## Another path, just as good

Turning at constant rate while the *origin of the tool* moves in a straight line is not the
same path. The screw treats all points alike and does not depend on the choice of an origin,
which makes it the natural path for a rigid body as such. The straight line is what a welder
wants. The chapter plots both.

## Splines

A cubic curve through many poses: de Casteljau's construction with screw interpolation in
place of straight lines, and a cumulative B-spline with continuous velocity and acceleration.
How to read the velocity off as a bivector.

## Blending many motions

A weighted sum of motors, scaled back to length 1, is a cheap approximation to a weighted
mean of poses. How good it is for nearby poses, and how it fails for distant ones. The same
idea with dual quaternions is known from character animation; here it blends calibrated
poses.

## The competition

Dual quaternions are the even part of `Pga3` with other names, so nothing separates the two
except notation and what surrounds them. Matrices are faster at moving points and worse at
everything in this chapter. A table counts numbers and operations.

## At work: a probe between two reports

`ch08_screw_path` prints both paths and their largest distance. `ch08_camera_track` fits a
smooth curve through noisy poses.

## Open questions

- Which library function carries the logarithm: `rigid`, or the general versor code of
  Volume 1, Chapter 16?
- State precisely in what sense the screw is a shortest path. For rigid motions there is no
  metric that is invariant on both sides, so the claim needs its conditions (check).
