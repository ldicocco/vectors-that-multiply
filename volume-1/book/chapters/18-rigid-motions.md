# Chapter 18 · Rigid Motions in Space

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 8, 16 and 17.
> *Library:* new module `pga3`, with `Motor`. *Programs:* `ch18_screw`,
> `ch18_formats` (headless); a view of a screw motion, with its axis as a line and a mirror
> as a plane.

Pick up a book and put it down somewhere else, turned any way you like. However complicated
your movement was, the same result can be reached by one simple motion: a turn around some
axis, combined with a slide along the same axis, like a nut on a bolt. This is the theorem of
Chasles, and it is a surprising fact about the space we live in.

In most software, a rigid motion is a rotation and a translation, stored side by side and
combined by a rule that is easy to get in the wrong order. In the projective algebra of space
it is a single element, a **motor**, and the axis of the bolt can be read off its logarithm. The
step from the plane to space is short: everything from Chapter 17 carries over, with planes in
the role of lines.

**In this chapter you will learn:**

- planes, points and lines in `Pga3`, and how to intersect and join them;
- motors: rotation and translation in one element with eight numbers;
- the screw axis, and the exponential that has it as its exponent;
- interpolation of positions and orientations together;
- how motors compare with 4×4 matrices and dual quaternions, in numbers and in cost.

## Planes, points and lines

A plane $ax + by + cz + d = 0$ is the vector
$\pi = a\thinspace \mathbf{e}_1 + b\thinspace \mathbf{e}_2 + c\thinspace \mathbf{e}_3 + d\thinspace \mathbf{e}_0$. Three planes meet
in a point,

$$
P = \mathbf{e}_{123} + x\thinspace \mathbf{e}_{032} + y\thinspace \mathbf{e}_{013} + z\thinspace \mathbf{e}_{021}
$$

and two planes in a line, which is a bivector: three coefficients for its direction, three for
its position. Not every bivector is a line; those with $B \wedge B \ne 0$ are screws, and they
are the subject of the chapter. Join and distance work as in the plane.

## Motors

A translation is two parallel mirrors, a rotation two crossing ones:

$$
T = 1 - \tfrac12\thinspace \mathbf{e}_0\thinspace \mathbf{t}, \qquad R = e^{-\theta L/2}, \qquad M = T R
$$

with the axis given by a unit line $L$, $L^2 = -1$. The rotors of Chapter 8 are the case where
$L$ passes through the origin. Motors compose by multiplication and act on points, lines and
planes by the sandwich $M X \widetilde{M}$.

## Screws

Turning by $\theta$ around $L$ and sliding by $d$ along it commute, so they fit in one
exponential:

$$
M = e^{-\frac12 (\theta - d I) L}, \qquad I = \mathbf{e}_{0123}, \quad I^2 = 0
$$

A positive $d$ moves the way a right-handed screw advances. The number $\theta - dI$ is a dual
number, the kind that Chapter 20 uses for derivatives. The logarithm splits a motor back into
axis, angle and slide: that is Chasles' theorem, as a function. A pure translation is the
limit in which the axis goes to infinity, and needs its own branch in the code.

## Motors, matrices and dual quaternions

| | Motor | 3×4 matrix | Dual quaternion |
|---|---|---|---|
| Numbers stored | 8 | 12 | 8 |
| Multiplications to compose | 48 | 36 | 48 |
| Repairing rounding errors | one normalization | orthogonalization | one normalization |
| Acts on planes and lines | the same sandwich | other matrices | with extra rules |

Dual quaternions are the same algebra under another name, as quaternions were in Chapter 9.
Matrices remain the better choice for moving many points by one motion, and the chapter says
so with a measurement.

## At work: a bolt, a robot's wrist, a scanner

- **Physics:** `ch18_screw` recovers the axis and the pitch of a helix from two positions of a
  body. Velocities of rigid bodies and pairs of force and torque are bivectors in this algebra;
  Volume 2, Chapter 8 builds mechanics on that.
- **Computer science:** `ch18_formats` converts motors to and from matrices and checks that both
  move points in the same way, then interpolates between two scanner poses with a motor and
  with separate rotation and translation, and compares the paths.

## Open questions

- Is `Versor<Pga3>` from Chapter 16 enough, or does the chapter need a type `Motor` with eight
  numbers? The first exists already; Volume 4, Chapter 2 is about the second.
- The logarithm near zero angle: a closed formula with two thresholds, and tests on both sides.
- How to normalize an element that is almost a motor; the formula takes a dual square root.
