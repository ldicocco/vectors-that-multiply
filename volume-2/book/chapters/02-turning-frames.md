# Chapter 2 · Motion and Turning Frames

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Volume 1, Chapters 7 and 8.
> *Library:* `space`, `mechanics`. *Programs:* `ch02_foucault`, `ch02_drop_tower` (headless).

A pendulum in a church in Paris swings to and fro, and in the course of a day its plane of
swing turns, though nothing pushes it sideways. The explanation is that nothing pushes it at
all: the church turns. We live in a turning laboratory, and every measurement we make has to
be translated between the laboratory and a frame that does not turn.

The translation is a rotor that depends on time. All the strange forces of turning frames, the
centrifugal, the Coriolis and the Euler force, are what is left when this rotor is
differentiated twice.

**In this chapter you will learn:**

- how to differentiate a rotor, and why its rate of turning is a bivector;
- the difference between the rate seen from space and the rate seen from the body;
- where centrifugal and Coriolis forces come from, with their signs;
- how to compute the motion of Foucault's pendulum.

## The derivative of a rotor

Since $R\widetilde{R} = 1$ at every moment, the derivative of the product is zero, and
$\dot R\widetilde{R}$ equals minus its own reverse. An even element with that property has no
scalar part: it is a bivector. We call it $-\frac12\Omega$, so that

$$
\dot R = -\tfrac12\thinspace \Omega\thinspace R .
$$

For a constant $\Omega$ the solution is $R = e^{-\Omega t/2}R_0$: the plane of $\Omega$ is the
plane of the rotation and its size is the angle per second. The factor and the sign are those
of Volume 1, Chapter 8.

## Velocity

A point fixed in the turning body, $\mathbf{x} = R\thinspace \mathbf{y}\thinspace \widetilde{R}$, moves with

$$
\dot{\mathbf{x}} = \mathbf{x} \rfloor \Omega .
$$

The contraction turns $\mathbf{x}$ by a right angle inside the plane of $\Omega$ and drops the
part perpendicular to it. In space this is the
familiar $\vec\omega \times \vec x$, but it needs no axis, and it holds in the plane and in
four dimensions as well.

## Seen from space, seen from the body

A gyroscope mounted on a satellite measures the rate in the satellite's own axes. The two
rates are related by the rotor itself, and so there are two forms of the equation:

$$
\Omega = R\thinspace \Omega_B\thinspace \widetilde{R}, \qquad \dot R = -\tfrac12\thinspace \Omega\thinspace R = -\tfrac12\thinspace R\thinspace \Omega_B .
$$

Draft a warning: most sign and order errors in attitude software are confusions of these two.
In the library, a type could tell them apart (exercise).

## The forces of a turning frame

Differentiate $\mathbf{x} = R\thinspace \mathbf{y}\thinspace \widetilde{R}$ twice, with $\mathbf{y}$ moving in the
turning frame. Everything can be written inside one pair of rotors:

$$
\ddot{\mathbf{x}} = R\left(\ddot{\mathbf{y}} + 2\thinspace \dot{\mathbf{y}}\rfloor\Omega_B +
\mathbf{y}\rfloor\dot\Omega_B + (\mathbf{y}\rfloor\Omega_B)\rfloor\Omega_B\right)\widetilde{R} .
$$

Moved to the side of the forces, the three extra terms are the Coriolis force
$-2m\thinspace \dot{\mathbf{y}}\rfloor\Omega_B$, the Euler force $-m\thinspace \mathbf{y}\rfloor\dot\Omega_B$ and the
centrifugal force $-m\thinspace (\mathbf{y}\rfloor\Omega_B)\rfloor\Omega_B$. A two-line check in the plane:
for $\mathbf{y} = \mathbf{e}_1$ and $\Omega_B = \omega\thinspace \mathbf{e} _{12}$ the last one is
$+m\omega^2\mathbf{e}_1$, outward, as it should be.

Compare with the usual formula, term by term. The derivation is the same length; what changes
is that no right-hand rule is needed, and that the rotor stays outside.

## At work: Foucault's pendulum

`ch02_foucault` integrates a small swing in local axes (east, north, up) at a given latitude
$\lambda$, with only the Coriolis term added. The plane of swing turns by
$-\omega\sin\lambda$ per unit of time, clockwise in the northern hemisphere. The program fits
the direction of swing and compares; in a trial the two angles agreed to three decimals.
`ch02_drop_tower` drops a ball from 110 meters and finds the famous small shift to the east.

A section for computer science: integrating a gyroscope's readings into an attitude, one
`Rotor3::exp` per sample, and the drift that results.

## Open questions

- Write $\mathbf{x}\rfloor\Omega$ from the start, or first $\frac12(\mathbf{x}\Omega - \Omega\mathbf{x})$?
  The second needs no new notation for readers who skipped Volume 1, Chapter 13.
- Which latitude and length give a printable result within a short run?
- Does the library get types `BodyRate` and `SpaceRate`, or is that an exercise?
