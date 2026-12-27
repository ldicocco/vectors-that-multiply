# Chapter 3 · Stepping Through Time

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 1 and 2.
> *Library:* `mechanics` (`rk4_step`, `leapfrog_step`). *Programs:* `ch03_order`,
> `ch03_long_run` (headless).

An equation of motion says how a state changes at this instant. A computer needs to know what
the state will be a hundredth of a second later. The gap between the two is bridged by an
*integrator*, and a surprising amount of what a simulation gets right or wrong is decided
there and not in the physics.

The obvious method, multiply the rate by the time step and add, turns a planet's orbit into a
spiral. A better method follows the orbit to ten digits, but loses energy so slowly that you
notice only after a week of computing. A third one is less accurate at every single step, and
yet its planet is still in orbit after a billion steps. This chapter builds all three.

**In this chapter you will learn:**

- how to turn an equation of motion into a program that works for any kind of state;
- what the order of a method is, and how to measure it;
- why the energy is the best alarm signal of a simulation;
- how to step a rotor without leaving the rotors.

## Euler's method, and why it fails

One step is $y \mapsto y + h\thinspace f(y)$. For an oscillator with frequency 1 the state turns in the
phase plane and at the same time grows by the factor $\sqrt{1 + h^2}$ per step. The growth is
exponential however small $h$ is. This single calculation justifies the rest of the chapter,
and Chapter 15 will read it geometrically: Euler's method creates area.

## Looking ahead: midpoint and Runge–Kutta

Evaluate the rate in the middle of the step, using a trial step to get there. Then four
evaluations, weighted $1, 2, 2, 1$: the classical method in `rk4_step`. The function is generic
over the state, which must only know how to be added and scaled. A table shows the error at a
fixed time for halved steps: factors 2, 4 and 16.

## Kick, drift, kick

When the force depends only on the position, half a kick, a drift and half a kick make the
**leapfrog** step. It needs one evaluation of the force per step and is of second order. Its
energy oscillates but does not drift. The reason must wait for Chapter 17; here the chapter
only shows the measurement and names the mystery.

## Stepping rotors

A rotor cannot simply be added to its change: the sum does not have length 1. Two ways out:

- add anyway, with `rk4_step` on `Even3`, and normalize now and then;
- turn by a rotor in every step, $R \mapsto R\thinspace e^{-\Omega_B h/2}$, which stays on the unit sphere
  by construction.

The second is the simplest example of a *geometric integrator*. With $\Omega_B$ taken at the
middle of the step it is of second order.

## Choosing a method

| Situation | Method |
|---|---|
| short run, high accuracy, any forces | Runge–Kutta 4 |
| long run, forces from a potential | leapfrog, or its relatives in Chapter 17 |
| friction, driving forces | Runge–Kutta, with a smaller step where needed |
| attitude | exponential steps with rotors |

## At work: a year in orbit

`ch03_order` prints the error table. `ch03_long_run` follows a satellite for a simulated year
with the same number of force evaluations for each method, and prints the relative energy error
at the end of every month. For computer science: accumulating time as `step as f64 * h` and not
by repeated addition, reproducible runs, and the difference between truncation and rounding
errors, visible as the V-shaped curve of error against step size.

## Open questions

- Adaptive steps deserve a section, but they destroy the good behavior of leapfrog. Mention
  here, explain in Chapter 17?
- The generic bound of `rk4_step` needs `Copy`; systems of many bodies need a `Vec`. Decide
  whether to provide a second version or a fixed-size array type.
- Choose the step sizes so that the output is identical on different processors.
