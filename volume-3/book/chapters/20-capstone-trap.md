# Chapter 20 · Capstone: A Particle in a Trap

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 5, 9, 12, 14 and 15; Volume 2, Chapters 14
> and 17. *Library:* all of it. *Programs:* `ch20_trap`, `ch20_g_minus_two` (headless); viewer `trap`.

A single electron can be held for months between a few pieces of metal, in a strong magnetic
field and a weak electric one. Hans Dehmelt called such an arrangement a "geonium atom", an
electron bound to the Earth. By listening to its motion, physicists have measured the
electron's magnetic moment to better than one part in a trillion, one of the most precise
comparisons between theory and experiment ever made.

We cannot reach that precision, but we can build the experiment. It needs a field that
solves Maxwell's equations, a charge that moves in it, a spin that precesses along, and an
integrator that can be trusted over millions of turns. Each of these is a chapter of this
volume.

**In this chapter you will learn:**

- why no static electric field can hold a charge alone, and how a magnetic field helps;
- the three motions of a trapped particle, and how they are nested;
- how one rotor carries both the velocity and the spin;
- what the number $g - 2$ is, and why it can be measured as a beat;
- how to design a long simulation so that its errors can be believed.

## The trap

The potential $\phi \propto z^2 - \frac12(x^2 + y^2)$ satisfies $\nabla^2\phi = 0$, so it
confines along the axis and pushes outward across it. That a purely electric trap must fail
is a consequence of Chapter 2. The magnetic field along the axis turns the outward push into
a slow drift around the center.

## Three frequencies

With the free cyclotron frequency $\omega_c = qB/m$ and the axial frequency $\omega_z$,

$$
\omega_\pm = \tfrac12\left(\omega_c \pm \sqrt{\omega_c^2 - 2\omega_z^2}\right), \qquad
\omega_c^2 = \omega_+^2 + \omega_z^2 + \omega_-^2
$$

A fast small circle, a slow large one, and an oscillation between them. The motion across
the axis is solved with the even elements of the plane, as in Volume 1, Chapter 5. The slow
circle has negative energy: friction makes it grow. The trap is not stable in the ordinary
sense, which is a good lesson about Hamiltonians.

## The spin goes along

For $g = 2$ the rotor of Chapter 12 turns the velocity and the spin at the same rate in a
magnetic field, and the angle between them stays fixed. For any other value

$$
\dot{R} = \frac{q}{2m}\left(F R + \left(\frac{g}{2} - 1\right) R\thinspace  I\mathbf{B}_0\right)
$$

where $I\mathbf{B}_0$ is the magnetic part of the field in the rest frame of the particle.
The spin then gains on the velocity at the frequency $\left(\frac{g}{2} - 1\right)\omega_c$
(slow particles). A difference is measured directly, not computed from two large numbers,
and that is the secret of the precision.

## Design

The program separates the field, the particle, the integrator and the measurement, each
behind a small trait, and chooses the time step by an error budget. Frequencies are
extracted from the simulated signal by fitting a phase, not by counting zeros. Results are
compared with the formulas above.

## At work: the measurement

`ch20_trap` finds the three frequencies and checks the sum rule. It then tilts the trap
slightly and shows that the sum rule survives, while the single frequencies move.
`ch20_g_minus_two` recovers a given $g$ from the beat between spin and orbit. The viewer
shows path and spin.

## Open questions

- The rotor equation with $g \ne 2$ agrees with the equation of Bargmann, Michel and
  Telegdi, also for a moving particle (tested on random fields). Show this comparison, or
  only state it?
- The ratio of the frequencies is about $10^3$ or more in real traps. The simulation needs
  either a mild ratio or an averaged description.
- What should the measured numbers of the real experiment be compared with? Cite the most
  recent published value when the chapter is written.
