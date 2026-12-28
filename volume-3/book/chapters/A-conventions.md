# Appendix A · Units and Sign Conventions

Physics books agree about physics and disagree about signs. This appendix fixes the
conventions of this volume, gives the reasons where there are any, and shows how to
translate to and from other books. When a formula here differs from one you know, look here
first.

## Units

Chapters 1 to 7 use Heaviside–Lorentz units with $c = 1$: no $\varepsilon_0$, no $\mu_0$,
and the factor $4\pi$ appears where a sphere does. Chapters 8 to 20 keep them. From Chapter 13 on, $\hbar = 1$ as well, except in the few formulas that show it.

With $c = 1$ a time and a length have the same unit. You may read "one second" as the
distance light covers in it, 299 792 458 meters, or "one meter" as the time light needs for
it, about 3.3 nanoseconds. Mass, energy and momentum share a unit too; the electron's mass
is 0.511 MeV. With $\hbar = 1$ a length is an inverse energy, and $\hbar c \approx 197.3$
MeV fm is the number that converts.

### Restoring the constants

To get back to SI units, insert powers of $c$ until the units match; there is only one way
to do it. For example, $E^2 - \mathbf{p}^2 = m^2$ becomes
$E^2 - \mathbf{p}^2 c^2 = m^2 c^4$. For electromagnetism, first replace $q$ by
$q/\sqrt{\varepsilon_0}$ (and $\rho$ and $\mathbf{J}$ in the same way), $\mathbf{E}$ by
$\sqrt{\varepsilon_0}\thinspace \mathbf{E}$, and $\mathbf{B}$ by $\mathbf{B}/\sqrt{\mu_0}$. Then
insert the powers of $c$. The next tables show the results.

### Maxwell's equations in three systems

| | Heaviside–Lorentz, $c = 1$ | SI | Gaussian |
|---|---|---|---|
| Gauss | $\nabla\cdot\mathbf{E} = \rho$ | $\nabla\cdot\mathbf{E} = \rho/\varepsilon_0$ | $\nabla\cdot\mathbf{E} = 4\pi\rho$ |
| Ampère–Maxwell | $\nabla\times\mathbf{B} = \mathbf{J} + \partial_t\mathbf{E}$ | $\nabla\times\mathbf{B} = \mu_0\mathbf{J} + \mu_0\varepsilon_0\thinspace \partial_t\mathbf{E}$ | $\nabla\times\mathbf{B} = \frac{4\pi}{c}\mathbf{J} + \frac1c\partial_t\mathbf{E}$ |
| Faraday | $\nabla\times\mathbf{E} = -\partial_t\mathbf{B}$ | $\nabla\times\mathbf{E} = -\partial_t\mathbf{B}$ | $\nabla\times\mathbf{E} = -\frac1c\partial_t\mathbf{B}$ |
| no magnetic charge | $\nabla\cdot\mathbf{B} = 0$ | $\nabla\cdot\mathbf{B} = 0$ | $\nabla\cdot\mathbf{B} = 0$ |
| force on a charge | $q(\mathbf{E} + \mathbf{v}\times\mathbf{B})$ | $q(\mathbf{E} + \mathbf{v}\times\mathbf{B})$ | $q(\mathbf{E} + \frac1c\mathbf{v}\times\mathbf{B})$ |

The single equation in the algebra of space, with all constants:

| System | Field | Equation |
|---|---|---|
| Heaviside–Lorentz, $c = 1$ | $F = \mathbf{E} + I\mathbf{B}$ | $(\partial_t + \nabla)F = \rho - \mathbf{J}$ |
| SI | $F = \mathbf{E} + Ic\mathbf{B}$ | $(\frac1c\partial_t + \nabla)F = \rho/\varepsilon_0 - \mu_0 c\thinspace \mathbf{J}$ |
| Gaussian | $F = \mathbf{E} + I\mathbf{B}$ | $(\frac1c\partial_t + \nabla)F = 4\pi(\rho - \frac1c\mathbf{J})$ |

### Quantities that change with the system

| | Heaviside–Lorentz, $c = 1$ | SI | Gaussian |
|---|---|---|---|
| field of a charge | $q / 4\pi r^2$ | $q / 4\pi\varepsilon_0 r^2$ | $q / r^2$ |
| energy density | $\frac12(\mathbf{E}^2 + \mathbf{B}^2)$ | $\frac12(\varepsilon_0\mathbf{E}^2 + \mathbf{B}^2/\mu_0)$ | $\frac{1}{8\pi}(\mathbf{E}^2 + \mathbf{B}^2)$ |
| energy flow | $\mathbf{E}\times\mathbf{B}$ | $\mathbf{E}\times\mathbf{B}/\mu_0$ | $\frac{c}{4\pi}\mathbf{E}\times\mathbf{B}$ |
| cyclotron frequency | $qB/m$ | $qB/m$ | $qB/mc$ |
| fine-structure constant | $e^2/4\pi\hbar$ | $e^2/4\pi\varepsilon_0\hbar c$ | $e^2/\hbar c$ |

A field of 1 tesla corresponds to $cB \approx 3 \times 10^8$ volts per meter. That is why, for fast electrons, the forces of ordinary magnets are so much stronger than those of ordinary voltages. One tesla is $10^4$ gauss.

## The signature of spacetime

This volume uses $(+,-,-,-)$: $\gamma_0^2 = 1$, and the three space vectors square to $-1$.
The usual alternative is $(-,+,+,+)$. No experiment can tell them apart, but the formulas
differ:

| | $(+,-,-,-)$, this volume | $(-,+,+,+)$ |
|---|---|---|
| squared interval | $t^2 - \mathbf{x}^2$ | $\mathbf{x}^2 - t^2$ |
| velocity | $v^2 = 1$ | $v^2 = -1$ |
| momentum | $p^2 = m^2$ | $p^2 = -m^2$ |
| $F _{\mu\nu}F^{\mu\nu}$ | $2(\mathbf{B}^2 - \mathbf{E}^2)$ | $2(\mathbf{B}^2 - \mathbf{E}^2)$ |

Two reasons speak for our choice in geometric algebra. An observer's space vectors,
$\gamma_k\gamma_0$, square to $+1$ as they should in both signatures, but only with
$(+,-,-,-)$ does the momentum square to $m^2$ without a sign, which suits the Dirac
equation. And it is the convention of most of the geometric algebra literature.

As algebras, $\mathcal{G}(1,3,0)$ and $\mathcal{G}(3,1,0)$ are *not* the same: no renaming
of vectors turns one into the other. Their even parts are the same, however, and rotors and
fields live there. That is why most formulas of Chapters 9, 11 and 12 look alike in both.

### Which books use what

| Book | Signature | Units |
|---|---|---|
| Hestenes, *Space-Time Algebra* | $(+,-,-,-)$ | |
| Doran and Lasenby, *Geometric Algebra for Physicists* | $(+,-,-,-)$ | natural |
| Griffiths, *Introduction to Electrodynamics* | $(-,+,+,+)$ | SI |
| Jackson, *Classical Electrodynamics*, 3rd edition | $(+,-,-,-)$ | SI, then Gaussian |
| Landau and Lifshitz, *The Classical Theory of Fields* | $(+,-,-,-)$ | Gaussian |
| Misner, Thorne and Wheeler, *Gravitation* | $(-,+,+,+)$ | Gaussian, $c = G = 1$ |
| Peskin and Schroeder, *An Introduction to Quantum Field Theory* | $(+,-,-,-)$ | Heaviside–Lorentz, $c = \hbar = 1$ |
| Weinberg, *The Quantum Theory of Fields* | $(-,+,+,+)$ | Heaviside–Lorentz, $c = \hbar = 1$ |

Editions differ, and so do single chapters. The first pages of a book, or its inside cover,
are the authority.

## Orientation and rotors

These are the conventions of Volume 1, repeated because sign errors hide here.

| Object | Convention |
|---|---|
| unit volume of space | $I = \mathbf{e}_1\mathbf{e}_2\mathbf{e}_3$, right-handed |
| unit volume of spacetime | $I = \gamma_0\gamma_1\gamma_2\gamma_3 = \mathbf{e}_1\mathbf{e}_2\mathbf{e}_3$ with $\mathbf{e}_k = \gamma_k\gamma_0$ |
| cross product | $\mathbf{a}\times\mathbf{b} = -I(\mathbf{a}\wedge\mathbf{b})$ |
| rotation by $\theta$ from $\mathbf{e}_1$ toward $\mathbf{e}_2$ | $R = e^{-\theta\mathbf{e} _{12}/2}$, acting as $R\thinspace \mathbf{x}\thinspace \widetilde{R}$ |
| boost to velocity $\tanh\alpha$ along $\mathbf{e}_1$ | $L = e^{\alpha\mathbf{e}_1/2}$, with $v = L\gamma_0\widetilde{L}$ |
| what a moving observer measures | $F' = \widetilde{L} F L$ |
| magnetic field as an area | $I\mathbf{B}$, so $\mathbf{B} = B\mathbf{e}_3$ is the area $B\thinspace \mathbf{e} _{12}$ |

**Rates of turning.** In space, a frame turns with the bivector $\Omega$ according to
$\dot{R} = -\frac12\Omega R$, and $\Omega = \omega\thinspace \mathbf{e} _{12}$ turns $\mathbf{e}_1$
toward $\mathbf{e}_2$. In spacetime this volume writes $\dot{L} = \frac12\Omega L$ and
$\dot{v} = \Omega\cdot v$, because then the field itself is the rate:
$\Omega = \frac{q}{m}F$. The two $\Omega$ differ in sign. As a check: a positive charge in
the field $\mathbf{B} = B\mathbf{e}_3$ circles clockwise, from $\mathbf{e}_2$ toward
$\mathbf{e}_1$, when seen from the tip of $\mathbf{B}$.

## Potentials and charges

The potential is $A = \phi\gamma_0 + A^k\gamma_k$, the current
$J = \rho\gamma_0 + J^k\gamma_k$, and

$$
F = \nabla\wedge A, \qquad \mathbf{E} = -\vec\nabla\phi - \frac{\partial\mathbf{A}}{\partial t}, \qquad \mathbf{B} = \vec\nabla\times\mathbf{A}
$$

with an arrow on the derivative of space from Chapter 8 on, where the plain $\nabla$ belongs
to spacetime. In the Dirac equation the charge of the particle is $e$, *including its sign*:
for an electron, $e < 0$. Many books write $e > 0$ for the elementary charge, and then the
sign in front of $A$ changes.

A change of gauge is $A \to A - \frac1e\nabla\alpha$ together with
$\psi \to \psi\thinspace e^{\alpha I\sigma_3}$.

## Spinors

A column of two complex numbers corresponds to an even element of the algebra of space by

$$
\begin{pmatrix} a_0 + i a_3 \cr  -a_2 + i a_1 \end{pmatrix}
\quad\longleftrightarrow\quad
\psi = a_0 + a_1 I\mathbf{e}_1 + a_2 I\mathbf{e}_2 + a_3 I\mathbf{e}_3
$$

with the Pauli matrices in their usual form. "Spin up along $\mathbf{e}_3$" is $\psi = 1$,
and the unit imaginary is the bivector $I\mathbf{e}_3 = \mathbf{e} _{12}$ multiplied from the
right. For the Dirac equation the bivector is $I\sigma_3 = \gamma_2\gamma_1$, and Appendix B
gives the map to columns.

The spin vector $\mathbf{s} = \psi\thinspace \mathbf{e}_3\thinspace \widetilde\psi$ has length 1 for
normalized states. The angular momentum is $\frac{\hbar}{2}\mathbf{s}$.

A particle with charge $q$ and factor $g$ has the gyromagnetic ratio $\kappa = gq/2m$, and
its spin precesses at the angular velocity $-\kappa\mathbf{B}$. Most books call this ratio
$\gamma$; this volume does not, since that letter has two other jobs already.

## One letter, several meanings

| Symbol | Meanings in this volume |
|---|---|
| $\gamma _\mu$ with a lower index | basis vector of spacetime |
| $\gamma^\mu$ with an upper index | reciprocal basis vector: $\gamma^0 = \gamma_0$, $\gamma^k = -\gamma_k$ |
| $\gamma$ without an index | Lorentz factor, $\gamma = 1/\sqrt{1 - \mathbf{v}^2} = \cosh\alpha$ |
| $E$ | energy; the electric field is always the bold $\mathbf{E}$ |
| $L$ | rotor of a boost or of a moving frame; in Chapter 16 also the Lagrangian of a string, whose density is $\mathcal{L}$ |
| $T(a)$ | the flow of energy and momentum, a linear map of the vector $a$ |
| $a$ | a vector; in Chapter 16 the distance of two beads, in Chapter 20 the anomaly $(g-2)/2$ |
| $\alpha$ | rapidity; in Chapters 17 and 19 a phase; in Chapter 20 the fine-structure constant |
| $\Omega$ | rate of turning, with the two signs explained above |
| $\sigma_k$ | the relative vector $\gamma_k\gamma_0$, where $\mathbf{e}_k$ could be misread; $\hat\sigma_k$ with a hat is the Pauli matrix |
| $\rho$ | charge density; in Chapters 13 and 15 also the density of a spinor |
| $\nabla$ | derivative in space (Chapters 1 to 7), in spacetime (Chapters 8 to 20) |

## A test for any convention

When you translate a formula from another book, try it on three cases with a known answer: a
charge at rest and its field, a charge that circles in a magnetic field, and a light wave
moving along $\mathbf{e}_3$. Most sign errors do not survive all three. In code each of them is a unit test of three lines.
