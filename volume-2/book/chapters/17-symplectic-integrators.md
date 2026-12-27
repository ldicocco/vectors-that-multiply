# Chapter 17 · Integrators That Keep the Area

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 3, 15 and 16.
> *Library:* `mechanics` (`leapfrog_step`; a fourth-order step is planned). *Programs:*
> `ch17_shadow`, `ch17_outer_planets` (headless).

Chapter 3 ended with a mystery. The leapfrog method is less accurate than Runge–Kutta at every
step, and still its energy error stays bounded for as long as anyone has cared to compute, while
the better method slowly drifts away.

The solution is a change of perspective. Leapfrog is not a good approximation of the given
problem that happens to behave well. It is an (almost) *exact* solution of a slightly different
problem, with a slightly different energy, and that energy it conserves.

**In this chapter you will learn:**

- why kicks and drifts are shears, and what that implies;
- how to compose steps into methods of higher order;
- what a shadow Hamiltonian is and how to measure it;
- what you lose when you change the step size.

## Two shears

If $H = T(p) + V(q)$, each half alone is trivial to solve. Under $V$ alone the position stands
still and the momentum changes; under $T$ alone it is the other way round. Both are shears of the
phase plane, and a shear preserves area. So does any chain of shears: the area $J$ of Chapter 16 is
preserved *exactly*, for every step size.

## Symmetric chains

Kick, then drift: order 1. Half a kick, a drift, half a kick: order 2, because the step is its own
inverse when time runs backward. Three leapfrog steps with the lengths $w_1h$, $w_0h$, $w_1h$ and

$$
w_1 = \frac{1}{2 - \sqrt[3]{2}} \approx 1.3512, \qquad w_0 = 1 - 2w_1 \approx -1.7024
$$

have order 4 (Yoshida 1990). One of the steps goes backward in time, which looks absurd and is
unavoidable at this order.

## The shadow

For $T = \frac12p^2$ the leapfrog step (half kick, drift, half kick) solves, up to terms of order
$h^4$, the motion with the energy

$$
\widetilde{H} = H + h^2\left(\frac{p^2\thinspace V''(q)}{12} - \frac{V'(q)^2}{24}\right) .
$$

For the oscillator everything can be computed exactly: the conserved quantity is
$p^2 + (1 - h^2/4)\thinspace q^2$. The state moves on an ellipse instead of a circle, forever, until at
$h = 2$ the ellipse opens and the method explodes.

The series behind $\widetilde{H}$ does not converge in general. The precise statement is that the
drift is exponentially small in $1/h$ for long but finite times; the chapter states it without
proof.

## Steps of different length

Changing $h$ changes the shadow, and the protection is gone. Remedies: a change of the clock as in
Chapter 6, or fixed but different steps for different parts of the force.

## At work: the outer planets

`ch17_shadow` prints the greatest error of $H$ and of $\widetilde{H}$ for a pendulum. In a trial,
halving the step divided the first by 4 and the second by 16. `ch17_outer_planets` integrates the
Sun and the four giant planets for a hundred thousand years with a step of a hundred days, with
leapfrog, the fourth-order method and Runge–Kutta, and prints the energy errors. For computer
science: compensated summation, because after millions of steps rounding becomes the larger error.

## Open questions

- A million years, as the outline promises, takes a few million steps: fine in release mode, too
  slow for a snapshot test in debug mode. Shorten the run or give the example its own profile?
- Initial data for the planets need a citable source.
- Results must be the same on every processor for the snapshot. After so many steps, print few
  digits, and only errors, not positions.
