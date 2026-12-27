# Chapter 19 · Order, Chaos and Waves

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 15 to 17.
> *Library:* `mechanics`, `plane`. *Programs:* `ch19_section`, `ch19_lyapunov`
> (headless); figures: Poincaré sections.

The motions of the first chapters were orderly: swings, orbits, precession. For a long time
physicists believed that this is the normal case, and that systems which cannot be solved are
merely difficult. Around 1890 Henri Poincaré found that three bodies attracting each other can
move in a way that no formula will ever capture, although every step is determined by the one
before.

This chapter visits both sides. Orderly systems have coordinates in which nothing happens except
that angles grow steadily. Chaotic ones forget their initial state. And from the most orderly
description of all, a road leads out of classical mechanics altogether: to waves.

**In this chapter you will learn:**

- how to look at a motion in four dimensions through a slice;
- how to measure how fast a system forgets;
- why area in phase space is the right measure of an oscillation;
- how paths become rays, and rays hint at waves.

## A slice through phase space

With two degrees of freedom and constant energy, the motion fills at most three dimensions. Mark
the point each time it passes through a chosen surface. An orderly motion draws curves, a chaotic
one scatters. Area is preserved from mark to mark (Chapter 16), so nothing can be attracted to
anything.

## The simplest chaotic map

Take the pendulum, and make the step of the "kick, then drift" method of Chapter 17 absurdly large:

$$
p' = p - K\sin q, \qquad q' = q + p' ,
$$

with $K = h^2$ in suitable units. Known as the standard map, it shows islands of order in a sea
of chaos, and it is also a warning about step sizes.

## Forgetting

Two double pendulums started a billionth apart. The logarithm of their distance grows along a line,
whose slope is the Lyapunov exponent. The computer consequence: the *path* of a long chaotic
simulation is wrong, for any method and any precision. Averages can still be right.

## Action and angle

For an oscillation the area enclosed by the orbit in the phase plane, divided by $2\pi$, is the
action variable $J$, and the frequency is the slope of the energy,

$$
\omega = \frac{dH}{dJ} .
$$

The area can be computed with `polygon_area` from Volume 1, Chapter 3. Change the system slowly, by
shortening the pendulum's string, and the energy changes while the area does not.

## From paths to waves

Let $S(q, t)$ be the action of the actual path from a fixed start to the point $q$ at the time $t$.
Its slopes are the momentum and minus the energy, so that

$$
\frac{\partial S}{\partial t} + H\negthinspace \left(q, \nabla S\right) = 0 ,
$$

the Hamilton–Jacobi equation. The surfaces of constant $S$ move like wave fronts, and the paths are
perpendicular to them, like rays of light. Hamilton saw the analogy in the 1830s; Schrödinger took
it literally in 1926. Volume 3 continues from there.

## At work: a section and a slope

`ch19_section` computes slices for the double pendulum at three energies and writes them as points;
the figure shows order dissolving. `ch19_lyapunov` prints the growing distance and the fitted
slope.

What geometric algebra contributes: little. Area and the outer product carry the arguments, and the
rest is ordinary functions of ordinary numbers. The chapter should say so in one sentence and move
on.

## Open questions

- Output of chaotic runs differs between processors after some time. Snapshots may contain only
  short runs or robust averages.
- $J$ is the action variable here and the bivector of phase space in Chapter 16. Rename one of them.
