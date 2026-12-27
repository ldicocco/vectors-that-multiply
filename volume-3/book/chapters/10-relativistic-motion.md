# Chapter 10 · Relativistic Motion

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 8 and 9, and Volume 2,
> Chapters 3 and 4. *Library:* `spacetime`. *Programs:* `ch10_rocket`, `ch10_decay` (headless).

Newton's second law needs a time, and relativity has as many times as observers. But a
moving body carries its own clock, and everyone agrees on what that clock shows. Take
derivatives with respect to it, and mechanics can be written once for all: the velocity is a
vector of length one, the momentum is the mass times this vector, and its time part turns
out to be the energy.

**In this chapter you will learn:**

- proper velocity and proper acceleration, and why they are perpendicular;
- energy and momentum as one vector $p$ with $p^2 = m^2$;
- how to compute decays and collisions without choosing a frame;
- the rocket that accelerates forever, and its horizon;
- how a frame can be carried along a path without turning it.

## A velocity of length one

$v = dx/d\tau$ and $v^2 = 1$. Differentiating gives $v \cdot \dot{v} = 0$. The path is a
curve of unit speed, as in Volume 1, Chapter 21, and its curvature is the acceleration that
the traveler feels.

## Energy and momentum

$$
p = m v, \qquad p \gamma_0 = E + \mathbf{p}, \qquad E^2 - \mathbf{p}^2 = m^2
$$

For small speeds $E \approx m + \frac12 m \mathbf{v}^2$: the kinetic energy of school plus a
constant that was never noticed. Conservation of $p$ replaces two laws. For light,
$p^2 = 0$.

## Decays and collisions

Squaring removes what one does not want to know. A particle at rest decays into two: write
$p - p_1 = p_2$, square both sides, and the energy of the first product follows. The same
trick gives Compton's formula for the change of wavelength and the threshold energy for
creating a new particle. Each calculation is three lines, and none needs a Lorentz
transformation.

## The accelerated rocket

With constant felt acceleration $a$, the rotor $L = e^{a\tau\mathbf{e}_1/2}$ turns the
velocity steadily, and

$$
t = \frac{\sinh a\tau}{a}, \qquad x = \frac{\cosh a\tau}{a}
$$

The path is a hyperbola, the "circle" of this geometry. At one $g$, a human lifetime reaches
any place in the visible universe, as long as nobody at home is expected to wait. Light sent
after the rocket from behind the horizon never arrives.

## Carrying a frame

The velocity alone does not tell how the traveler's axes point. A rotor does:
$v = L\gamma_0\widetilde{L}$ and $\dot{L} = \frac12 \Omega L$, with the least turning if
$\Omega = \dot{v} \wedge v$. A gyroscope follows this rule. The sign convention of $\Omega$
differs from Volume 2's, and Appendix A compares them.

## At work: a trip and a detector

`ch10_rocket` integrates a trip with acceleration, turnaround and braking and compares ship
and Earth time with the formulas. `ch10_decay` reconstructs the mass of a short-lived
particle from the tracks of its products, with simulated measurement errors, the way it is
done in particle physics.

## Open questions

- Is there room for the relativistic Lagrangian $-m\sqrt{1 - \mathbf{v}^2}$ here? Part V may
  be the better place.
- Units in the examples: years and light-years for the trip, GeV for the detector. State
  them in the output.
