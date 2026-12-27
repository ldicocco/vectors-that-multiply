# Chapter 6 · The Square Root of an Orbit

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 5; Volume 1,
> Chapters 5 and 8. *Library:* `plane`, `space`. *Programs:* `ch06_near_miss`,
> `ch06_levi_civita` (headless).

A comet that almost hits the Sun is a nightmare for an integrator. The force grows without
limit, and the time step has to shrink accordingly. If the comet does hit the Sun, the
equation of motion stops making sense altogether.

There is a change of variables that removes the problem completely, and it is one of the most
surprising facts in mechanics. Take the square root of the orbit, and slow the clock down near
the Sun. In the new variables the comet is a weight on a spring: a harmonic oscillator, the
simplest system there is. Even a collision is nothing special; the weight passes through its
rest position.

**In this chapter you will learn:**

- how the square of an even element turns an oscillation into a Kepler ellipse;
- how the same idea works in space, where complex numbers do not reach;
- why a rotor with a length, a *spinor*, is the natural square root of a vector;
- how to compute near misses without tiny steps.

## Squaring an ellipse

An ellipse around its *center*, squared as a set of complex numbers, is an ellipse around a
*focus*. Show it with a figure first, then with $z = a\cos s + b\thinspace I\sin s$.

## The plane

Every vector of the plane is a turned and stretched copy of $\mathbf{e}_1$:

$$
\mathbf{x} = U\thinspace \mathbf{e}_1\thinspace \widetilde{U}, \qquad r = U\widetilde{U} ,
$$

with an even element $U$. In the plane this equals $U^2\mathbf{e}_1$, so $U$ really is a square
root. Now run a clock $s$ that slows down close to the center, $dt = r\thinspace ds$. With the energy per
unit of mass $E = \frac12\dot{\mathbf{x}}^2 - k/r$, the equation of motion becomes

$$
\frac{d^2U}{ds^2} = \frac{E}{2}\thinspace U .
$$

For a bound orbit $E < 0$, and this is an oscillator with frequency $\sqrt{-E/2}$. The gravity
constant has disappeared from the equation and lives on in the value of $E$. The transformation
is due to Levi-Civita. Draft the derivation in full; it takes about ten lines.

## Space

In space the same formula $\mathbf{x} = U\thinspace \mathbf{e}_1\thinspace \widetilde{U}$ works with an even element of
four components. Four numbers for a vector of three: turning $U$ by a rotation about
$\mathbf{e}_1$ first changes nothing. We are free to choose, and the choice

$$
\frac{dU}{ds} = \tfrac12\thinspace \dot{\mathbf{x}}\thinspace U\thinspace \mathbf{e}_1
$$

(with $\dot{\mathbf{x}}$ the ordinary velocity) gives the same equation of an oscillator, now in
four dimensions. In matrix form this is the transformation of Kustaanheimo and Stiefel (1965),
known for looking as if it fell from the sky. Here it is the formula for turning and stretching a
vector. This is one of the best arguments for geometric algebra in the whole volume, and the
chapter should show both versions side by side.

## Time

The position follows from sines and cosines of $s$; the time follows from an integral of
$U\widetilde{U}$, which can be done in closed form. That integral *is* Kepler's equation.

## Disturbed motion

With an extra acceleration $\mathbf{f}$ the energy is no longer constant and becomes a variable
of its own:

$$
\frac{d^2U}{ds^2} = \frac{E}{2}\thinspace U + \frac{r}{2}\thinspace \mathbf{f}\thinspace U\thinspace \mathbf{e}_1, \qquad
\frac{dE}{ds} = r\thinspace \dot{\mathbf{x}}\cdot\mathbf{f} .
$$

The right-hand sides stay finite at $r = 0$, and an ordinary integrator with ordinary steps
is enough.

## At work: a near miss

`ch06_near_miss` follows a comet with a closest approach of a thousandth of the initial
distance: `rk4_step` in ordinary variables, and the exact oscillator. It prints the number of
force evaluations and the error. (A trial comparison for a moderate orbit agreed to eleven
digits.) `ch06_levi_civita` prints a table that shows the squared ellipse.

## Open questions

- How much room for disturbed motion? That is where regularization is used in practice.
- $U$ and $-U$ give the same position. Connect to the $-R$ of Volume 1, Chapter 8, and leave
  spin for Volume 3.
