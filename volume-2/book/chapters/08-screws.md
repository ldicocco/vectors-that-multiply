# Chapter 8 · Screws

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 7; Volume 1,
> Chapters 17 and 18. *Library:* `Pga3`, motors (planned in Volume 1), `mechanics`.
> *Programs:* `ch08_thruster` (headless); viewer: a screw axis.

So far a rigid body turned about its center of mass, or its center of mass moved, and the two
motions were treated in separate chapters with separate equations. A drone with one broken
motor does both at once, and so does a door on two springs, a satellite whose thruster is
slightly off center, and every link of a robot arm.

In the projective algebra of Volume 1, Chapter 18, a translation and a rotation are the same
kind of element, and any combination of them is a screw. This chapter does mechanics with
screws: one velocity, one momentum, one force and one equation.

**In this chapter you will learn:**

- how a single bivector describes the velocity of every point of a moving body;
- how forces and torques combine into one object, a line with a strength;
- the equation of motion that contains Newton's and Euler's;
- when this unification pays, and when it only looks elegant.

## The velocity of a body

A motor $M$ with $M\widetilde{M} = 1$ carries the body from its reference position to its present
one. As for rotors, $\dot M\widetilde{M}$ is a bivector:

$$
\dot M = -\tfrac12\thinspace V\thinspace M = -\tfrac12\thinspace M\thinspace V_B .
$$

$V$ has six components: three for turning and three for translation. Its geometric content is a
line in space, the axis of the screw, together with a pitch.

## Forces are lines

A force has a line of action, and moving the force along that line changes nothing. A line is a
bivector in $\mathcal{G}(3,0,1)$. The sum of several forces is a sum of bivectors, and it is in
general not a line but a screw: a force together with a torque about its direction. A pair of
opposite forces adds up to a line at infinity, a pure torque.

## Momentum and inertia

The inertia of a body maps the six components of $V_B$ to the six components of the momentum
$P_B$. Two points need care, and the chapter must not hide them: momentum and velocity live in
spaces that are dual to each other, so a duality (Hodge or Poincaré, to be chosen with Volume 1,
Chapter 18) is part of the map; and with the origin at the center of mass, the map is diagonal.

## One equation

In space the momentum changes by the applied force; in the frame of the body the same statement
is

$$
\dot P_B = V_B \times P_B + F_B ,
$$

with the commutator product, exactly the form of Chapter 7 (check, with the chosen duality).
Written out, it contains $m\dot{\mathbf{v}} = \mathbf{F}$ and Euler's equations.

## When it pays

- **Pays:** chains of bodies, where velocities and forces are passed from joint to joint; that is
  the recursive Newton–Euler method of Volume 4, Chapter 9.
- **Does not pay:** a free body in uniform gravity. The two separate equations are simpler, and
  the separation into center of mass and rotation is exact.

Mention the ancestry: Ball's theory of screws, and the six-dimensional spatial vectors used in
robotics, which are the same mathematics in matrix form.

## At work: a thruster off center

`ch08_thruster` fires a thruster that misses the center of mass by a centimeter and prints the
path and the attitude, once with one screw equation and once with Chapters 3 and 7 separately.
The results must agree within the integrators' error.

## Open questions

- This chapter depends on conventions that Volume 1, Chapter 18 has not fixed: planes as
  vectors, which duality, the order of the six components. Do not draft formulas for the inertia
  map before that.
- An exponential integrator needs the exponential of a screw. Closed form or series?
