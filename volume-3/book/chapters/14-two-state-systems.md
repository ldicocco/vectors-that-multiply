# Chapter 14 · Two-State Systems

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 13, and Volume 2, Chapter 2.
> *Library:* `spinor`. *Programs:* `ch14_rabi`, `ch14_echo` (headless); viewer `bloch`.

A hospital scanner turns the spins of hydrogen nuclei with radio waves and listens to them
turning back. An atomic clock counts the swings of an atom between two states. A quantum
computer nudges a circuit between two levels. The three machines share one equation, and in
our language it is an equation from mechanics: a frame that turns at a given rate.

**In this chapter you will learn:**

- why a spin in a magnetic field precesses like a top;
- how a weak field in step with the precession turns a spin over completely;
- why it helps to describe a rotation from a rotating frame;
- how an echo undoes a disorder that seems irreversible;
- why every two-state system, whatever it is made of, is a spin.

## The equation of a spin

With gyromagnetic ratio $\kappa$, the Pauli–Schrödinger equation for a spin in a field
$\mathbf{B}$ becomes

$$
\dot{\psi} = \tfrac12 \kappa\thinspace  I\mathbf{B}\thinspace  \psi, \qquad \text{and} \qquad
\dot{\mathbf{s}} = \kappa\thinspace  \mathbf{s} \times \mathbf{B}
$$

Planck's constant has dropped out. The first is the rotor equation of Volume 2, Chapter 2,
with the rate of turning $-\kappa I\mathbf{B}$; the second is the classical equation of a
magnetic top. For a constant field the spin circles the field at the Larmor frequency
$\omega_0 = \kappa\lvert\mathbf{B}\rvert$.

## Resonance

Add a small field that rotates along with the spin,
$\mathbf{B}_1(\cos\omega t\thinspace  \mathbf{e}_1 - \sin\omega t\thinspace  \mathbf{e}_2)$. From a frame that
rotates too, everything stands still, and the remaining constant field turns the spin.
Transforming the rotor takes two lines. The probability of finding the spin flipped is

$$
P(t) = \frac{\omega_1^2}{\Omega^2} \sin^2\frac{\Omega t}{2}, \qquad
\Omega^2 = (\omega_0 - \omega)^2 + \omega_1^2
$$

Isidor Rabi's formula. In step, even the weakest field flips the spin if one waits long
enough.

## Pulses

A pulse of the right length is a rotor of our choice: a quarter turn, a half turn. Sequences
of pulses are products of rotors. Real spins see slightly different fields and fan out, so
that the signal fades. A half turn in the middle reflects the fan, and the spins meet again:
Erwin Hahn's echo of 1950.

## Every two-state system

Two levels of an atom, two polarizations of light, two paths of a photon: two complex
amplitudes always give a $\psi$, and a $\psi$ always gives an arrow on a sphere, although it
need not point anywhere in real space. This is the Bloch sphere, and for light the Poincaré
sphere of Chapter 6.

## Two spins

Two spins need four complex amplitudes, not two arrows. States that cannot be written as a
pair of arrows are called entangled. The algebra can follow with products of algebras, and
Volume 4, Chapter 14 does that, but here the simple picture ends, and the text says so.

## At work: resonance and echo

`ch14_rabi` integrates the equation with rotor steps, compares with the formula, and prints
the resonance curve. `ch14_echo` runs a few hundred spins with random frequencies and shows
the signal fade and return.

## Open questions

- Most books write $\gamma$ for the gyromagnetic ratio. This volume uses $\kappa$ (Appendix
  A); say so at first use.
- Relaxation (the times $T_1$ and $T_2$) goes beyond rotors. Mention it, and simulate $T_2$
  only as a spread of frequencies.
