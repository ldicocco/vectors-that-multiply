# Appendix B · Tensors, Forms and Multivectors

Three languages are in use for the geometry of fields. *Index notation* writes components
and sums over repeated indices. *Differential forms* are functions that take vectors and
return numbers, with the wedge product and the derivative $d$. *Geometric algebra* works
with the oriented objects themselves and multiplies them. Much of what they say is the same,
and a reader of the literature needs all three. This appendix is a dictionary.

The entries for spacetime use the signature $(+,-,-,-)$ and the conventions of Appendix A.
In index notation a repeated index, once up and once down, is summed over; Greek indices run
from 0 to 3.

## Vectors and components

Choose basis vectors $\gamma _\mu$, and let $\gamma^\mu$ be the reciprocal ones, with
$\gamma^\mu \cdot \gamma _\nu = 1$ for $\mu = \nu$ and 0 otherwise. Then

$$
a = a^\mu \gamma_\mu = a_\mu \gamma^\mu, \qquad a^\mu = \gamma^\mu \cdot a, \qquad a_\mu = \gamma_\mu \cdot a
$$

Upper and lower components describe *the same vector* on two sets of basis vectors. In
geometric algebra the metric is not a separate object that raises and lowers indices: it is
the dot product, $g _{\mu\nu} = \gamma _\mu \cdot \gamma _\nu$.

A form of degree one is a linear function of a vector. With a metric, each such function is
"dot with a certain vector", and the two may be identified. Without a metric they may not,
and this is the main difference between the languages.

## Algebra

| Index notation | Differential forms | Geometric algebra |
|---|---|---|
| $a _\mu b^\mu$ | $g(a, b)$ | $a \cdot b$ |
| $a^\mu b^\nu - a^\nu b^\mu$ | $\alpha \wedge \beta$ | $a \wedge b$ |
| antisymmetric $T^{\mu\nu}$ | 2-form | bivector $\frac12 T^{\mu\nu}\gamma _\mu \wedge \gamma _\nu$ |
| antisymmetric, $k$ indices | $k$-form | $k$-vector |
| $a _\mu T^{\mu\nu}$ | $\iota_a T$ (interior product) | $a \cdot T = a \rfloor T$ |
| $\varepsilon _{\mu\nu\rho\sigma}$ | volume form | unit volume $I$ |
| contraction with $\varepsilon$ | Hodge star $\star\beta$ | $\widetilde{B}\thinspace  I$ |
| no direct counterpart | no direct counterpart | the product $ab$, its inverse, rotors |

*Components of a bivector.* From the second formula in the table one gets the components
back by

$$
T^{\mu\nu} = (\gamma^\nu \wedge \gamma^\mu) \cdot T
$$

with the order of the indices reversed, because a unit area of space squares to $-1$. In
code this is `scalar_product`.

*The Hodge star.* For $k$-vectors $A$ and $B$ in any signature, $\star B = \widetilde{B} I$
satisfies the defining property

$$
A \wedge \star B = \langle A \widetilde{B} \rangle\thinspace  I
$$

In space this gives $\star\mathbf{e}_1 = \mathbf{e} _{23}$ and
$\star\mathbf{e} _{12} = \mathbf{e}_3$. Books differ in the sign and the order of the
factors, so test a translated formula on one blade of each grade.

## Calculus

| Index notation | Differential forms | Geometric algebra |
|---|---|---|
| $\partial _\mu$ | components of $d$ | $\nabla = \gamma^\mu \partial _\mu$ |
| $\partial _\mu f$ | $df$ | $\nabla f$ |
| $\partial _\mu a _\nu - \partial _\nu a _\mu$ | $d\alpha$ | $\nabla \wedge a$ |
| $\partial _\mu T^{\mu\nu}$ | $\delta T$, up to sign | $\nabla \cdot T$ |
| $\partial _\mu \partial^\mu f$ | $\delta d f$, up to sign | $\nabla^2 f$ |
| mixed partial derivatives commute | $d^2 = 0$ | $\nabla \wedge (\nabla \wedge A) = 0$ |
| Stokes for components | $\int_V d\omega = \oint _{\partial V} \omega$ | $\int_V \nabla F\thinspace dV = \oint _{\partial V} \mathbf{n}\thinspace F\thinspace dA$ |

The derivative $d$ needs no metric, and neither does the theorem of Stokes in the middle column. The theorem of Chapter 2, on the right, contains it and its counterpart for the divergence. The operator
$\nabla$ joins $d$ with its counterpart $\delta$ and does need one. In exchange it can be
inverted: $\nabla F = J$ determines $F$ from its source and its boundary values, which
neither half does alone.

### Vector calculus in space

| Vector calculus | Geometric algebra |
|---|---|
| $\operatorname{grad} f$ | $\nabla f$ |
| $\operatorname{div} \mathbf{v}$ | $\nabla \cdot \mathbf{v}$ |
| $\operatorname{curl} \mathbf{v}$ | $-I(\nabla \wedge \mathbf{v})$ |
| $\operatorname{curl}\operatorname{grad} f = 0$ | $\nabla \wedge \nabla f = 0$ |
| $\operatorname{div}\operatorname{curl} \mathbf{v} = 0$ | $\nabla \wedge (\nabla \wedge \mathbf{v}) = 0$ |
| $\operatorname{curl}\operatorname{curl} \mathbf{v}$ | $-\nabla \cdot (\nabla \wedge \mathbf{v})$ |

The last line together with
$\nabla^2\mathbf{v} = \nabla(\nabla\cdot\mathbf{v}) + \nabla\cdot(\nabla\wedge\mathbf{v})$
is the identity "curl curl equals grad div minus Laplacian".

## The electromagnetic field

$$
F = \tfrac12 F^{\mu\nu} \gamma_\mu \wedge \gamma_\nu = \mathbf{E} + I\mathbf{B}, \qquad
F^{k0} = E^k, \qquad F^{12} = -B^3, \quad F^{23} = -B^1, \quad F^{31} = -B^2
$$

These are the components of the table printed in Jackson's book.

| Index notation | Differential forms | Geometric algebra |
|---|---|---|
| $F _{\mu\nu} = \partial _\mu A _\nu - \partial _\nu A _\mu$ | $F = dA$ | $F = \nabla \wedge A$ |
| $\partial _\mu F^{\mu\nu} = J^\nu$ | $d\star F = \star J$, up to sign | $\nabla \cdot F = J$ |
| $\partial _{[\lambda} F _{\mu\nu]} = 0$ | $dF = 0$ | $\nabla \wedge F = 0$ |
| both together | both together | $\nabla F = J$ |
| $F _{\mu\nu}F^{\mu\nu} = 2(\mathbf{B}^2 - \mathbf{E}^2)$ | $F \wedge \star F$ | $-2\langle F^2 \rangle$ |
| $\varepsilon _{\mu\nu\rho\sigma}F^{\mu\nu}F^{\rho\sigma}$ | $F \wedge F$ | grade 4 part of $F^2$, $2I\thinspace \mathbf{E}\cdot\mathbf{B}$ |
| $m\thinspace \dot{v}^\mu = q F^{\mu\nu} v _\nu$ | $m\dot{v} = -q\thinspace \iota_v F$ | $m\dot{v} = qF \cdot v$ |
| $T^{\mu\nu}$ | energy–momentum 3-forms | $T(a) = \frac12 F a \widetilde{F}$ |

In the two rows with the squares of $F$, the entries agree up to constant factors.

## Linear maps and symmetric tensors

Not every tensor is antisymmetric. A symmetric tensor with two indices, such as the inertia
of a body or the energy–momentum of a field, is not a multivector. In geometric algebra it
is a *linear map*, $a \mapsto T(a)$, with components
$T _{\mu\nu} = \gamma _\mu \cdot T(\gamma _\nu)$. Its extension to areas and volumes is the
outermorphism of Volume 1, Chapter 15.

| Index notation | Geometric algebra |
|---|---|
| $M^\mu{} _\nu a^\nu$ | $M(a)$ |
| $M^\mu{} _\rho N^\rho{} _\nu$ | $M(N(a))$ |
| $M _{\mu\nu} = M _{\nu\mu}$ | $a \cdot M(b) = b \cdot M(a)$ |
| $M^\mu{} _\mu$ | $\gamma^\mu \cdot M(\gamma _\mu)$ |
| $\det M$ | $M(I) = (\det M)\thinspace  I$ |
| Lorentz matrix $\Lambda^\mu{} _\nu$ | rotor, $a \mapsto R\thinspace a\thinspace \widetilde{R}$, $\Lambda^\mu{} _\nu = \gamma^\mu \cdot (R\gamma _\nu\widetilde{R})$ |
| Riemann tensor $R _{\mu\nu\rho\sigma}$ | linear map from bivectors to bivectors |

## Spinors and matrices

Let $\hat\gamma^\mu$ be Dirac's matrices in the standard representation. The matrices of the
*vectors* $\gamma _\mu$, with lower index, are then $\hat\gamma_0 = \hat\gamma^0$ and
$\hat\gamma_k = -\hat\gamma^k$. Forgetting this sign is the most common mistake in
translating. Every multivector becomes a matrix by multiplying the matrices of its vectors,
and an even multivector $\psi$ becomes a column by letting its matrix act on a fixed one:

$$
\lvert\psi\rangle = \hat\psi \begin{pmatrix} 1 \cr  0 \cr  0 \cr  0 \end{pmatrix}
$$

An even multivector has eight components, and so do four complex numbers. The map between
them is one to one, and it translates as follows.

| Columns and matrices | Even multivectors |
|---|---|
| $\hat\gamma _\mu \lvert\psi\rangle$ | $\gamma _\mu\thinspace  \psi\thinspace  \gamma_0$ |
| $i\thinspace  \lvert\psi\rangle$ | $\psi\thinspace  I\sigma_3 = \psi\thinspace  \gamma_2\gamma_1$ |
| $\hat\gamma_5 \lvert\psi\rangle$, $\hat\gamma_5 = i\hat\gamma^0\hat\gamma^1\hat\gamma^2\hat\gamma^3$ | $\psi\thinspace  \sigma_3$ |
| $\bar\psi\psi$ | $\langle \psi\widetilde\psi \rangle$ |
| $\bar\psi\hat\gamma^\mu\psi$ | $\gamma^\mu \cdot (\psi\gamma_0\widetilde\psi)$ |
| $\bar\psi\hat\gamma^\mu\hat\gamma_5\psi$ | $\gamma^\mu \cdot (\psi\gamma_3\widetilde\psi)$ |
| $i\hat\gamma^\mu\partial _\mu\lvert\psi\rangle = m\lvert\psi\rangle$ | $\nabla\psi\thinspace  I\sigma_3 = m\psi\gamma_0$ |

For the Pauli spinors of Chapter 13 the same recipe works with the $2 \times 2$ matrices
$\hat\sigma_k$ for $\mathbf{e}_k$ and the column $(1, 0)$; then
$\hat\sigma_k\lvert\psi\rangle$ corresponds to $\mathbf{e}_k\psi\mathbf{e}_3$ and
$i\lvert\psi\rangle$ to $\psi I\mathbf{e}_3$.

## Which language for what

| Task | Good choice | Why |
|---|---|---|
| general symmetric tensors, elasticity | index notation | nothing else handles many indices as directly |
| spaces without a metric, phase space, topology | differential forms | they say exactly what does not depend on a metric |
| rotations, frames, spin | geometric algebra | rotors, and products that can be inverted |
| solving $\nabla F = J$ | geometric algebra | one operator with an inverse |
| reading a paper | the paper's | translate the result, not every line |

The boundaries are not sharp. Geometric algebra can treat spaces without a metric (Volume 2,
Chapter 16 shows how), and forms with a Hodge star can express rotations. But a language
that needs effort for a task is telling you something.

## How the entries were checked

The rows about components, the Hodge star, the invariants, the energy–momentum map and all
rows of the spinor table except the last were tested numerically with random multivectors,
using the library's `Sta` and `G3` and explicit complex matrices. The last row follows from
the first two. The program `ch15_dictionary` of Chapter 15 repeats the comparison for four rows of that table. Rows that say "up to sign" depend on the definition of $\star$ and $\delta$
in your source, and no single sign would be right for all of them.
