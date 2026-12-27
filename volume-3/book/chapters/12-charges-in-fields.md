# Chapter 12 · Charges in Fields

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 10 and 11, and Volume 2, Chapters 2, 3
> and 17. *Library:* `spacetime`. *Programs:* `ch12_pusher`, `ch12_drift` (headless); viewer `charge`.

The force on a charge is $q(\mathbf{E} + \mathbf{v} \times \mathbf{B})$. The magnetic part
is always perpendicular to the motion, so it turns the velocity and never changes the speed.
In spacetime the electric part does the same thing: the velocity has length one, and all a
force can do to a vector of fixed length is turn it. An electromagnetic field, then, is a
rate of turning. That is what a bivector is for, and the equation of motion becomes the
equation of a rotor.

**In this chapter you will learn:**

- the Lorentz force as a contraction, and as a rotor equation;
- the exact motion in constant fields: circles, spirals, hyperbolas, drifts;
- the integrator that plasma physicists use, and why it is a rotor step;
- why it keeps its energy when better-looking methods do not;
- how the same rotor carries the spin of a particle with $g = 2$.

## The force as a rate of turning

$$
m \dot{v} = q\thinspace  F \cdot v
$$

with a dot for the derivative by proper time and $F \cdot v = \frac12(Fv - vF)$. Split by an
observer this contains the work done by $\mathbf{E}$ and the Lorentz force. Write
$v = R\gamma_0\widetilde{R}$, and it is enough to solve

$$
\dot{R} = \frac{q}{2m} F R
$$

For given $v$ this rotor equation says slightly more than the force law: it also turns the
axes. The text says so, since the choice matters in the last section.

## Constant fields, solved

$R(\tau) = e^{qF\tau/2m} R_0$, for any constant field. A magnetic field gives a circle, with
frequency $qB/m\gamma$ in the observer's time; an electric field the hyperbola of the
rocket. In crossed fields with $\lvert\mathbf{E}\rvert < \lvert\mathbf{B}\rvert$ the
observer who moves with $\mathbf{E} \times \mathbf{B} / \mathbf{B}^2$ sees only a magnetic
field, and the drift is explained before it is computed.

## The Boris step

Half a push by $\mathbf{E}$, a rotation by $\mathbf{B}$, half a push by $\mathbf{E}$. This
recipe of 1970 has run in nearly every plasma code since. In our terms it is a splitting:
the exponential of a sum replaced by a product of exponentials, like the free step of the
rigid body in Volume 2. The rotation is a rotor. It preserves the volume of phase space,
although it is not symplectic in general, and its energy error stays bounded in the cases
that matter most.

## At work: drifts and mirrors

`ch12_pusher` compares Runge–Kutta, Boris and the exponential of the whole bivector over ten
thousand turns: energy error, phase error, cost. `ch12_drift` moves a proton in the field of
a dipole, where it spirals, bounces between the poles and drifts around: the radiation belts
of the Earth. The viewer draws the path with the area of the magnetic field.

## A first look at spin

A particle's spin is carried by the same frame if its $g$-factor is exactly 2:
$s = R\gamma_3\widetilde{R}$. For other values an additional rotation appears in the rest
frame, and the difference is what experiments measure (Chapter 20).

## Open questions

- Boris's rotation usually uses a tangent instead of the exact angle. Compare both and state
  the difference in phase.
- Radiation of accelerated charges is left out. The text should say so, and at which
  energies it matters.
