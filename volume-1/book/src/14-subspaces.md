# Subspaces: Duality, Meet and Join

A bivector has been an oriented area so far. Look at it differently: the bivector
$\mathbf{a} \wedge \mathbf{b}$ also tells you which vectors lie in the plane of $\mathbf{a}$
and $\mathbf{b}$. They are exactly the vectors $\mathbf{x}$ with
$\mathbf{x} \wedge \mathbf{a} \wedge \mathbf{b} = 0$, because a vector in the plane sweeps
no volume with it. A blade is a subspace that you can store in a variable, compare, rotate
and multiply.

Linear algebra usually describes a subspace by a list of vectors that span it, and then has
to work to find out whether two lists mean the same subspace. Blades remove that work: two
blades describe the same subspace when one is a multiple of the other. What remains is to
learn the questions you can ask. What is perpendicular to this plane? Where do two planes
meet? What is the smallest subspace that contains a line and a point? How much of this
vector lies in that plane?

**In this chapter you will learn:**

- how a blade stands for a subspace, and what its size and sign add;
- duality: the subspace of everything perpendicular, by one multiplication;
- the meet and the join of subspaces, and why the general case needs care;
- projection with one formula for lines, planes and volumes;
- how a reciprocal frame explains the way X-rays see a crystal;
- how to solve a system of linear equations with outer products.

## Blades as subspaces

In this chapter all lines and planes go through the origin. A **subspace** is a line, a
plane, the whole space, or the origin alone, and in more dimensions whatever comes between.
It contains the sum of any two of its vectors, and all their multiples.

Take a blade $A = \mathbf{a}_1 \wedge \dots \wedge \mathbf{a}_k$. Its subspace consists of
all combinations of the factors. The test for membership needs no list of factors:

$$
\mathbf{x} \text{ lies in } A \quad \text{exactly if} \quad \mathbf{x} \wedge A = 0
$$

And the contraction tests the opposite. If $\mathbf{x} \rfloor A = 0$, there is nothing of
$\mathbf{x}$ to take out of $A$, so $\mathbf{x}$ is perpendicular to all of it.

The example `code/examples/ch14_planes_and_lines.rs` builds the same plane twice, from two
different pairs of vectors:

```rust
{{#include ../../code/examples/ch14_planes_and_lines.rs:subspace}}
```

```text
{{#include ../../code/output/ch14_planes_and_lines.txt:1:6}}
```

The second blade is $-2$ times the first. It is the same plane, but the parallelogram is
twice as large and turns the other way. So a blade says a little more than which subspace is
meant. It has a **weight**, its size, and an **orientation**, its sign. If you only care
about the subspace, ignore both.

> [!WARNING]
> Not every bivector is a blade. In four dimensions, no plane belongs to
> $B = \mathbf{e}_{12} + \mathbf{e}_{34}$: it is the sum of two areas that share no
> direction. The test is $B \wedge B$, which is zero for every bivector that is a blade, and
> here it is $2\,\mathbf{e}_{1234}$. In space the problem does not arise, because there is
> no room for a grade 4.

## Everything perpendicular

In Chapter 7, multiplying a plane by the unit volume gave its normal. That works for
subspaces of any dimension. The **dual** of $A$ is

$$
A^* = A\,I^{-1}
$$

If $A$ has grade $k$ in $n$ dimensions, its dual has grade $n - k$. The factors that $A$
contains cancel against those of $I$, and what remains is the subspace of everything
perpendicular to $A$. In space, the dual of a plane is its normal, and the dual of
$\mathbf{a} \wedge \mathbf{b}$ is the cross product.

The proof that the dual is perpendicular is short, and it gives us a tool. All of $A$ is
contained in $I$, so the product with $I^{-1}$ is a contraction, $A^* = A \rfloor I^{-1}$.
Chapter 13 had the rule $(A \wedge B) \rfloor C = A \rfloor (B \rfloor C)$. Put
$C = I^{-1}$:

$$
(A \wedge B)^* = A \rfloor B^*
$$

Dualizing exchanges the two products. In particular, $\mathbf{x} \wedge A = 0$ holds exactly
if $\mathbf{x} \rfloor A^* = 0$. In words: being contained in $A$ and being perpendicular to
$A^*$ are the same thing. The exchange works in the other direction too:

$$
(A \rfloor B)^* = A \wedge B^*
$$

The code needs the inverse of $I$. In the algebras we use, $I^2$ is $1$ or $-1$, so $I^{-1}$
is $I$ or $-I$:

```rust
{{#include ../../../bladeworks/src/subspace.rs:dual}}
```

Dualizing twice gives $A\,I^{-2}$, which is $A$ or $-A$, depending on the algebra. Nobody
should have to remember which. So the library has two functions, and `undual` always takes
back what `dual` did.

### When there is no dual

$I^{-1}$ exists only if no basis vector squares to 0. The projective algebras of Chapters 17
and 18 have such a vector, and there $I^2 = 0$. A function could return an `Option` for this
case. But whether the dual exists does not depend on the multivector. It depends on the *algebra*,
which is known when the program is compiled. So the type system can settle it:

```rust
{{#include ../../../bladeworks/src/subspace.rs:nondegenerate}}
```

A trait without methods is called a **marker trait**. It adds nothing that a type can *do*.
It records a fact *about* the type, and an `impl` block can ask for the fact, as in
`impl<A: Nondegenerate, …>` above. Using the dual in the wrong algebra is now an error with
a clear reason:

```rust
{{#include ../../code/compile_fail/ch14_dual_needs_squares.rs}}
```

```text
{{#include ../../code/compile_fail/ch14_dual_needs_squares.stderr}}
```

For such algebras there is a replacement that uses no squares at all. The **complement** of
a basis blade consists of the missing factors, with the sign that makes

$$
A \wedge \overline{A} = I
$$

For $\mathbf{e}_1$ in space this is $\mathbf{e}_{23}$, and for $\mathbf{e}_2$ it is
$-\mathbf{e}_{13}$. Up to a sign, complement and dual are the same if all squares are $1$ or
$-1$. The difference is that the complement only asks what is *missing*, which makes sense
in every algebra.

## Where two planes meet

Two planes through the origin cross in a line. How do we compute it?

![Two planes A and B through the origin share a line, their meet.](../images/ch14-meet.svg)

A vector lies in both planes if it is perpendicular to both normals, that is, to everything
that the normals span. So the dual of the **meet**, the common subspace, is the outer
product of the duals:

$$
(A \vee B)^* = B^* \wedge A^*
$$

The symbol $\vee$ is read "vee". Now use the exchange rule from right to left, and the dual
on the outside disappears:

$$
A \vee B = B^* \rfloor A
$$

This reads well, too: take the normal of $B$ out of $A$, and what remains of $A$ also lies
in $B$. The order of the factors decides only the sign. With the order chosen here there is
a rule that is easy to remember. If the common direction stands in the middle, it comes out:

$$
(\mathbf{a} \wedge \mathbf{c}) \vee (\mathbf{c} \wedge \mathbf{b}) = [\mathbf{a} \wedge \mathbf{c} \wedge \mathbf{b}]\,\mathbf{c}
$$

The brackets mean the number in front of $I$. The common line appears, multiplied by the
volume that all three directions span.

The library computes the meet with complements, so that it works in every algebra:

```rust
{{#include ../../../bladeworks/src/subspace.rs:complement}}
```

Both directions of the translation do the same, except for the sign, so they share the
private method `exchange` and give it a closure for the part that differs. That this
function agrees with the formula above is checked in whole numbers, together with the
exchange rules:

```rust
{{#include ../../../bladeworks/src/subspace.rs:dual_laws}}
```

Now cut the plane from the first example with the floor:

```rust
{{#include ../../code/examples/ch14_planes_and_lines.rs:meet}}
```

```text
{{#include ../../code/output/ch14_planes_and_lines.txt:8:11}}
```

The line lies in both planes. Exchanging the planes changes its sign.

The last line of the output is zero, although a plane surely has something in common with
itself. We have used a condition without saying so. The formula needs normals that span a
plane together, and here there is only one normal. In general, the grade of $A \vee B$ is
$r + s - n$, and the product answers the question only if the two subspaces together **span
the whole space**. Otherwise it is zero. This is the exact counterpart of the outer product,
which joins two subspaces only if they share no direction, and otherwise is zero.

## When the space is not filled

For two arbitrary subspaces, first find the smallest one that contains both. It is called
the **join**. Within the join, the two subspaces do span everything, so the formula for the
meet applies, with the join in the role of $I$.

To build the join, take the directions of $B$ one after the other. If a direction is already
contained in what we have, skip it. If not, add it with an outer product. This needs a list
of directions, so a blade must be taken apart into vectors:

```rust
{{#include ../../../bladeworks/src/subspace.rs:factors}}
```

The idea of `factors` is simple. Take the basis blade with the largest coefficient; the
subspace resembles it most. Project one of its basis vectors into the subspace. The shadow
is a vector that lies in the subspace, so it can be a factor. Then take it out by a
contraction, which leaves everything in the subspace that is perpendicular to it. Repeat
until one vector is left. In linear algebra, making vectors perpendicular one after the
other is known as the Gram–Schmidt method. The method `along` is explained in the next
section.

```rust
{{#include ../../../bladeworks/src/subspace.rs:join}}
```

The method `try_fold` is a `fold` whose steps can fail: as soon as one of them returns
`None`, the whole fold does. It replaces a loop with a `?` inside.

Both functions have a parameter that the formulas did not have: `tolerance`. It cannot be
avoided. Here are two planes that differ by a tilt of $10^{-9}$, about the angle of a hair
seen from a distance of 70 km:

```rust
{{#include ../../code/examples/ch14_planes_and_lines.rs:nearly}}
```

```text
{{#include ../../code/output/ch14_planes_and_lines.txt:12:13}}
```

Are they the same plane, with a small error of measurement? Then they share the plane. Or
are they different planes? Then they share a line. The numbers cannot decide this. You can,
because you know where they come from. So the library asks you, instead of hiding a value of
its own choice in the code.

> [!NOTE]
> The product $\vee$ has no tolerance and no special cases, and its result changes only a
> little when the planes change a little. Where you know that two subspaces span the space,
> prefer it to `meet`. Part of the appeal of the projective algebras is that they make this
> the normal case.

## Along and across, once more

In Chapter 4 we split a vector along and across another vector, and in Chapter 7 along and
across a plane. Both are cases of one formula. The part of $\mathbf{a}$ inside the subspace
of the blade $B$ is

$$
P_B(\mathbf{a}) = (\mathbf{a} \rfloor B)\,B^{-1}
$$

The contraction takes $\mathbf{a}$ out of $B$, and only the part of $\mathbf{a}$ inside $B$
matters for that. Dividing by $B$ puts it back. The inverse of a blade is found as for a
vector: $B\widetilde{B}$ is a number, so $B^{-1} = \widetilde{B}/(B\widetilde{B})$.

```rust
{{#include ../../../bladeworks/src/subspace.rs:inverse}}
```

`inverse` works whenever $M\widetilde{M}$ is a number, as it is for blades and for products
of vectors, and refuses everything else. A sum such as $1 + \mathbf{e}_1$ may have an
inverse or not (this one does not), but the formula with the reverse would give a wrong
answer for it.

The formula projects not only vectors. A blade can be projected onto a blade, and the result
is its shadow:

```rust
{{#include ../../code/examples/ch14_planes_and_lines.rs:along}}
```

```text
{{#include ../../code/output/ch14_planes_and_lines.txt:15:16}}
```

The unit area of the floor casts a shadow of size $0.577$ on the slanted plane. That is
$1/\sqrt3$, the cosine of the angle between the planes. The same number would follow from
the normals. But this way you get the shadow itself, as an oriented area, and it works in
any number of dimensions.

## At work: how X-rays see a crystal

The density of iron in Chapter 13 used a number that fell from the sky: the side of iron's
cube, measured with X-rays. A camera cannot see atoms. What can X-rays do that light cannot?

The atoms of a crystal sit at the positions
$i\,\mathbf{a}_1 + j\,\mathbf{a}_2 + k\,\mathbf{a}_3$, with whole numbers $i, j, k$ and
three edges $\mathbf{a}_1, \mathbf{a}_2, \mathbf{a}_3$ that are usually not perpendicular.
How do you find $i$, if you know the position? With perpendicular unit vectors you would
take a dot product with $\mathbf{a}_1$. Here that does not work, because $\mathbf{a}_2$ and
$\mathbf{a}_3$ contribute as well. You need another vector $\mathbf{b}_1$ that ignores these
two:

$$
\mathbf{b}_1 \cdot \mathbf{a}_1 = 1, \qquad \mathbf{b}_1 \cdot \mathbf{a}_2 = \mathbf{b}_1 \cdot \mathbf{a}_3 = 0
$$

It is perpendicular to the plane $\mathbf{a}_2 \wedge \mathbf{a}_3$, and duality finds it:

$$
\mathbf{b}_1 = (\mathbf{a}_2 \wedge \mathbf{a}_3)\,(\mathbf{a}_1 \wedge \mathbf{a}_2 \wedge \mathbf{a}_3)^{-1}
$$

Dividing by the volume of the cell makes the first product 1. With $\mathbf{b}_2$ and
$\mathbf{b}_3$, found in the same way, these vectors are the **reciprocal frame**. Many
books write them as $\mathbf{a}^1, \mathbf{a}^2, \mathbf{a}^3$, with the index at the top.

```rust
{{#include ../../../bladeworks/src/subspace.rs:reciprocal}}
```

The function accepts an array of any length `N`, and the compiler knows that the result has
the same length. The vectors need not fill the space: the formula uses the inverse of
whatever they span.

Now look at the atoms with a fixed number $i$. They form a plane, and the crystal is a stack
of such planes. The vector $\mathbf{b}_1$ is their common normal, and because
$\mathbf{b}_1 \cdot \mathbf{x}$ grows by 1 from each plane to the next, their distance is
$1/|\mathbf{b}_1|$.

![The rows of a lattice along its second edge are perpendicular to the reciprocal vector b₁, and their distance is 1/|b₁|.](../images/ch14-reciprocal.svg)

For iron, we take the three edges of the primitive cell of Chapter 13:

```rust
{{#include ../../code/examples/ch14_planes_and_lines.rs:crystal}}
```

```text
{{#include ../../code/output/ch14_planes_and_lines.txt:18:20}}
```

X-rays have wavelengths of about the size of an atom. Each plane of atoms reflects a little
of a beam, like a weak mirror. The reflections from two neighboring planes have traveled
paths that differ by $2d\sin\alpha$, where $d$ is the distance of the planes and $\alpha$
the angle between beam and plane. If the difference is one wavelength, all the weak
reflections add up to a strong one. This is **Bragg's law**. The beam is then turned by
$2\alpha$:

```rust
{{#include ../../code/examples/ch14_planes_and_lines.rs:bragg}}
```

```text
{{#include ../../code/output/ch14_planes_and_lines.txt:21:22}}
```

An angle of 44.67° is where the strongest line of iron appears when it is examined with the
X-rays of a copper tube. In the laboratory the calculation runs backward: measure the angle,
find the distance of the planes, and from it the side of the cube. A crystallographer reads
the reciprocal vectors directly from the picture, one bright spot for each, and computes the
lattice as *their* reciprocal frame.

## At work: a color from three lamps

A lamp for photographers contains a red, a green and a blue light source, each with a
dimmer. A sensor measures what each of them gives at full power, as three numbers for red,
green and blue. How strong must each be for a given color $\mathbf{d}$? That is a system of
three equations with three unknowns, and as an equation of vectors it is

$$
x\,\mathbf{a} + y\,\mathbf{b} + z\,\mathbf{c} = \mathbf{d}
$$

The usual method removes one unknown after the other, row by row. The outer product removes
two at a stroke. Multiply both sides by $\mathbf{b} \wedge \mathbf{c}$. The terms with
$\mathbf{b}$ and $\mathbf{c}$ disappear, since they repeat a factor, and

$$
x = \frac{\mathbf{d} \wedge \mathbf{b} \wedge \mathbf{c}}{\mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c}}
$$

This is **Cramer's rule**, and now it has a picture. Replace one edge of a box by
$\mathbf{d}$, and compare the volumes.

```rust
{{#include ../../code/examples/ch14_linear_system.rs:volume}}
```

```rust
{{#include ../../code/examples/ch14_linear_system.rs:lamps}}
```

```text
{{#include ../../code/output/ch14_linear_system.txt:1:1}}
```

With whole numbers the result is an exact fraction. The three lamps must run at 55.6, 51.7
and 70.0 percent to give a neutral white.

The denominator tells how well the question is posed. Divide the volume of the box by the
product of its three edges, and you get a number between 0 and 1: 1 for three perpendicular
vectors, 0 if they lie in a plane. We call it the uprightness of the box. For these lamps it
is 0.767. Now somebody replaces the blue lamp by a yellow one, whose light is almost a
mixture of red and green:

```rust
{{#include ../../code/examples/ch14_linear_system.rs:flat}}
```

```text
{{#include ../../code/output/ch14_linear_system.txt:2:4}}
```

The box is nearly flat, and look what happens. The three targets differ by *one* unit of the
sensor each, which nobody would notice. The recipe changes from a mixture of all three, to
the yellow lamp alone, to a recipe that asks for negative light. The formula is still
exactly right. The problem has become useless, and the volume warned us.

> [!NOTE]
> Solve large systems with elimination, not with volumes. For 3 unknowns, outer products
> need 36 multiplications and elimination 11. For 10 unknowns it is 56,210 against 375, and
> for 20 unknowns 220 million against 2,850. Cramer's rule is a formula to think with.

## Common confusions

**"Is the dual the same as the complement or not?"** In the plane and in space they differ
at most by a sign that depends on the grade (Exercise 1). Use the dual when you mean *perpendicular*,
and the complement when you mean *the rest*. In an algebra with a zero square, only the
second question has an answer.

**"Do two planes always meet in a line?"** In three dimensions, yes, unless they are equal.
In four dimensions two planes usually have only the origin in common: $2 + 2 - 4 = 0$, and
the meet is a number. Volume 2 and Volume 3 contain planes of this kind.

**"Where are planes that do not go through the origin?"** Not in this algebra. A blade of
$\mathcal{G}(3,0,0)$ always contains the origin. Chapter 17 adds one dimension, and then
subspaces of the larger space represent lines and planes anywhere.

## Summary

- A blade stands for the subspace that its factors span. Its size is a weight, and its sign
  an orientation. A vector lies in it if $\mathbf{x} \wedge A = 0$.
- The dual $A^* = A\,I^{-1}$ is everything perpendicular to $A$. It exchanges the outer
  product and the contraction.
- The complement does the same without squares, and exists in every algebra. A marker trait
  tells the compiler where the dual exists.
- $A \vee B = B^* \rfloor A$ is the common part of two subspaces that together span the
  space. For all others, find the join first, and decide on a tolerance.
- $(\mathbf{a} \rfloor B)\,B^{-1}$ is the part of a vector inside any subspace.
- The vectors of the reciprocal frame read off components in a slanted frame. In a crystal
  they are the normals of the planes of atoms.
- Linear equations are solved by ratios of volumes. A flat box means that the answer cannot
  be trusted.

## Exercises

1. Write down the dual and the complement of all eight basis blades of space. For which
   grades do they agree?
   *Hint:* $I^{-1} = -I$ in space. For the complement, use $A \wedge \overline{A} = I$.

2. In four dimensions, compute $\mathbf{e}_{12} \vee \mathbf{e}_{34}$ and
   $\mathbf{e}_{12} \vee \mathbf{e}_{23}$ and explain both results. What do `join` and
   `meet` say?
   *Hint:* declare the algebra with `algebra!`. What do the two planes span together?

3. Show that projecting twice is the same as projecting once,
   $P_B(P_B(\mathbf{a})) = P_B(\mathbf{a})$. Which blades have the projection zero?
   *Hint:* the first projection lies in $B$. For a vector in $B$, the contraction with $B$
   is the whole product.

4. Other planes of atoms in iron belong to the vectors
   $h\,\mathbf{b}_1 + k\,\mathbf{b}_2 + l\,\mathbf{b}_3$ with whole numbers $h, k, l$. Take
   the edges of the *cube* as the frame, and compute the angles for $(1, 1, 0)$, $(2, 0, 0)$
   and $(2, 1, 1)$.
   *Hint:* the first one is the line of the example. Measured values are 44.7°, 65.0° and
   82.3°.

5. Write a function that solves a system with $n$ unknowns with outer products, for any
   algebra with $n$ basis vectors and whole numbers. Test it with four unknowns.
   *Hint:* `fold` the vectors with `wedge`, with $\mathbf{d}$ in the place of one of them.
   The coefficient of the highest blade is the volume.
