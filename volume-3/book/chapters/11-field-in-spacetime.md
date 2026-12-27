# Chapter 11 · The Field in Spacetime

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 5, 8 and 9. *Library:* `spacetime`,
> `calculus`. *Programs:* `ch11_moving_observer`, `ch11_invariants` (headless).

A charge at rest has an electric field and no magnetic one. Walk past it, and the charge is
a current, and there is a magnetic field. Did walking create it? Einstein's paper of 1905
opens with a puzzle of this kind, a magnet and a conductor in relative motion. In the
algebra of spacetime the puzzle has a short answer. There is one field, a bivector $F$. Each
observer splits it into planes that contain that observer's time direction and planes that
do not, and calls the first part electric and the second magnetic.

**In this chapter you will learn:**

- why the electromagnetic field is a bivector of spacetime;
- how $\mathbf{E}$ and $\mathbf{B}$ mix for a moving observer, from a single sandwich;
- the two quantities all observers agree on, and what they say about a field;
- Maxwell's equation in its shortest form, $\nabla F = J$;
- where the field carries its energy and momentum.

## One bivector, two halves

With $\mathbf{e}_k = \gamma_k\gamma_0$ the field $F = \mathbf{E} + I\mathbf{B}$ of Chapter 5
is already an element of the spacetime algebra: a plain bivector. The even algebra of space
hid it as "vector plus bivector". The split for an observer $u$ is
$\mathbf{E} = \frac12(F - uFu)$ and $I\mathbf{B} = \frac12(F + uFu)$.

## A moving observer

Instead of moving the observer forward, turn the field backward: $F' = \widetilde{L} F L$.
For velocity $\mathbf{v}$ this gives

$$
\mathbf{E}'_\perp = \gamma(\mathbf{E} + \mathbf{v} \times \mathbf{B})_\perp, \qquad
\mathbf{B}'_\perp = \gamma(\mathbf{B} - \mathbf{v} \times \mathbf{E})_\perp
$$

with the parts along $\mathbf{v}$ unchanged. The magnet and the conductor are solved in a
paragraph, and so is the field of a fast charge, flattened like a pancake.

## What everyone agrees on

$$
F^2 = \mathbf{E}^2 - \mathbf{B}^2 + 2I\thinspace  \mathbf{E} \cdot \mathbf{B}
$$

A rotor cannot change numbers or multiples of $I$, so both parts are the same for all. If
$\mathbf{E}\cdot\mathbf{B} = 0$, some observer sees a purely electric or a purely magnetic
field, depending on the sign of the first part. If both vanish and $F$ does not, it is light
for everybody.

## Maxwell, once more

With $\nabla = \gamma^\mu \partial _\mu$, where $\gamma^0 = \gamma_0$ and
$\gamma^k = -\gamma_k$, and the current $J = \rho\gamma_0 + J^k\gamma_k$,

$$
\nabla F = J
$$

Multiplying by $\gamma_0$ from the left gives back the equation of Chapter 5, and
$\gamma_0 J = \rho - \mathbf{J}$ explains its odd sign. With a potential,
$F = \nabla \wedge A$; under the condition $\nabla \cdot A = 0$ this becomes
$\nabla^2 A = J$.

## Energy and momentum

Through the plane perpendicular to $n$ flows the energy–momentum
$T(n) = \frac12 F n \widetilde{F}$. For $n = \gamma_0$ this is the energy density
$\frac12(\mathbf{E}^2 + \mathbf{B}^2)$ along $\gamma_0$ and Poynting's vector in space.

## At work: a charge passes by

`ch11_moving_observer` computes the field of a moving charge by boosting that of a resting
one and checks $\nabla F = 0$ away from the charge. `ch11_invariants` classifies random
fields and finds the observer who sees only one half.

## Open questions

- The split formulas $\frac12(F \mp uFu)$ were tested for a moving $u$; the library needs
  them as methods.
- Introduce $\gamma^\mu$ as the reciprocal frame of Volume 1, Chapter 14, or by the sign
  rule alone?
