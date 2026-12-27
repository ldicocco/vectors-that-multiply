# Chapter 15 · Linear Maps

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 9, 13 and 14.
> *Library:* new module `linear`. *Programs:* `ch15_determinant`, `ch15_inertia` (headless).

Stretch a sheet of rubber, and every arrow drawn on it changes. So does every area: if you
know what happens to two arrows, you know what happens to the parallelogram between them. That
sentence is the whole chapter. A linear map is given by what it does to vectors, and there is
exactly one sensible way to extend it to planes and volumes.

Matrices hide this. A 3×3 matrix acts on vectors; for areas you need another matrix, for
volumes a number called the determinant, computed by a rule that looks arbitrary the first
time you see it. Here all three are the same map, applied to different grades, and the
determinant is simply the factor by which volumes grow.

**In this chapter you will learn:**

- how a linear map of vectors extends to all blades, as an *outermorphism*;
- why the determinant is the factor of the unit volume, and why determinants multiply;
- the adjoint, and a formula for the inverse that needs no elimination;
- eigenvectors, and the planes that a rotation leaves alone;
- the inertia of a rigid body as a linear map from planes to planes.

## From vectors to blades

A map $F$ of vectors extends by one rule,
$F(\mathbf{a} \wedge \mathbf{b}) = F(\mathbf{a}) \wedge F(\mathbf{b})$, together with
linearity and $F(1) = 1$. The picture: a sheared square and its image. In code, a `LinearMap<A>`
stores the images of the basis vectors, and applying it to a multivector is a fold over the
factors of each blade; it does not multiply matrices anywhere.

A rotation or a reflection is an outermorphism that also respects the geometric product. A
shear is not: $F(\mathbf{a}\mathbf{b})$ and $F(\mathbf{a})\thinspace F(\mathbf{b})$ differ, because the
dot product changes.

## The determinant

The space of volumes has one dimension, so $F(I)$ must be a multiple of $I$:

$$
F(I) = \det(F)\thinspace  I
$$

From this definition the product rule takes one line, $F(G(I)) = \det(G)\thinspace  F(I)$, and the
2×2 formula is the outer product of Chapter 3. The sign says whether the map turns a right
hand into a left hand.

## The adjoint and the inverse

The adjoint $\overline{F}$ is defined by
$\mathbf{a} \cdot F(\mathbf{b}) = \overline{F}(\mathbf{a}) \cdot \mathbf{b}$; for a matrix, the
transpose. Combined with duality it inverts any map with a determinant other than zero, on
every grade at once:

$$
F^{-1}(A) = \det(F)^{-1}\thinspace  I\thinspace  \overline{F}(I^{-1} A)
$$

For vectors this is the "adjugate matrix" of the textbooks, which is hard to remember and here
reads: take the plane perpendicular to the vector, send it back, take the perpendicular again.

## Eigenvectors and eigenplanes

A vector with $F(\mathbf{v}) = \lambda \mathbf{v}$ keeps its direction. A rotation in space has
one such line, and it is better described by the *plane* it keeps, $F(B) = B$: eigenblades
need no complex numbers. Symmetric maps ($F = \overline{F}$) have perpendicular eigenvectors;
Jacobi's method finds them with a sequence of rotors, each turning one plane until its
off-diagonal entry vanishes.

## At work: the inertia of a body

**Physics.** A point of mass $m$ at $\mathbf{x}$ on a body turning at the rate $\Omega$ (a
bivector) moves with the velocity $\mathbf{x} \rfloor \Omega$, so its angular momentum is
$m\thinspace \mathbf{x} \wedge (\mathbf{x} \rfloor \Omega)$. Summed over the body, this gives a linear
map from planes to planes:

$$
\mathcal{I}(\Omega) = \sum_k m_k\thinspace  \mathbf{x}_k \wedge (\mathbf{x}_k \rfloor \Omega)
$$

It is symmetric, so there are three perpendicular planes in which the body turns without
wobbling. `ch15_inertia` computes them for a bracket made of point masses with Jacobi's
method and produces the `Inertia` that Volume 2 uses.

**Computer science.** `ch15_determinant` follows a small mesh through a chain of maps and
checks its volume against the product of the determinants. A negative determinant is the usual
reason why a mirrored mesh appears inside out.

## Open questions

- Storage: the images of the basis vectors are enough, but applying the map to a bivector then
  costs outer products every time. Is a cached table for higher grades worth showing, or does
  it belong in Volume 4?
- `Algebra` has no associated type for "one vector per basis vector", which `LinearMap<A>`
  needs. Extending the macro is easy; check that Chapter 11's listing survives it.
- In an algebra with $I^2 = 0$ the determinant still works, but the inverse formula does not.
  State the restriction, or avoid it with complements?
- How much of the eigenvalue story to tell: symmetric maps only, probably.
