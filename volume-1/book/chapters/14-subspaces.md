# Chapter 14 · Subspaces: Duality, Meet and Join

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 7, 10 and 13.
> *Library:* new module `subspace`. *Programs:* `ch14_planes_and_lines`,
> `ch14_linear_system` (headless).

A bivector has been an oriented area so far. Look at it differently: the bivector
$\mathbf{a} \wedge \mathbf{b}$ also tells you which vectors lie in the plane of $\mathbf{a}$
and $\mathbf{b}$. They are exactly the vectors $\mathbf{x}$ with
$\mathbf{x} \wedge \mathbf{a} \wedge \mathbf{b} = 0$, because a vector in the plane sweeps no
volume with it. A blade is a subspace that you can store in a variable, compare, rotate and
multiply.

Linear algebra usually describes a subspace by a list of vectors that span it, and then has
to work to find out whether two lists mean the same subspace. Blades remove that work: two
blades describe the same subspace when one is a multiple of the other. What remains is to
learn the questions you can ask. What is perpendicular to this plane? Where do two planes
meet? What is the smallest subspace that contains a line and a point? How much of this vector
lies in that plane?

**In this chapter you will learn:**

- how a blade stands for a subspace, and what its size and sign add;
- duality: the subspace of everything perpendicular, by one multiplication;
- the join and the meet of subspaces, and why the general case needs care;
- projection with one formula for lines, planes and volumes;
- how to factor a blade back into vectors, and what a reciprocal frame is;
- how to solve a system of linear equations with outer products.

## Blades as subspaces

The test $\mathbf{x} \wedge A = 0$ for "in $A$" and $\mathbf{x} \rfloor A = 0$ for
"perpendicular to $A$". Weight and orientation: $2A$ is the same subspace, $-A$ the same with
the other orientation. Not every bivector is a blade once there are four dimensions
($\mathbf{e} _{12} + \mathbf{e} _{34}$); how to test, $B \wedge B = 0$.

## Everything perpendicular

The dual $A^* = A I^{-1}$, which is also $A \rfloor I^{-1}$. In space it turns
$\mathbf{a} \wedge \mathbf{b}$ into $\mathbf{a} \times \mathbf{b}$, the function `dual` of
Chapter 7. Dualizing exchanges the two products: $(A \wedge B)^* = A \rfloor B^*$. Dualizing
twice gives the original up to a sign that depends on the algebra, so the library offers
`dual` and `undual`, and never asks you to remember the sign.

## Join and meet

For subspaces without a common direction, the join is the outer product. For two subspaces
that together span the whole space, the meet is

$$
A \vee B = A^* \rfloor B, \qquad \text{so that} \qquad (A \vee B)^* = A^* \wedge B^*
$$

In words: a vector lies in both when it is perpendicular to everything that is perpendicular
to either. A useful special case shows the common line appear. For two planes that share the
direction $\mathbf{c}$,

$$
(\mathbf{a} \wedge \mathbf{c}) \vee (\mathbf{c} \wedge \mathbf{b}) = (\mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c})^*\thinspace \mathbf{c}
$$

The general case, where the two subspaces do not span the space (two equal planes, two lines
in one plane), needs the join first. With floating-point numbers, "do they share a direction"
has no exact answer; the section shows the problem and settles on an explicit tolerance.

## Along and across, once more

$P_B(\mathbf{a}) = (\mathbf{a} \rfloor B)\thinspace  B^{-1}$ projects onto any blade; the methods
`along` and `across` of Chapters 4 and 7 are its cases for a line and a plane. Projecting a
blade onto a blade uses the same formula.

## Factors and reciprocal frames

Finding orthogonal vectors with a given outer product: Gram–Schmidt, rediscovered as repeated
projection. For a basis $\mathbf{a}_1, \mathbf{a}_2, \mathbf{a}_3$ that is not orthogonal, the
reciprocal frame has $\mathbf{a}^i \cdot \mathbf{a}_j = 1$ for $i = j$ and $0$ otherwise; the
first of its vectors is

$$
\mathbf{a}^1 = (\mathbf{a}_2 \wedge \mathbf{a}_3)\thinspace (\mathbf{a}_1 \wedge \mathbf{a}_2 \wedge \mathbf{a}_3)^{-1}
$$

## At work: planes, lattices and equations

- **Computer science:** three equations with three unknowns,
  $x\thinspace \mathbf{a} + y\thinspace \mathbf{b} + z\thinspace \mathbf{c} = \mathbf{d}$. Multiplying with
  $\wedge\thinspace \mathbf{b} \wedge \mathbf{c}$ removes two unknowns at a stroke, and

$$
x = \frac{\mathbf{d} \wedge \mathbf{b} \wedge \mathbf{c}}{\mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c}}
$$

  which is Cramer's rule with a picture: a ratio of two volumes. `ch14_linear_system` solves a
  system this way, compares it with elimination, and shows what happens when the volume is
  nearly zero.
- **Physics:** a crystal's lattice and its reciprocal lattice, the frame that X-ray
  diffraction measures. `ch14_planes_and_lines` intersects the planes of a crystal and finds
  the spacing of a family of planes.

## Open questions

- Which dual to make the default: multiplication by $I^{-1}$ fails in the projective algebras,
  where $I^2 = 0$. Chapter 17 needs the complement of a blade instead; decide here whether
  `Algebra` offers both, and how to name them.
- One general `meet` with a tolerance, or a strict one that returns `None` when the subspaces
  do not span the space? The second is easier to explain and to test.
- Factoring a blade: how much numerical analysis is honest here without losing the thread?
