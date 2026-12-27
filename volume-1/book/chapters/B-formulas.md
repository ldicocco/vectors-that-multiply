# Appendix B · Formulas

The results of Chapters 1 to 16 on a few pages. Bold small letters are vectors, $B$ and $C$
are bivectors, $R$ is a rotor, $V$ a versor, $F$ a linear map, $M$ and $N$ are any
multivectors.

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
