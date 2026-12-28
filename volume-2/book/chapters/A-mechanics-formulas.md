# Appendix A · Mechanics Formulas

The formulas of this volume in one place, with the conventions they depend on.

## Conventions

- Rotors act as $\mathbf{x}' = R\thinspace \mathbf{x}\thinspace \widetilde{R}$, with $R = e^{-\theta B/2}$.
- $A \cdot B = -\langle AB \rangle$ is the positive product of two bivectors
  (`Bivector3::inner`).
- $A \times B = \frac12(AB - BA)$ is the commutator product of two bivectors, *minus* the
  plane of the cross product of their normals.
- Vectors and bivectors with the index $B$, and $M$ and $\Omega$ without an index, are given
  in the body's directions. $L$ is the angular momentum in space where it stands beside $M$,
  and the Lagrangian elsewhere.

## Rotating frames

| Quantity | Formula | Chapter |
|---|---|---|
| rate in space | $\dot R = -\frac12\Omega_S R$ | 2 |
| rate in the body | $\dot R = -\frac12 R\thinspace \Omega$ | 2, 11 |
| relation of the two | $\Omega_S = R\thinspace \Omega\thinspace \widetilde{R}$ | 2 |
| velocity of a body's point | $\dot{\mathbf{x}} = \mathbf{x} \rfloor \Omega_S$ | 2 |

## Particles

| Quantity | Formula | Chapter |
|---|---|---|
| angular momentum | $\mathbf{x} \wedge \mathbf{p}$ | 4 |
| torque | $\mathbf{x} \wedge \mathbf{F}$ | 4 |
| their relation | $\frac{d}{dt}(\mathbf{x} \wedge \mathbf{p}) = \mathbf{x} \wedge \mathbf{F}$ | 4 |

## Orbits

| Quantity | Formula | Chapter |
|---|---|---|
| sweep, conserved | $h = \mathbf{x}\wedge\dot{\mathbf{x}}$ | 5 |
| eccentricity vector, conserved | $\mathbf{e} = h\thinspace \dot{\mathbf{x}}/k - \hat{\mathbf{x}}$ | 5 |
| orbit | $r + \mathbf{e}\cdot\mathbf{x} = \lVert h\rVert^2/k$ | 5 |
| energy and half axis | $a = -k/(2E)$ | 5 |
| square root of an orbit | $\mathbf{x} = U\thinspace \mathbf{e}_1\widetilde{U}$, $dt = r\thinspace ds$, $U'' = \frac12E\thinspace U$ | 6 |

Here $k$ is the constant in the acceleration $-k\thinspace \hat{\mathbf{x}}/r^2$, and $E$ is the
energy per mass.

## Rigid bodies

| Quantity | Formula | Chapter |
|---|---|---|
| angular momentum | $M = \mathcal{I}(\Omega)$ | 7 |
| kinetic energy | $T = \frac12\thinspace \Omega \cdot \mathcal{I}(\Omega)$ | 7, 11 |
| in space | $L = R\thinspace M\thinspace \widetilde{R}$ | 7 |
| equation of motion | $\dot M = \Omega \times M + N$ | 7, 11 |
| torque of the weight | $N = \mathbf{r} \wedge \mathbf{F}$, $\mathbf{F} = -mg\thinspace \widetilde{R}\thinspace \mathbf{e}_3 R$ | 11 |
| satellite on a circular orbit | $N = 3n^2\enspace \mathcal{I}(H)\times H$, with the horizon $H$ | 20 |

Without a torque, in components:

$$
I_1\dot\Omega_1 = (I_2 - I_3)\thinspace \Omega_2\Omega_3, \qquad I_2\dot\Omega_2 = (I_3 - I_1)\thinspace \Omega_3\Omega_1, \qquad I_3\dot\Omega_3 = (I_1 - I_2)\thinspace \Omega_1\Omega_2
$$

## Screws

These are formulas of the algebra $\mathcal{G}(3,0,1)$, with $P\vee F$ for the line through
a point $P$ in the direction $F$.

| Quantity | Formula | Chapter |
|---|---|---|
| velocity of a body | $V = \Omega + \mathbf{e}_0\wedge\mathbf{v}$, $\dot M = -\frac12\thinspace V M$ | 8 |
| force on a line | $W = P\vee F$ | 8 |
| equation of motion, in space | $\dot P = W$ | 8 |
| equation of motion, in the body | $\dot P_B = V_B\times P_B + W_B$ | 8 |
| power, energy | $V\vee W$, $\frac12\thinspace V\vee P$ | 8 |

In this table $M$ is the motor of the body, $\Omega$ is the rate in space, and $P$ in the
last three lines is the momentum.

## Lagrange

| Quantity | Formula | Chapter |
|---|---|---|
| action | $S = \int L\thinspace dt$, $L = T - V$ | 9 |
| Euler–Lagrange equation | $\frac{d}{dt}\frac{\partial L}{\partial \dot q} = \frac{\partial L}{\partial q}$ | 9 |
| variation of a rotor | $R \to R\thinspace e^{-\varepsilon\eta/2}$ | 11 |
| variation of the rate | $\delta\Omega = \dot\eta + \eta \times \Omega$ | 11 |
| move the commutator | $(A \times B) \cdot C = A \cdot (B \times C)$ | 11 |
| derivative by a multivector | $df = \langle dX\thinspace \partial_X f \rangle$ | 10 |
| energy | $\dot q\thinspace \frac{\partial L}{\partial\dot q} - L$, constant if $L$ does not contain $t$ | 12 |
| momentum of a rotor | $\frac{\partial L}{\partial \dot R} = 2\thinspace M\widetilde{R}$ | 10 |

## Hamilton

| Quantity | One degree of freedom (Chapter 15) | Many (Chapter 16) |
|---|---|---|
| state | $\mathbf{x} = q\thinspace \mathbf{e}_1 + p\thinspace \mathbf{e}_2$ | $\mathbf{x} = \sum_i (q_i\mathbf{a}_i + p_i\mathbf{b}_i)$ |
| structure | $I = \mathbf{e} _{12}$ | $J = \sum_i \mathbf{a}_i \wedge \mathbf{b}_i$ |
| equation of motion | $\dot{\mathbf{x}} = I\thinspace \nabla H$ | $\dot{\mathbf{x}} = -\nabla H \rfloor J$ |
| Poisson bracket | $\lbrace f, g \rbrace\thinspace I = \nabla f \wedge \nabla g$ | $\lbrace f, g \rbrace = -(\nabla f \wedge \nabla g) \rfloor J$ |
| change of a quantity | $\dot f = \lbrace f, H \rbrace$ | the same |

For a rigid body, the state is $M$, and the bracket is
$\lbrace f, g\rbrace(M) = M\cdot(\nabla f\times\nabla g)$. The size of $M$ has the bracket
zero with everything (Chapter 18).

## One step of a simulation

| Method | What it does to the area of phase space |
|---|---|
| Euler | factor $1 + h^2 H _{qq}H _{pp}$ per step, if $H = T(p) + V(q)$ |
| Runge–Kutta 4 | not preserved, but the error is small |
| symplectic Euler, leapfrog, fourth-order step | preserved exactly |

Appendix B compares the methods in detail.

## Books on mechanics

**Herbert Goldstein, *Classical Mechanics*.** The standard textbook for physicists, with
Euler angles and all. A good place to compare every formula of this volume with its usual
form.

**L. D. Landau and E. M. Lifshitz, *Mechanics*.** Begins with least action on the first
pages, and is as short as a book can be.

**V. I. Arnold, *Mathematical Methods of Classical Mechanics*.** Phase space, areas and
their geometry, by one of the people who shaped the field. For readers with university
mathematics.

**Gerald Jay Sussman and Jack Wisdom, *Structure and Interpretation of Classical
Mechanics*.** Mechanics with programs, in the language Scheme, with derivatives computed
automatically. The closest relative of this volume in spirit.

**David Hestenes, *New Foundations for Classical Mechanics*.** Mechanics with geometric
algebra. Mind the convention for rotors (Volume 1, Appendix C).

**Ernst Hairer, Christian Lubich and Gerhard Wanner, *Geometric Numerical Integration*.**
Everything about methods that preserve areas, energies and symmetries.
