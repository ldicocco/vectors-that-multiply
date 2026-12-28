# Linear Maps

Stretch a sheet of rubber, and every arrow drawn on it changes. So does every area: if you
know what happens to two arrows, you know what happens to the parallelogram between them.
That sentence is the whole chapter. A linear map is given by what it does to vectors, and
there is exactly one sensible way to extend it to planes and volumes.

Matrices hide this. A 3×3 matrix acts on vectors; for areas you need another matrix, for
volumes a number called the determinant, computed by a rule that looks arbitrary the first
time you see it. Here all three are the same map, applied to different grades, and the
determinant is simply the factor by which volumes grow.

**In this chapter you will learn:**

- how a linear map of vectors extends to all blades;
- why the determinant is the factor of the unit volume, and why determinants multiply;
- why the normals of a surface go wrong when you stretch it, and how planes repair them;
- a formula for the inverse that needs no elimination;
- how to find the directions and planes that a map leaves alone;
- why a bracket wobbles when it spins, and how the same calculation fits a plane to measured
  points.

## From vectors to blades

A map $F$ of vectors is **linear** if it respects sums and multiples:
$F(\mathbf{a} + \mathbf{b}) = F(\mathbf{a}) + F(\mathbf{b})$ and
$F(s\,\mathbf{a}) = s\,F(\mathbf{a})$. Rotations, reflections, stretches, shears and
projections are linear. Because every vector is a combination of basis vectors, the images
of the basis vectors determine the map completely.

What should $F$ do with the area $\mathbf{a} \wedge \mathbf{b}$? The edges of the
parallelogram become $F(\mathbf{a})$ and $F(\mathbf{b})$, so the area becomes the area
between those:

$$
F(\mathbf{a} \wedge \mathbf{b}) = F(\mathbf{a}) \wedge F(\mathbf{b})
$$

![A linear map takes the square on a and b to the parallelogram on F(a) and F(b), and the circle to an ellipse.](../images/ch15-square-and-circle.svg)

The same rule covers three and more factors. Numbers have no direction and stay what they
are, and sums are mapped term by term. A map that is extended in this way is called an **outermorphism**:
it keeps the form of outer products.

In the library, a map stores the images of the basis vectors and nothing else:

```rust
{{#include ../../../bladeworks/src/linear.rs:map}}
```

The method `apply` takes a multivector apart into blades. For each blade it takes the images
of the factors and multiplies them with `wedge`. There is no matrix multiplication in this
code, and no case for vectors, areas or volumes.

A map is made from a function, usually a closure. The constructor asks the function what it
does to each basis vector, and trusts that it is linear:

```rust
{{#include ../../code/examples/ch15_determinant.rs:maps}}
```

Read them as formulas. The stretch adds the part of $\mathbf{v}$ along $\mathbf{e}_1$ once
more, so everything becomes twice as long in this direction. The shear shifts every vector
along $\mathbf{e}_1$, by as much as it is high. The rotation and the mirror are sandwiches.
No one had to write a matrix.

```rust
{{#include ../../code/examples/ch15_determinant.rs:blades}}
```

```text
{{#include ../../code/output/ch15_determinant.txt:1:7}}
```

The shear leaves the area $\mathbf{e}_{12}$ alone. A stack of paper that is pushed sideways
keeps the area of its side. The area $\mathbf{e}_{23}$ is tilted instead.

### Not every product survives

Lines 4 and 5 show a warning. For the geometric product, $F(\mathbf{a}\mathbf{b})$ and
$F(\mathbf{a})F(\mathbf{b})$ are different. The area is right in both, but the number is
not, since the shear has changed the angle and the lengths, and with them the dot product.
The outer product asks only which vectors lie in which subspace. Every linear map respects
that. The geometric product also contains lengths and angles, and only maps that keep those
respect it. The last two lines belong to such a map, the rotation. Chapter 16 is about these
maps.

## The determinant

In space, all volumes are multiples of $I$. So the image of $I$ must be a multiple of $I$,
and the factor is the **determinant**:

$$
F(I) = \det(F)\,I
$$

It is the factor by which $F$ multiplies every volume. In the plane, $I$ is the unit area,
and the determinant is the factor for areas. If the images of the basis vectors are
$F(\mathbf{e}_1) = a\,\mathbf{e}_1 + b\,\mathbf{e}_2$ and
$F(\mathbf{e}_2) = c\,\mathbf{e}_1 + d\,\mathbf{e}_2$, then

$$
F(\mathbf{e}_{12}) = (a\,\mathbf{e}_1 + b\,\mathbf{e}_2) \wedge (c\,\mathbf{e}_1 + d\,\mathbf{e}_2) = (ad - bc)\,\mathbf{e}_{12}
$$

This is the formula for 2×2 matrices that you have seen in Chapter 3. For larger matrices,
the textbook formula is what you get by multiplying out.

Apply $G$ first and then $F$. The volume $I$ becomes $\det(G)\,I$, and then
$\det(G)\,F(I) = \det(G)\det(F)\,I$. So determinants multiply:

$$
\det(FG) = \det(F)\det(G)
$$

In linear algebra this is a theorem with a proof that fills a page. Here it says that if you
double all volumes and then triple them, they have become six times as large.

The sign of the determinant is the sign of the volume. If it is negative, the map has turned
a right hand into a left hand. If it is zero, the map has pressed space flat, and nothing
can undo that.

### The volume of a mesh

Programs for design, medicine and measurement store the surface of a body as a mesh of
triangles. Its volume is a sum: each triangle, together with the origin, makes a small
pyramid, whose volume is a sixth of the box on its three corners. It is the method that
Chapter 3 used for the area of a piece of land. Pyramids that lie outside the body come with
a negative sign, and the sum is right wherever the origin is.

```rust
{{#include ../../code/examples/ch15_determinant.rs:mesh}}
```

We send a small tetrahedron through the four maps, one after the other, and compare the
volume with the product of the determinants:

```rust
{{#include ../../code/examples/ch15_determinant.rs:chain}}
```

```text
{{#include ../../code/output/ch15_determinant.txt:9:14}}
```

After the mirror the volume is negative. Everybody who writes programs with meshes has seen
the effect. A part is mirrored to get its left-handed version, and suddenly it is displayed
inside out, or a program that computes its mass reports a negative one. The corners are in
the right places, but the triangles now turn clockwise. The determinant says when this
happens, and the remedy is to turn each triangle over:

```rust
{{#include ../../code/examples/ch15_determinant.rs:repair}}
```

```text
{{#include ../../code/output/ch15_determinant.txt:15:15}}
```

## At work: the normals of a stretched roof

A program that computes how light falls on a surface needs its normals. When an object is
stretched, it is tempting to stretch the normals too. They are vectors, after all. Look at
the result:

![When a half circle is stretched, the images of its normals are no longer perpendicular to it, but the normals of the image are.](../images/ch15-normals.svg)

The images of the normals lean too far to the side. A slope becomes flatter when it is
stretched sideways, so its normal should become *steeper*. But as an arrow, the normal is
stretched sideways itself.

A normal is a plane in disguise, as in Chapter 7. Treat it as what it is. Map the plane with
$F$, and take the dual afterwards:

```rust
{{#include ../../code/examples/ch15_determinant.rs:normals}}
```

```text
{{#include ../../code/output/ch15_determinant.txt:17:20}}
```

"Off by" is the dot product of the normal with a line in the roof, which should be zero.
Books on computer graphics give the rule "transform normals by the transpose of the inverse
matrix". The next section shows that this is the same thing. But who can remember the rule,
and who could guess it? Planes need no special rule.

## The way back

Every linear map has a partner, its **adjoint** $\overline{F}$. It is defined by the
condition that you may move the map from one side of a dot product to the other:

$$
\mathbf{a} \cdot F(\mathbf{b}) = \overline{F}(\mathbf{a}) \cdot \mathbf{b}
$$

For matrices, it is the transpose, the matrix with rows and columns exchanged. Two facts
follow. The same rule holds for the scalar products of areas and of volumes. And applied to
$I$ on both sides, it says that $F$ and $\overline{F}$ have the same determinant.

With the adjoint and duality we can undo any map whose determinant is not zero. The vector
$\mathbf{v}$ is given, and we look for its origin $F^{-1}(\mathbf{v})$. The formula is

$$
F^{-1}(\mathbf{v}) = \frac{1}{\det F}\;\overline{F}(\mathbf{v}^*)\,I
$$

In words: take the plane perpendicular to $\mathbf{v}$, send it through the adjoint, and
take the perpendicular again. Why is that right? Call the result without the fraction
$\mathbf{u} = \overline{F}(\mathbf{v}^*)\,I$, and take the dot product of $F(\mathbf{u})$
with an arbitrary vector $\mathbf{a}$:

$$
\mathbf{a} \cdot F(\mathbf{u}) = \overline{F}(\mathbf{a}) \cdot \mathbf{u} = \langle \overline{F}(\mathbf{a})\,\overline{F}(\mathbf{v}^*)\,I \rangle
$$

Only a volume can combine with $I$ to a number, so the first two factors may be joined by an
outer product. There the adjoint can be pulled out, and it acts on a volume, which only
multiplies by the determinant:

$$
\langle \overline{F}(\mathbf{a} \wedge \mathbf{v}^*)\,I \rangle = \det(F)\,\langle (\mathbf{a} \wedge \mathbf{v}^*)\,I \rangle = \det(F)\;\mathbf{a} \cdot \mathbf{v}
$$

This holds for every $\mathbf{a}$, so $F(\mathbf{u}) = \det(F)\,\mathbf{v}$, as claimed.

```rust
{{#include ../../../bladeworks/src/linear.rs:inverse}}
```

Both methods ask for a `Nondegenerate` algebra, because the adjoint uses dot products and
the inverse uses the dual. The inverse is again a `LinearMap`, so it also undoes what $F$
did to areas:

```rust
{{#include ../../code/examples/ch15_determinant.rs:inverse}}
```

```text
{{#include ../../code/output/ch15_determinant.txt:22:25}}
```

Textbooks call this formula the inverse by the *adjugate matrix*, a table of nine small
determinants with alternating signs. The nine small determinants are the components of the
images of three planes. And if you read the formula from right to left, it says how the dual
of a plane moves: $F(B)^* = \det(F)\,\overline{F}^{-1}(B^*)$. This is the rule for the
normals, the inverse of the transpose.

> [!NOTE]
> For a map of space, the formula is as good as any. For large systems it is far too slow,
> as Cramer's rule is. Programs for numerical linear algebra use elimination there.

All of these statements are tested with random maps of whole numbers, in several algebras
and for all grades:

```rust
{{#include ../../../bladeworks/src/linear.rs:laws}}
```

## Directions that stay

Most vectors change their direction under a map. The ones that do not are the key to
understanding it. If

$$
F(\mathbf{v}) = \lambda\,\mathbf{v}
$$

with a number $\lambda$, then $\mathbf{v}$ is called an **eigenvector** of $F$, and
$\lambda$ its **eigenvalue** (from German *eigen*, "own"). The stretch above has the
eigenvector $\mathbf{e}_1$ with the eigenvalue 2.

The same question can be asked for planes: when is $F(B) = \lambda B$? Take a rotation in
the plane $B$. It turns every vector of the plane, so none of them is an eigenvector, unless
it is a half turn. Textbooks then calculate with complex eigenvectors, whose eigenvalues are
$\cos\theta \pm i\sin\theta$. There is a real object that the rotation leaves alone, and it
is the plane itself, $F(B) = B$. You saw it in the last line of the first output. The axis
is an eigenvector, too, but only in space, where planes have a single normal. In four
dimensions a rotation may have no axis, but it still has its planes.

### Symmetric maps

A map is **symmetric** if it is its own adjoint,
$\mathbf{a} \cdot F(\mathbf{b}) = F(\mathbf{a}) \cdot \mathbf{b}$. Many maps of physics are
symmetric, and they are especially simple: they stretch along perpendicular axes. That the
axes are perpendicular can be shown in one line. If $\mathbf{a}$ and $\mathbf{b}$ are
eigenvectors with different eigenvalues $\lambda$ and $\mu$, then

$$
\lambda\,\mathbf{a} \cdot \mathbf{b} = F(\mathbf{a}) \cdot \mathbf{b} = \mathbf{a} \cdot F(\mathbf{b}) = \mu\,\mathbf{a} \cdot \mathbf{b}
$$

and both ends can be equal only if $\mathbf{a} \cdot \mathbf{b} = 0$.

How do we find the axes? In 1846, Carl Gustav Jacobi published a method that suits us well,
because it consists of rotations. Start with any perpendicular unit vectors. Pick two of
them, $\mathbf{a}$ and $\mathbf{b}$. The number $\mathbf{a} \cdot F(\mathbf{b})$ says how
much the map mixes them. If they were eigenvectors, it would be zero. Turn both in their
common plane, by the angle $\theta$ for which it becomes zero. A short calculation with the
turned vectors gives

$$
\tan 2\theta = \frac{2\,\mathbf{a} \cdot F(\mathbf{b})}{\mathbf{a} \cdot F(\mathbf{a}) - \mathbf{b} \cdot F(\mathbf{b})}
$$

Then take the next pair. This disturbs the earlier pairs a little, so go around again. The
mixing shrinks rapidly: each round roughly squares it, from a thousandth to a millionth to
$10^{-12}$.

```rust
{{#include ../../../bladeworks/src/linear.rs:axes}}
```

The line with `atan2` avoids a division by zero, and it chooses the smaller of the possible
angles, at most 45°, so that the frame never jumps. The rotor collects all the turns. It is
part of the result, because it says how the frame of the axes is oriented, which Volume 2
will need.

At the end, the method checks its own *answer*. If each axis really is an eigenvector,
nobody needs to ask whether the map was symmetric, or whether ten rounds were enough. A
check of this kind is cheap and covers causes that one has not thought of.

## At work: why a bracket wobbles

Throw a ball with a spin, and it turns evenly. Throw a bracket, and it wobbles, even without
any force. Its angular momentum does not lie in the plane in which it turns.

A body that turns at the rate $\Omega$, a bivector, moves each of its points with the
velocity $\mathbf{x} \rfloor \Omega$ (Chapter 8). A point with the mass $m$ has the angular
momentum $m\,\mathbf{x} \wedge (\mathbf{x} \rfloor \Omega)$. The sum over the body is a
linear map from planes to planes, its **inertia**:

$$
\mathcal{I}(\Omega) = \sum_k m_k\,\mathbf{x}_k \wedge (\mathbf{x}_k \rfloor \Omega)
$$

This is not an outermorphism. But it is made from a linear map of vectors, which says how
the mass is spread out:

$$
S(\mathbf{a}) = \sum_k m_k\,(\mathbf{a} \cdot \mathbf{x}_k)\,\mathbf{x}_k
$$

Insert $\Omega = \mathbf{a} \wedge \mathbf{b}$ into the inertia, and use the rule for
$\mathbf{x} \rfloor (\mathbf{a} \wedge \mathbf{b})$ from Chapter 7. The result is

$$
\mathcal{I}(\mathbf{a} \wedge \mathbf{b}) = S(\mathbf{a}) \wedge \mathbf{b} + \mathbf{a} \wedge S(\mathbf{b})
$$

The map $S$ is symmetric, so it has three perpendicular axes $\mathbf{a}$, $\mathbf{b}$,
$\mathbf{c}$, with the eigenvalues $s_a, s_b, s_c$. For the plane of two of them, the
formula becomes

$$
\mathcal{I}(\mathbf{a} \wedge \mathbf{b}) = (s_a + s_b)\;\mathbf{a} \wedge \mathbf{b}
$$

These are the **principal planes** of the body. If it turns in one of them, the angular
momentum lies in the same plane, and nothing wobbles. The factor is the **moment of
inertia**: the spread of the mass along one direction of the plane plus the spread along the
other. How far the mass extends *across* the plane does not matter.

The example `code/examples/ch15_inertia.rs` uses these formulas for a body made of points:

```rust
{{#include ../../code/examples/ch15_inertia.rs:spread}}
```

The bracket is a bar with an arm:

```rust
{{#include ../../code/examples/ch15_inertia.rs:bracket}}
```

```text
{{#include ../../code/output/ch15_inertia.txt:1:1}}
```

It turns in the plane $\mathbf{e}_{12}$, but its angular momentum has parts in two other
planes. If it is mounted on a shaft and driven in the plane $\mathbf{e}_{12}$, the bearings
must supply a changing torque, and the shaft shakes. Now find its principal planes:

```rust
{{#include ../../code/examples/ch15_inertia.rs:principal}}
```

```text
{{#include ../../code/output/ch15_inertia.txt:2:8}}
```

The body is stretched out along its first axis, which is close to the bar. So it is easy to
turn it *around* that axis: the smallest moment, 4.77 kg cm², belongs to the plane
perpendicular to it. A garage that balances the wheel of a car does the same calculation in
reverse. It adds small weights to the rim until the plane of the wheel is a principal plane.

The type `Inertia` in the last lines belongs to the module `mechanics` of Volume 2, which
calculates how such a body moves when nobody holds it.

## At work: a plane through measured points

Forget that the numbers were masses, and the same program solves a problem of a different
kind. A scanner has measured 500 points on a table. The table is not level, and every
measurement has a small error. Which plane is it?

The points are spread out widely along the table and very little across it. So the normal of
the table is the axis with the smallest spread:

```rust
{{#include ../../code/examples/ch15_inertia.rs:scan}}
```

```text
{{#include ../../code/output/ch15_inertia.txt:10:12}}
```

The direction is right to about two hundredths of a degree, although each single point was
off by up to two millimeters. The eigenvalue is useful as well. It says how rough the table
is, or how good the scanner.

In statistics this method is called **principal component analysis**. There, the "points"
may be anything that is described by a list of numbers, such as patients with their blood
values, and the question is in which directions the data vary the most. The algebra does not
mind, but the engine does: it reserves $2^n$ coefficients for every vector of $n$
components. For more than about ten of them, use a library for matrices, which does the same
calculation.

## Common confusions

**"Is a linear map the same as a matrix?"** A matrix is a linear map written down in a
basis. The columns of the matrix are what `LinearMap` stores. The maps in this chapter were
given by formulas, and the basis appeared only inside the library.

**"Is the inertia of a body an outermorphism?"** No. The inertia maps planes to planes, but
not by the rule $F(\mathbf{a}) \wedge F(\mathbf{b})$. Not every linear map of bivectors
comes from a map of vectors in that way. This one comes from $S$ by a different rule, with a
sum.

**"My closure was not linear. What happens?"** `from_fn` evaluates it for the basis vectors,
and returns the linear map that agrees with it there. The closure `|v| v + e1`, a shift,
does not become a shift. A translation is not a linear map of space. Chapter 17 makes it
one, in a space with one more dimension.

## Summary

- A linear map of vectors extends to all blades by
  $F(\mathbf{a} \wedge \mathbf{b}) = F(\mathbf{a}) \wedge F(\mathbf{b})$.
- The determinant is the factor for the unit volume. Determinants multiply, and a negative
  one exchanges left and right.
- Map planes, not normals. The dual of the image of a plane is its normal.
- The adjoint moves a map to the other side of a dot product. With duality it gives the
  inverse of any map whose determinant is not zero.
- Rotations have eigenplanes. Symmetric maps have perpendicular eigenvectors, and Jacobi's
  method finds them with rotors.
- The spread of the mass of a body gives its inertia. The same map fits a plane to points.

## Exercises

1. A map of the plane has $F(\mathbf{e}_1) = 2\mathbf{e}_1 + \mathbf{e}_2$ and
   $F(\mathbf{e}_2) = \mathbf{e}_1 + 2\mathbf{e}_2$. Find its determinant, its eigenvectors
   and its eigenvalues with pen and paper. How are the eigenvalues related to the
   determinant?
   *Hint:* the map treats $\mathbf{e}_1$ and $\mathbf{e}_2$ alike. Try their sum and their
   difference.

2. The projection onto a plane, $P(\mathbf{x}) = (\mathbf{x} \rfloor B)\,B^{-1}$, is a
   linear map. Find its determinant, its eigenvalues, and what it does to areas. Check with
   a program.
   *Hint:* Chapter 14 projected an area. What is the image of a volume?

3. Show that $\overline{(FG)} = \overline{G}\;\overline{F}$, and that $\overline{F}F$ is
   symmetric for every $F$.
   *Hint:* move the maps to the other side of the dot product, one at a time.

4. A body with the mass $m$ has the spread $S$ with respect to its center of mass. What is
   its spread with respect to a point that is shifted by $\mathbf{c}$? What follows for the
   moment of inertia?
   *Hint:* replace $\mathbf{x}$ by $\mathbf{x} + \mathbf{c}$. The sum of all $m\,\mathbf{x}$
   is zero. The result is known as the parallel axis theorem.

5. `apply` computes the image of a blade again for every call. Write a type that computes
   the images of all blades once, in its constructor, and compare the number of calls of
   `wedge` for a thousand multivectors.
   *Hint:* the image of a blade is the image of the blade without its last factor, times the
   image of that factor. Work through the bit patterns in increasing order.
