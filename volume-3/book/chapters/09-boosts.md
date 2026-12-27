# Chapter 9 · Boosts Are Rotations

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 8, and Volume 1, Chapters 8
> and 16. *Library:* `spacetime`. *Programs:* `ch09_boosts`, `ch09_starry_sky` (headless).

Sitting in a moving train, you have a different time direction from someone on the platform.
In Volume 1 we met one kind of map that turns a direction into another without changing any
product: a rotor. So the question "how do the measurements of two observers compare?" has an
answer that we have already programmed. Only the plane is new. It contains a time direction,
its unit bivector squares to $+1$, and the exponential series that gave cosine and sine now
gives their hyperbolic relatives.

**In this chapter you will learn:**

- how a rotor in a plane with time gives the Lorentz transformation;
- why rapidities add and velocities do not;
- time dilation, length contraction and the loss of simultaneity, read off one picture;
- the Doppler effect and aberration, each in one line;
- why two boosts in different directions leave a rotation behind.

## A rotor with a hyperbolic angle

For an observer moving with velocity $v$ along $\mathbf{e}_1 = \gamma_1\gamma_0$,

$$
L = e^{\alpha \mathbf{e}_1 / 2}, \qquad v = \tanh \alpha, \qquad
L \gamma_0 \widetilde{L} = \gamma_0 \cosh\alpha + \gamma_1 \sinh\alpha
$$

The factor $\cosh\alpha = 1/\sqrt{1 - v^2}$ is the usual Lorentz factor. The sign in the
exponent differs from a rotation's because $\gamma_1\gamma_0$, not $\gamma_0\gamma_1$, is
the observer's $\mathbf{e}_1$; the section spends a paragraph on it.

## Adding velocities

In one plane,
$e^{\alpha\mathbf{e}_1/2}\thinspace  e^{\beta\mathbf{e}_1/2} = e^{(\alpha+\beta)\mathbf{e}_1/2}$. The
rapidities $\alpha$ and $\beta$ add, and the formula for the velocities is the addition
theorem of the hyperbolic tangent. No sum reaches 1. For any two velocities $u$ and $v$ of
spacetime, the relative velocity is $(u \wedge v) / (u \cdot v)$, and $u \cdot v$ is the
Lorentz factor.

## The three classics

One spacetime diagram, and three questions put to it: whose clock is slow, whose rod is
short, which events are simultaneous. Each effect is symmetric between the observers, and
the picture shows why that is no contradiction.

## Light

A light ray has a vector $k$ with $k^2 = 0$. The frequency an observer $u$ measures is
$k \cdot u$. Moving along with the ray at rapidity $\alpha$ gives
$\omega' = \omega e^{-\alpha}$: the Doppler effect. Directions shift too. If starlight
arrives at angle $\theta$ from the direction of motion, the moving observer sees $\theta'$
with

$$
\tan\frac{\theta'}{2} = e^{-\alpha} \tan\frac{\theta}{2}
$$

and at high speed the whole sky crowds forward.

## Two boosts make a turn

Boosts in different directions do not close. A product of two factors into a boost and a
rotation, $L_1 L_2 = L R$. For perpendicular boosts the angle is given by
$\tan\frac{\theta}{2} = \tanh\frac{\alpha}{2}\tanh\frac{\beta}{2}$. This is Wigner's
rotation, and for an electron on a curved path it adds up to the Thomas precession, which
corrects the fine structure of spectral lines by a factor of about two.

## At work: a starry sky

`ch09_boosts` checks the composition laws on random velocities. `ch09_starry_sky` moves a
list of stars by aberration and shifts their colors. In computer science the interesting
part is precision: near the speed of light, $1 - v$ loses digits and the rapidity does not.

## Open questions

- A `Boost` newtype as for `Rotor3`, or one type for all Lorentz rotors with a method that
  factors them?
- The Thomas precession deserves a derivation; it may fit better in Chapter 12, next to the
  $g$-factor.
