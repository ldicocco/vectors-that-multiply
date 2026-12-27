# Chapter 12 · Optimizing over Motions

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 6, 8 and 10;
> Volume 1, Chapters 16 and 20; helpful: Volume 2, Chapters 10 and 11. *Library:* `fit`,
> `dual`. *Programs:* `ch12_descent`, `ch12_bundle` (headless).

Finding the lowest point of a valley is simple in principle: look where the ground falls and
take a step. The rule assumes that you may step in any direction. A rotor may not. Its four
coefficients lie on a sphere, and a step along the gradient leaves the sphere at once.

One can step anyway and scale back, or add a penalty for leaving. There is a cleaner way,
and Volume 2 uses the same idea to derive the motion of a rigid body from an action. Do not
change the coefficients of the rotor; multiply it by a small rotation. The unknown of each
step is then a bivector, which is free to be anything, and the result is a rotor by
construction.

**In this chapter you will learn:**

- how to define the gradient of a function of a rotor or a motor;
- how to compute it with the dual numbers of Volume 1;
- the Gauss–Newton method for sums of squared errors;
- how a small bundle adjustment puts cameras and points in place.

## Steps that stay on the surface

For a function $f$ of a rotor, look at $f(e^{-\eta/2} R)$ for a small bivector $\eta$. Its
three slopes along the unit planes form a bivector, the gradient, and a descent step is

$$
R \leftarrow e^{\thinspace \alpha\thinspace  \mathrm{grad} f / 2}\thinspace  R .
$$

For motors there are six slopes instead of three. Turning and shifting are measured in
different units, so the step needs a scale for one against the other. That choice is the
user's, and no algebra makes it.

## Slopes for free

The rotation by a small bivector, computed with dual numbers, delivers one slope per
evaluation. Three evaluations give the gradient of a rotor function exactly. Forward mode is
fine for three or six unknowns; for thousands, reverse mode is needed, and the chapter says
what that is without building it.

## Gauss–Newton

Most problems here are sums of squared errors. Linearize the *errors* instead of the sum, and
solve a small linear system for $\eta$. Near the solution this converges in a few steps.
Damping keeps it safe far away. Chapter 9's inverse kinematics was already an instance.

## Many cameras, many points

Bundle adjustment: all camera poses and all points are unknown, and all errors are pixel
distances. The linear system is large but nearly empty, and eliminating the points first
makes it small.

## At work: straightening a mosaic

`ch12_descent` compares three ways to fit a rotor: free coefficients with scaling, a penalty,
and bivector steps. `ch12_bundle` adjusts a handful of cameras around a synthetic part.

## Open questions

- Fix the sign of the gradient against the convention $R = e^{-\theta B/2}$, with a test.
- `Rotor3` works with `f64` only. Use the generic engine with `Dual`, or make the
  hand-written type generic?
- Bundle adjustment needs sparse linear algebra. Keep the problem small enough for a dense
  solver.
