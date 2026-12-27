# Appendix C · Notation and Dictionary

Geometric algebra has no standard notation. The ideas are the same everywhere, but symbols,
signs and the order of factors change from book to book. This appendix lists the choices of
this course, the reasons for them, and how to translate.

## Symbols

| Symbol | Meaning | Chapter | In the library |
|---|---|---|---|
| $\mathbf{a}$, $\mathbf{x}$ | vectors | 1 | `Vector2`, `Vector3` |
| $\mathbf{e}_1, \mathbf{e}_2, \mathbf{e}_3$ | perpendicular unit vectors | 1 | `Vector3::E1`, … |
| $\mathbf{e} _{12}$ | $\mathbf{e}_1\mathbf{e}_2$, a unit area | 1 | `Bivector3::E12` |
| $B$, $\Omega$, $\Theta$ | bivectors | 3 | `Bivector2`, `Bivector3` |
| $R$ | a rotor | 6 | `Rotor2`, `Rotor3` |
| $M$, $N$ | multivectors | 12 | `Multivector<A, T>` |
| $I$ | the unit element of the highest grade | 5, 7 | |
| $\mathbf{a}\mathbf{b}$, $MN$ | geometric product | 1 | `a * b` |
| $\mathbf{a} \cdot \mathbf{b}$ | dot product of vectors | 2 | `a.dot(b)` |
| $M \wedge N$ | outer product, "wedge" | 3 | `m.wedge(n)` |
| $M \rfloor N$ | contraction, read "into" | 7, 13 | `m.contract(n)` |
| $B \times C$ | commutator product of bivectors | 13 | `b.commutator(c)` |
| $\mathbf{a} \times \mathbf{b}$ | cross product of vectors | 7 | `a.cross(b)` |
| $\widetilde{M}$ | reverse | 5, 13 | `m.reverse()` |
| $\widehat{M}$ | grade involution | 13 | `m.involute()` |
| $\langle M \rangle_k$, $\langle M \rangle$ | part of grade $k$, of grade 0 | 13 | `m.grade(k)`, `m.scalar()` |
| $\mathbf{a}^{-1}$ | inverse | 1 | `a.inverse()` |
| $M^\ast$ | dual, $M\thinspace I^{-1}$ | 14 | `m.dual()`, back with `undual` |
| $\overline{M}$ | complement | 14 | `m.complement()` |
| $M \vee N$ | meet, read "vee" | 14 | `m.vee(n)` |
| $F$, $\overline{F}$ | a linear map and its adjoint | 15 | `LinearMap`, `f.adjoint()` |
| $V$ | a versor | 16 | `Versor<A>` |
| $\ell$, $\pi$, $L$, $P$ | a line of the plane, a plane, a line of space, a point | 17, 18 | `Multivector::<Pga3>::plane`, … |
| $\mathbf{n}_o$, $\mathbf{n} _\infty$ | the origin and infinity in `Cga3` | 19 | `origin()`, `infinity()` |
| $X$, $S$ | a point and a sphere in `Cga3` | 19 | `point(x)`, `sphere(c, r)` |
| $\varepsilon$ | the unit of the dual numbers, $\varepsilon^2 = 0$ | 20 | `Dual` |
| $\nabla$ | the vector derivative | 21 | `vector_derivative` |
| $\mathcal{G}(p,q,r)$ | algebra with $p$, $q$, $r$ basis vectors of square $1$, $-1$, $0$ | 11 | `G3`, `Sta`, … |

$|\mathbf{a}|$ is a length, $|B|$ the size of an area.

## The choices behind the signs

**Rotors.** $R = e^{-\theta B/2}$ and $\mathbf{x}' = R\thinspace \mathbf{x}\thinspace \widetilde{R}$. A
positive angle turns in the direction of $B$: in $\mathbf{e} _{12}$, from $\mathbf{e}_1$
toward $\mathbf{e}_2$. Rotors compose from right to left, like functions and matrices. The
price is the minus sign in the exponent.

**Order of the basis planes.** The module `space` uses the cyclic order
$\mathbf{e} _{23}, \mathbf{e} _{31}, \mathbf{e} _{12}$, in which duality has no signs. The
engine sorts the indices: $\mathbf{e} _{12}, \mathbf{e} _{13}, \mathbf{e} _{23}$. They differ
by the sign of $\mathbf{e} _{31}$.

**Duality.** In space, the plane that belongs to a vector is $I\mathbf{a}$, and the normal
of a plane is $-IB$. Since $I$ commutes with everything in space, the side does not matter.
In other dimensions it does, and there the dual is $M\thinspace I^{-1}$, with $I^{-1}$ on the right.

**Meet.** $A \vee B = B^\ast \rfloor A$, so that a common factor in the middle comes out with a
plus sign:
$(\mathbf{a} \wedge \mathbf{c}) \vee (\mathbf{c} \wedge \mathbf{b}) = [\mathbf{a} \wedge \mathbf{c} \wedge \mathbf{b}]\thinspace \mathbf{c}$.
Other books take the factors in the other order.

**Contraction.** We use the left contraction, which takes the first factor out of the second
one. Its result is zero if the first has the higher grade.

**Commutator.** With the factor $\frac12$. The method `bracket` of the engine has no factor,
so that it works with whole numbers.

**Spacetime.** Time has the square $1$ and space $-1$.

**Projective geometry.** Lines of the plane and planes of space are vectors, because mirrors
are vectors. Points have the highest grade but one. Many books on computer vision do it the
other way around, with points as vectors. What is $\wedge$ here is $\vee$ there. The line
$P \vee Q$ runs from $P$ to $Q$, and the distance of a point from it is positive on the
left.

**Screws.** The generator is $(\theta - dI)L$. A positive $d$ goes forward like a
right-handed screw. Other books have other signs of $I$, or other factors.

**Points on circles and spheres.** Points are vectors with the square zero, scaled so that
$X \cdot Y = -\frac12 d^2$, where $d$ is the distance. This requires
$\mathbf{n}_o \cdot \mathbf{n} _\infty = -1$. A common alternative defines both null vectors
without the factor $\frac12$. Spheres are vectors, positive inside; books that build a
sphere from four points have its dual.

## From vector algebra

| Vector algebra | Geometric algebra, in space |
|---|---|
| $\mathbf{a} \cdot \mathbf{b}$ | the same |
| $\mathbf{a} \times \mathbf{b}$ | $-I(\mathbf{a} \wedge \mathbf{b})$ |
| $\mathbf{a} \cdot (\mathbf{b} \times \mathbf{c})$ | $\mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c}$, divided by $I$ |
| $\mathbf{a} \times (\mathbf{b} \times \mathbf{c})$ | $-\mathbf{a} \rfloor (\mathbf{b} \wedge \mathbf{c})$ |
| axis $\mathbf{w}$ of a rotation | plane $\Omega = I\mathbf{w}$ |
| $\mathbf{w} \times \mathbf{x}$ | $\mathbf{x} \rfloor \Omega$ |
| magnetic field vector $\mathbf{b}$ | bivector $B = I\mathbf{b}$ |
| $\mathbf{v} \times \mathbf{b}$ | $-\mathbf{v} \rfloor B$ |
| $\mathbf{n} \cdot \mathbf{x} = d$, a plane | $\mathbf{x} \wedge B = dI$ with $B = I\mathbf{n}$ |

## From complex numbers and quaternions

| There | Here |
|---|---|
| $i$ (plane geometry) | $\mathbf{e} _{12}$, acting on vectors from the right |
| $z = x + iy$ | $\mathbf{e}_1\mathbf{x}$ |
| conjugate $\bar{z}$, $q^\ast$ | reverse |
| quaternion units $i, j, k$ | $-\mathbf{e} _{23}, -\mathbf{e} _{31}, -\mathbf{e} _{12}$ |
| $q\thinspace v\thinspace q^{-1}$ with a pure quaternion $v$ | $R\thinspace \mathbf{x}\thinspace \widetilde{R}$ with a vector $\mathbf{x}$ |
| Pauli matrices $\sigma_1, \sigma_2, \sigma_3$ | $\mathbf{e}_1, \mathbf{e}_2, \mathbf{e}_3$ |
| $i$ (in products of Pauli matrices) | $I = \mathbf{e} _{123}$ |

| dual quaternion | an even element of `Pga3`, with $I$ in place of the dual unit |

## From linear algebra

| There | Here |
|---|---|
| determinant of the columns $\mathbf{a}, \mathbf{b}, \dots$ | their outer product, divided by $I$ |
| linearly dependent | outer product zero |
| subspace spanned by vectors | their outer product, a blade |
| orthogonal complement | dual |
| transposed matrix | adjoint |
| orthogonal matrix | versor |
| inverse transpose, for normals | not needed: map the plane, then take the dual |
| rotation matrix | rotor; the columns are $R\thinspace \mathbf{e}_k\widetilde{R}$ |
| 4×4 matrix of a rigid motion | motor |
| homogeneous coordinates $(x, y, 1)$ | the coefficients of a point in `Pga2` |
| gradient, divergence, curl | $\nabla f$, $\nabla \cdot F$, $-I(\nabla \wedge F)$ |
| skew-symmetric 3×3 matrix | bivector |
| $\mathbf{a}\mathbf{b}^{\mathsf T}$, a matrix | *not* $\mathbf{a}\mathbf{b}$: the notation is alike, the objects are different |

## Reading other books

Before you compare a formula, find out four things. Ten minutes spent on them save an
afternoon.

1. **The rotor.** Test it on $\mathbf{e}_1$ in the plane $\mathbf{e} _{12}$. Does
   $\theta > 0$ turn it toward $\mathbf{e}_2$? Is the reverse on the right or on the left?
   David Hestenes' *New Foundations for Classical Mechanics*, for example, writes rotations
   with the reverse on the left, so its rotors are the reverses of ours.
2. **The dot.** Between vectors it is always the same. Between multivectors, a dot may mean
   the grade $|r - s|$, with or without exceptions for numbers, or the scalar product.
3. **The signature.** Is time positive or negative? Is an extra basis vector called
   $\mathbf{e}_0$, and what is its square?
4. **The dual.** Multiplied by $I$ or by $I^{-1}$, from which side?

The reverse is also written $M^\dagger$ or $M^{\sim}$, and the contraction with a hook of
the other shape or with a dot.

Programs have their own dialects. Many use `^` for the outer product, `|` for an inner
product and `~` for the reverse. Volume 4, Appendix A compares libraries.
