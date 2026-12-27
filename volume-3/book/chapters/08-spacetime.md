# Chapter 8 · The Algebra of Spacetime

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Volume 1, Chapters 11 to 14.
> *Library:* `algebra::Sta`, new module `spacetime`. *Programs:* `ch08_events`, `ch08_observer`
> (headless).

Two people measure the same thing with different rulers and get different numbers. If the
rulers are merely turned against each other, the numbers combine into one that both agree
on: the length, $x^2 + y^2 + z^2$. At the start of the twentieth century it became clear
that clocks and rulers in relative motion disagree too, about times as well as distances,
and that one combination survives here as well:

$$
t^2 - x^2 - y^2 - z^2
$$

A quantity on which all observers agree calls for a vector whose square it is. That is the
entire step from space to spacetime. Volume 1, Chapter 11 prepared it by asking what happens
when basis vectors square to $-1$; this chapter finds out what the answer is good for.

**In this chapter you will learn:**

- events, worldlines and light rays as geometry;
- the algebra $\mathcal{G}(1,3,0)$ and its sixteen blades;
- what a clock measures, and why the straight path takes the longest time;
- how an observer splits spacetime into time and space with one product;
- why the algebra of space sits inside the algebra of spacetime.

## Events and intervals

Light clocks, one drawing, and the invariance of $t^2 - x^2$ from the constancy of the speed
of light. Units with $c = 1$: distances in light-seconds. Three kinds of separation: a clock
can travel between the events, a light ray can, or nothing can.

## Four basis vectors

$$
\gamma_0^2 = 1, \qquad \gamma_1^2 = \gamma_2^2 = \gamma_3^2 = -1
$$

From here on vectors of spacetime are written in plain italics,
$x = t\gamma_0 + x^k\gamma_k$, and bold letters are kept for what an observer calls vectors.
The $\gamma$ are *vectors*, not matrices; the famous matrices of Dirac are one
representation of them, as the Pauli matrices were for space. The unit volume
$I = \gamma_0\gamma_1\gamma_2\gamma_3$ squares to $-1$ and, unlike the one of space,
anticommutes with vectors.

## The time a clock shows

The length of a timelike worldline, $\tau = \int \sqrt{\dot{x}^2}\thinspace  d\lambda$, is what a
clock carried along it shows. In this geometry the detour is *shorter*: the traveling twin
comes back younger. No paradox, a triangle inequality with the sign reversed.

## An observer is a vector

An observer with velocity $\gamma_0$ multiplies by it:

$$
x \gamma_0 = t + \mathbf{x}, \qquad \mathbf{x} = x \wedge \gamma_0
$$

One product gives the time and the place. The bivectors $\mathbf{e}_k = \gamma_k \gamma_0$
square to $+1$, anticommute, and satisfy $\mathbf{e}_1\mathbf{e}_2\mathbf{e}_3 = I$. They
*are* a copy of the algebra of space, so everything in Volume 1 and in Chapters 1 to 7
happens in the even part of spacetime's algebra, once an observer is chosen. Another
observer has another copy.

## Bivectors come in two kinds

Six planes: three contain a time direction and square to $+1$, three are planes of space and
square to $-1$. Chapter 9 is about the difference between their exponentials.

## At work: muons and satellites

`ch08_events` classifies pairs of events. `ch08_observer` splits the same worldline for two
observers. The physics example is the muon that reaches the ground because its clock is
slow. In computer science the algebra is the test of Volume 1's engine: not a line of
`Multivector` changes.

## Open questions

- A type for spacetime vectors by hand, or the engine throughout? The engine first, measure
  later.
- Diagrams need a drawing convention for "perpendicular" in a plane with signature $(+,-)$;
  the figures program needs hyperbolas.
