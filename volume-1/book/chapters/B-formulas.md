# Appendix B · Formulas

The results of the volume on a few pages. Bold small letters are vectors, $B$ and $C$ are
bivectors, $R$ is a rotor, $V$ a versor, $F$ a linear map, $M$ and $N$ are any multivectors.

## The product

| Formula | Chapter |
|---|---|
| $\mathbf{a}\mathbf{a} = \lvert\mathbf{a}\rvert^2$ | 1 |
| $\mathbf{a}\mathbf{b} = \mathbf{a} \cdot \mathbf{b} + \mathbf{a} \wedge \mathbf{b}$ | 4 |
| $\mathbf{a} \cdot \mathbf{b} = \frac12(\mathbf{a}\mathbf{b} + \mathbf{b}\mathbf{a})$ | 4 |
| $\mathbf{a} \wedge \mathbf{b} = \frac12(\mathbf{a}\mathbf{b} - \mathbf{b}\mathbf{a})$ | 4 |
| $\mathbf{b}^{-1} = \mathbf{b}/\lvert\mathbf{b}\rvert^2$ | 1 |
| $(\mathbf{a} \cdot \mathbf{b})^2 + \lvert\mathbf{a} \wedge \mathbf{b}\rvert^2 = \lvert\mathbf{a}\rvert^2\lvert\mathbf{b}\rvert^2$ | 4 |
| $\mathbf{a}\mathbf{b} = \mathbf{b}\mathbf{a}$ if parallel, $\mathbf{a}\mathbf{b} = -\mathbf{b}\mathbf{a}$ if perpendicular | 1, 4 |

## Splitting

| Formula | Meaning | Chapter |
|---|---|---|
| $(\mathbf{a} \cdot \mathbf{b})\thinspace \mathbf{b}^{-1}$ | part of $\mathbf{a}$ along $\mathbf{b}$ | 4 |
| $(\mathbf{a} \wedge \mathbf{b})\thinspace \mathbf{b}^{-1}$ | part of $\mathbf{a}$ across $\mathbf{b}$ | 4 |
| $(\mathbf{a} \rfloor B)\thinspace B^{-1}$ | part of $\mathbf{a}$ in the plane $B$ | 7 |
| $(\mathbf{a} \wedge B)\thinspace B^{-1}$ | part of $\mathbf{a}$ across the plane $B$ | 7 |

## Areas and volumes

| Formula | Meaning | Chapter |
|---|---|---|
| $\mathbf{a} \wedge \mathbf{b} = (a_1 b_2 - a_2 b_1)\thinspace \mathbf{e} _{12}$ | in the plane | 3 |
| $\frac12\sum_i \mathbf{p}_i \wedge \mathbf{p} _{i+1}$ | area of a polygon | 3 |
| $\mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c} = \det(\mathbf{a}, \mathbf{b}, \mathbf{c})\thinspace I$ | in space | 7, 13 |
| $\mathbf{a} \times \mathbf{b} = -I\thinspace (\mathbf{a} \wedge \mathbf{b})$ | cross product | 7 |
| $\mathbf{a} \wedge \mathbf{b} = I\thinspace (\mathbf{a} \times \mathbf{b})$ | the same, solved for the area | 7 |

## The unit element of the highest grade

| | Plane, $I = \mathbf{e} _{12}$ | Space, $I = \mathbf{e} _{123}$ |
|---|---|---|
| Square | $-1$ | $-1$ |
| With vectors | anticommutes | commutes |
| $\mathbf{a}I$ | $\mathbf{a}$ turned by $+90°$ | the plane perpendicular to $\mathbf{a}$ |

## Motions

| Formula | Meaning | Chapter |
|---|---|---|
| $\mathbf{a}' = -\mathbf{n}\thinspace \mathbf{a}\thinspace \mathbf{n}^{-1}$ | mirror with normal $\mathbf{n}$ | 6 |
| $B' = \mathbf{n}\thinspace B\thinspace \mathbf{n}^{-1}$ | the same for a bivector | 7 |
| $R = \mathbf{n}\mathbf{m}$ | first mirror $\mathbf{m}$, then $\mathbf{n}$ (unit vectors) | 6 |
| $R = \cos\frac\theta2 - B\sin\frac\theta2 = e^{-\theta B/2}$ | rotation by $\theta$ in the unit plane $B$ | 6, 8 |
| $M' = R\thinspace M\thinspace \widetilde{R}$ | rotating anything | 8 |
| $R_2 R_1$ | first $R_1$, then $R_2$ | 6, 8 |
| $R = (1 + \mathbf{b}\mathbf{a})/\lvert 1 + \mathbf{b}\mathbf{a}\rvert$ | shortest rotation from $\mathbf{a}$ to $\mathbf{b}$ (unit vectors) | 8 |
| $R = \left(1 + \sum_k \mathbf{f}_k\mathbf{e}_k\right)/\lvert\dots\rvert$ | rotation that takes $\mathbf{e}_k$ to $\mathbf{f}_k$, except half turns | 8 |
| $\mathbf{x}' \approx \mathbf{x} + \mathbf{x} \rfloor \Theta$ | small rotation by the bivector $\Theta$ | 8 |
| $\mathbf{x}(t) = \mathbf{x}_0\thinspace e^{I\omega t}$, $\dot{\mathbf{x}} = \mathbf{x}\thinspace \omega I$, $\ddot{\mathbf{x}} = -\omega^2\mathbf{x}$ | circular motion in the plane | 5 |

## Exponentials

| If | then |
|---|---|
| $u^2 = -1$ | $e^{\varphi u} = \cos\varphi + u\sin\varphi$ |
| $u^2 = 0$ | $e^{\varphi u} = 1 + \varphi u$ |
| $u^2 = 1$ | $e^{\varphi u} = \cosh\varphi + u\sinh\varphi$ |
| $AB = BA$ | $e^A e^B = e^{A + B}$ |

## Grades and signs

For a blade of grade $k$ (Chapters 10 and 13):

| $k$ | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| reverse $\widetilde{M}$ | $+$ | $+$ | $-$ | $-$ | $+$ | $+$ |
| involution $\widehat{M}$ | $+$ | $-$ | $+$ | $-$ | $+$ | $-$ |

$$
\widetilde{(MN)} = \widetilde{N}\thinspace \widetilde{M}, \qquad \widehat{(MN)} = \widehat{M}\thinspace \widehat{N}
$$

Two basis blades of grades $r$ and $s$ with $m$ common factors have a product of grade
$r + s - 2m$, and

$$
AB = (-1)^{rs - m}\thinspace BA
$$

## Products as parts of the product

| Product | Keeps grade | For a vector $\mathbf{a}$ |
|---|---|---|
| $M \wedge N$ | $s + r$ | $\mathbf{a} \wedge M = \frac12(\mathbf{a}M + \widehat{M}\mathbf{a})$ |
| $M \rfloor N$ | $s - r$ | $\mathbf{a} \rfloor M = \frac12(\mathbf{a}M - \widehat{M}\mathbf{a})$ |
| $\langle MN \rangle$ | 0 | $\langle\mathbf{a}\mathbf{b}\rangle = \mathbf{a} \cdot \mathbf{b}$ |
| $B \times C = \frac12(BC - CB)$ | 2 | for bivectors only |

## Identities

$$
(M \wedge N) \rfloor K = M \rfloor (N \rfloor K)
$$

$$
\mathbf{a} \rfloor (\mathbf{b} \wedge \mathbf{c}) = (\mathbf{a} \cdot \mathbf{b})\thinspace \mathbf{c} - (\mathbf{a} \cdot \mathbf{c})\thinspace \mathbf{b}
$$

$$
\langle MN \rangle = \langle NM \rangle, \qquad \langle MNK \rangle = \langle KMN \rangle
$$

## Subspaces

$A$ and $B$ are blades of any grade (Chapter 14).

| Formula | Meaning |
|---|---|
| $\mathbf{x} \wedge A = 0$ | $\mathbf{x}$ lies in $A$ |
| $\mathbf{x} \rfloor A = 0$ | $\mathbf{x}$ is perpendicular to $A$ |
| $A^\ast = A\thinspace I^{-1}$ | everything perpendicular to $A$, if $I^2 \ne 0$ |
| $A \wedge \overline{A} = I$ | the complement $\overline{A}$ of a basis blade, in every algebra |
| $(A \wedge B)^\ast = A \rfloor B^\ast$, $(A \rfloor B)^\ast = A \wedge B^\ast$ | duality exchanges the products |
| $A \vee B = B^\ast \rfloor A$ | the common part, if $A$ and $B$ together span the space |
| $(A \rfloor B) \rfloor B^{-1}$ | the part of $A$ inside $B$ |
| $B^{-1} = \widetilde{B}/(B\widetilde{B})$ | inverse of a blade or a versor |
| $\mathbf{b}_1 = (\mathbf{a}_2 \wedge \mathbf{a}_3)(\mathbf{a}_1 \wedge \mathbf{a}_2 \wedge \mathbf{a}_3)^{-1}$ | reciprocal frame |
| $x = \dfrac{\mathbf{d} \wedge \mathbf{b} \wedge \mathbf{c}}{\mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c}}$ | solves $x\thinspace \mathbf{a} + y\thinspace \mathbf{b} + z\thinspace \mathbf{c} = \mathbf{d}$ |

## Linear maps

From Chapter 15:

| Formula | Meaning |
|---|---|
| $F(M \wedge N) = F(M) \wedge F(N)$ | the extension to all blades |
| $F(I) = \det(F)\thinspace I$ | determinant |
| $\det(FG) = \det(F)\det(G)$ | determinants multiply |
| $\mathbf{a} \cdot F(\mathbf{b}) = \overline{F}(\mathbf{a}) \cdot \mathbf{b}$ | adjoint |
| $F^{-1}(M) = \overline{F}(M^\ast)\thinspace I/\det F$ | inverse |
| $F(B)^\ast$ | normal of the image of the plane $B$ |
| $\tan 2\theta = \dfrac{2\thinspace \mathbf{a} \cdot F(\mathbf{b})}{\mathbf{a} \cdot F(\mathbf{a}) - \mathbf{b} \cdot F(\mathbf{b})}$ | the turn of Jacobi's method, for a symmetric map |

## Versors

$V = \mathbf{n}_k \cdots \mathbf{n}_1$ is a product of $k$ vectors (Chapter 16).

| Formula | Meaning |
|---|---|
| $M' = V M V^{-1}$ for even $k$, $V\widehat{M}V^{-1}$ for odd $k$ | the motion |
| $V = e^{-\Theta/2}$ | generated by the bivector $\Theta$ |
| $\Theta^2 < 0$, $\Theta^2 = 0$, $\Theta^2 > 0$ | rotation, translation, boost |
| $e^{M} = (e^{M/2})^2$ | how the library computes large exponentials |

## Points, lines and motions

In the projective algebras (Chapters 17 and 18), $\mathbf{e}_0^2 = 0$. Cross with $\wedge$,
join with $\vee$. $I$ is the unit volume of the algebra, with $I^2 = 0$.

| Plane, `Pga2` | Space, `Pga3` | Meaning |
|---|---|---|
| $a\thinspace \mathbf{e}_1 + b\thinspace \mathbf{e}_2 + c\thinspace \mathbf{e}_0$ | | the line $ax + by + c = 0$ |
| | $a\thinspace \mathbf{e}_1 + b\thinspace \mathbf{e}_2 + c\thinspace \mathbf{e}_3 + d\thinspace \mathbf{e}_0$ | the plane $ax + by + cz + d = 0$ |
| $\mathbf{e} _{12} + x\thinspace \mathbf{e} _{20} + y\thinspace \mathbf{e} _{01}$ | $\mathbf{e} _{123} + x\thinspace \mathbf{e} _{032} + y\thinspace \mathbf{e} _{013} + z\thinspace \mathbf{e} _{021}$ | a point |
| $\ell_1 \wedge \ell_2$ | $\pi_1 \wedge \pi_2 \wedge \pi_3$ | the common point |
| | $\pi_1 \wedge \pi_2$ | the common line |
| $P \vee Q$ | $P \vee Q$ | the line through two points; its size is the distance |
| | $P \vee Q \vee R$ | the plane through three points |
| $\ell \vee P$ | $\pi \vee P$ | distance, for elements of size 1 |
| $e^{-\theta P/2}$ | $e^{-\theta L/2}$ | rotation around a point or a line |
| $1 - \frac12\thinspace \mathbf{e}_0\thinspace \mathbf{t}$ | $1 - \frac12\thinspace \mathbf{e}_0\thinspace \mathbf{t}$ | translation by $\mathbf{t}$ |
| | $e^{-(\theta - dI)L/2}$ | screw: turn by $\theta$, slide by $d$ |

## Spheres

In the conformal algebra (Chapter 19), with
$\mathbf{n}_o = \frac12(\mathbf{e}_5 - \mathbf{e}_4)$ and
$\mathbf{n} _\infty = \mathbf{e}_4 + \mathbf{e}_5$:

| Formula | Meaning |
|---|---|
| $X = \mathbf{n}_o + \mathbf{x} + \frac12\mathbf{x}^2\thinspace \mathbf{n} _\infty$ | a point, $X^2 = 0$ |
| $X \cdot Y = -\frac12\lvert\mathbf{x} - \mathbf{y}\rvert^2$ | distance |
| $S = C - \frac12 r^2\thinspace \mathbf{n} _\infty$ | a sphere, $S^2 = r^2$ |
| $X \cdot S = \frac12(r^2 - \lvert\mathbf{x} - \mathbf{c}\rvert^2)$ | positive inside |
| $\mathbf{n} + d\thinspace \mathbf{n} _\infty$ | the plane $\mathbf{n} \cdot \mathbf{x} = d$ |
| $S_1 \cdot S_2 = r_1 r_2 \cos\varphi$ | the angle between two spheres |
| $S_1 \wedge S_2$, $S_1 \wedge S_2 \wedge S_3$ | circle, pair of points; not real if the square is positive |
| $1 - \frac12\thinspace \mathbf{t}\thinspace \mathbf{n} _\infty$ | translation |
| $e^{-\frac12\ln(s)\thinspace \mathbf{n} _\infty \wedge \mathbf{n}_o}$ | scaling by $s$ |
| the versor $S$ | inversion, $\mathbf{x} \mapsto r^2\mathbf{x}/\mathbf{x}^2$ around the origin |

## Derivatives

| Formula | Meaning | Chapter |
|---|---|---|
| $f(x + \varepsilon) = f(x) + f'(x)\thinspace \varepsilon$ | dual numbers, $\varepsilon^2 = 0$ | 20 |
| $K = \mathbf{v} \wedge \mathbf{a}/\lvert\mathbf{v}\rvert^3$ | curvature | 21 |
| $\Omega = \kappa\thinspace \mathbf{T} \wedge \mathbf{N} + \tau\thinspace \mathbf{N} \wedge \mathbf{B}$ | turning of the frame of Frenet and Serret, per meter | 21 |
| $\mathbf{u} \cdot \nabla f$ | slope of $f$ in the direction $\mathbf{u}$ | 21 |
| $\nabla F = \nabla \cdot F + \nabla \wedge F$ | divergence and rotation | 21 |
| $\nabla\thinspace \mathbf{x} = 3$, $\nabla(\mathbf{x} \rfloor \Omega) = 2\Omega$ | in space | 21 |

## Physics

| Formula | Meaning | Chapter |
|---|---|---|
| $\mathbf{F} \cdot \mathbf{d}$ | work | 2 |
| $\mathbf{x} \wedge \mathbf{p}$ | angular momentum | 3, 7 |
| $\mathbf{x} \wedge \mathbf{F}$ | torque | 7 |
| $\dot{\mathbf{x}} = \mathbf{x} \rfloor \Omega$ | velocity of a point of a turning body | 8 |
| $\mathbf{F} = -q\thinspace \mathbf{v} \rfloor B$ | force of the magnetic field $B$, a bivector | 7 |
| $Z = R + I\left(\omega L - \frac{1}{\omega C}\right)$ | impedance of a series circuit | 5 |
| $S(\mathbf{a}) = \sum_k m_k(\mathbf{a} \cdot \mathbf{x}_k)\mathbf{x}_k$ | spread of the mass of a body | 15 |
| $\mathcal{I}(\mathbf{a} \wedge \mathbf{b}) = S(\mathbf{a}) \wedge \mathbf{b} + \mathbf{a} \wedge S(\mathbf{b})$ | its inertia | 15 |
| $2d\sin\alpha = \lambda$, $d = 1/\lvert\mathbf{b}_1\rvert$ | X-rays reflected by a crystal | 14 |
| $\tanh\eta$, $\cosh\eta$ | speed and slowness of a clock with the rapidity $\eta$ | 16 |
| $\frac{u + v}{1 + uv}$ | velocities combined, in units of the speed of light | 11 |
| $q' = -q\thinspace r/a$ at the distance $r^2/a$ | image of a charge in a grounded ball | 19 |
| $s^2\kappa$ | sideways acceleration at the speed $s$ | 21 |
| $\frac{2\pi}{T}t = E - e\sin E$, $T = 2\pi\sqrt{a^3/\mu}$ | Kepler's equation, period of an orbit | 23 |
