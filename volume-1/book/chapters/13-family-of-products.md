# Chapter 13 · A Family of Products

Open a textbook on geometric algebra, and you find a dozen products: outer, inner, left
contraction, right contraction, scalar, commutator, regressive, and more, each with its own
symbol. This looks like the confusion that one product was supposed to end.

It is less than it seems. All of them are parts of the geometric product. You multiply as
always, and then you keep only some of the terms. For a program, that means one loop with
different filters. For you, it means that the question is never "which product is right?",
but "which part of the product answers my question?"

**In this chapter you will learn:**

- which grades appear in a product of two blades;
- how the outer product, the contraction and the scalar product are selected from it;
- what the reverse and the grade involution do, and how to measure the size of a
  multivector;
- the handful of identities that are worth knowing by heart;
- how the volume of a crystal cell gives the density of iron.

## Which grades appear

Take a blade of grade $r$ and one of grade $s$, and let $m$ be the number of basis vectors
that they share. The shared ones cancel in both, so the product has the grade

$$
r + s - 2m
$$

The number $m$ can be anything from 0 to the smaller of the two grades. So the product of a
multivector of grade $r$ and one of grade $s$ can contain the grades

$$
r + s, \quad r + s - 2, \quad r + s - 4, \quad \dots, \quad |r - s|
$$

in steps of two. Two vectors give the grades 2 and 0: the area and the number of Chapter 4.
A vector and a bivector give 3 and 1: the volume and the contraction of Chapter 7. Now you
see that these were not special cases.

The two ends of the list have the clearest meaning. The highest grade $r + s$ comes from
terms with *nothing* in common. It combines two subspaces into a bigger one. The lowest
grade comes from terms where the smaller one is *completely* contained in the larger, and is
taken out of it. What lies between, for example the grade 2 in the product of two bivectors,
is a mixture: a part is shared, a part is not.

## Three filters

This suggests three products, and the engine of Chapter 12 has already prepared a place for
them. The parameter `keep` receives the grades of both factors and of the result:

```rust
impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// The outer product: the part of the product where the grades add up.
    pub fn wedge(self, rhs: Self) -> Self {
        self.product(rhs, |r, s, k| k == r + s)
    }

    /// The left contraction `A ⌋ B`: what is left of `B` when `A` is taken out.
    pub fn contract(self, rhs: Self) -> Self {
        self.product(rhs, |r, s, k| k + r == s)
    }

    /// The scalar product: the number in the geometric product.
    pub fn scalar_product(self, rhs: Self) -> T {
        self.product(rhs, |_, _, k| k == 0).scalar()
    }
}
```

- The **outer product** $A \wedge B$ keeps the terms in which the grades add up. For vectors
  it is the oriented area of Chapter 3, and for three vectors the volume. If two factors
  share a direction, the result is zero.
- The **contraction** $A \rfloor B$ keeps the terms whose grade is $s - r$. Read it like
  this: $A$ is taken out of $B$. What remains is the part of $B$ that is perpendicular to
  $A$. If $A$ has a higher grade than $B$, there is nothing to keep, and the result is zero.
- The **scalar product** $\langle AB \rangle$ keeps the number. For two vectors it is the
  dot product, and for two multivectors of the same grade it plays the same role.

The program `code/examples/ch13_identities.rs` applies all of them to a vector and a plane:

```rust
let [e1, e2, e3] = [0, 1, 2].map(M::basis);
let a = e1 + e2 * 2;
let plane = e1 * e2 * 3 + e2 * e3;
println!("a = {a}, B = {plane}");
println!("a B     = {}", a * plane);
println!("a ∧ B   = {}", a.wedge(plane));
println!("a ⌋ B   = {}", a.contract(plane));
println!("B ⌋ a   = {}", plane.contract(a));
println!("⟨B B⟩   = {}", plane.scalar_product(plane));
```

```text
a = e1 + 2 e2, B = 3 e12 + e23
a B     = -6 e1 + 3 e2 + 2 e3 + e123
a ∧ B   = e123
a ⌋ B   = -6 e1 + 3 e2 + 2 e3
B ⌋ a   = 0
⟨B B⟩   = -10
```

The second line is the sum of the third and the fourth. That is true for every vector
$\mathbf{a}$ and every multivector $M$:

$$
\mathbf{a}M = \mathbf{a} \rfloor M + \mathbf{a} \wedge M
$$

because a vector shares either one direction with a blade or none. For a bivector on the
left, a third part would appear.

> [!NOTE]
> Many books write a dot for a symmetric *inner product*, which keeps the grade $|r - s|$.
> It gives the same as the contraction when $r \le s$, and something else when $r > s$ or
> when a number is involved. The contraction needs fewer exceptions in the identities below,
> so this course uses it.

## Two ways to change signs

The **reverse** writes each product backward. We met it in Chapter 5, and rotors need it.
For a blade of grade $k$, sorting the reversed factors takes $k(k-1)/2$ swaps, which gives
the pattern $+, +, -, -$.

The **grade involution** $\widehat{M}$ replaces each vector by its opposite. A blade with an
odd number of factors changes its sign, and one with an even number does not: $+, -, +, -$.

```rust
/// Every product written backward: `(A B)~ = B~ A~`.
pub fn reverse(self) -> Self {
    self.map(|blade, x| if blade.reverse_sign() == 1 { x } else { -x })
}

/// Every vector replaced by its opposite: odd grades change sign.
pub fn involute(self) -> Self {
    self.map(|blade, x| if blade.grade() % 2 == 0 { x } else { -x })
}

/// The number in `A Ã`: in a Euclidean algebra, the square of the size.
pub fn norm_squared(self) -> T {
    self.scalar_product(self.reverse())
}
```

Both are compatible with the product, in two different ways:

$$
\widetilde{(AB)} = \widetilde{B}\thinspace \widetilde{A}, \qquad \widehat{(AB)} = \widehat{A}\thinspace \widehat{B}
$$

The first turns the order around, as writing backward must. Both formulas follow from the
definition with vectors, without any calculation.

The involution explains the minus sign in the mirror formula of Chapter 6. A vector is
reflected by $-\mathbf{n}\mathbf{a}\mathbf{n}^{-1}$, a bivector by
$+\mathbf{n}B\mathbf{n}^{-1}$. With the involution one formula covers everything,
$\mathbf{n}\widehat{M}\mathbf{n}^{-1}$.

The program shows both on a multivector that has all grades:

```rust
let m = (M::from(2) + a) * (M::from(1) + plane);
println!("\nM       = {m}");
for grade in 0..=3 {
    println!("⟨M⟩{grade}    = {}", m.grade(grade));
}
println!("M~      = {}", m.reverse());
println!("M^      = {}", m.involute());
println!("⟨M M~⟩  = {}", m.norm_squared());
```

```text
M       = 2 - 5 e1 + 5 e2 + 2 e3 + 6 e12 + 2 e23 + e123
⟨M⟩0    = 2
⟨M⟩1    = -5 e1 + 5 e2 + 2 e3
⟨M⟩2    = 6 e12 + 2 e23
⟨M⟩3    = e123
M~      = 2 - 5 e1 + 5 e2 + 2 e3 - 6 e12 - 2 e23 - e123
M^      = 2 + 5 e1 - 5 e2 - 2 e3 + 6 e12 + 2 e23 - e123
⟨M M~⟩  = 99
```

### How big is a multivector?

The last line is $\langle M\widetilde{M} \rangle$. The reverse has given each blade the sign
that makes its square positive, if all basis vectors square to 1. So the result is the sum
of the squares of all coefficients: here $4 + 25 + 25 + 4 + 36 + 4 + 1 = 99$. Its square
root is the size of the multivector. For a vector this is the length, for a bivector the
area.

In algebras with negative or zero squares, the number can be negative, or zero for something
that is not zero. This is not a defect. The interval of a light ray *is* zero.

For vectors and rotors the size of a product is the product of the sizes. For general
multivectors it is not, so do not rely on it.

## Identities worth knowing

There are hundreds of identities in the literature. These are the ones the rest of the
course uses:

| Identity | Holds for | Use |
|---|---|---|
| $\mathbf{a}M = \mathbf{a} \rfloor M + \mathbf{a} \wedge M$ | vector, any | split a product |
| $\mathbf{a} \rfloor M = \frac12(\mathbf{a}M - \widehat{M}\mathbf{a})$ | vector, any | compute with full products only |
| $\mathbf{a} \wedge M = \frac12(\mathbf{a}M + \widehat{M}\mathbf{a})$ | vector, any | the same |
| $(A \wedge B) \wedge C = A \wedge (B \wedge C)$ | any | no brackets needed |
| $(A \wedge B) \rfloor C = A \rfloor (B \rfloor C)$ | any | take out one after the other |
| $\mathbf{a} \rfloor (\mathbf{b} \wedge \mathbf{c}) = (\mathbf{a} \cdot \mathbf{b})\thinspace \mathbf{c} - (\mathbf{a} \cdot \mathbf{c})\thinspace \mathbf{b}$ | vectors | replaces $\mathbf{a} \times (\mathbf{b} \times \mathbf{c})$ |
| $\langle AB \rangle = \langle BA \rangle$ | any | move factors around |
| $\langle ABC \rangle = \langle CAB \rangle$ | any | the same, for longer products |

The last two deserve attention, because they do so much work. The full product does not
commute, but its *number part* does not notice. A number appears only where two equal blades
meet, and a blade commutes with itself. From $\langle AB \rangle = \langle BA \rangle$ it
follows that in $\langle ABC \dots \rangle$ the last factor may be moved to the front.
Volume 2 derives the equations of motion of a spinning body with this rule and little else.

The table contains a trap for people who come from vector calculus. The cross product with a
cross product has a minus sign compared to the row with the contraction. If you translate a
formula, test it with basis vectors.

Four of the rows were among the laws tested in Chapter 12. Look at the function there again:
now you can read every line. A second function in `multivector.rs` checks the others, in
every algebra of the library and in whole numbers. The equations with a $\frac12$ are
multiplied by 2:

```rust
/// Checks the identities of Chapter 13; both sides are doubled to avoid halves.
fn check_identities<A: Algebra>() {
    let mut random = Random::new(23);
    for _ in 0..20 {
        let [m, n, p] = std::array::from_fn(|_| digits::<A>(&mut random));
        let [a, b, c] = [m, n, p].map(|x| x.grade(1));
        assert_eq!(a.contract(m) * 2, a * m - m.involute() * a);
        assert_eq!(a.wedge(m) * 2, a * m + m.involute() * a);
        assert_eq!(a.contract(b.wedge(c)), {
            c * a.scalar_product(b) - b * a.scalar_product(c)
        });
        assert_eq!((m * n * p).scalar(), (p * m * n).scalar());

        let (r, s) = (m.grade(2), n.grade(2));
        assert_eq!(r.bracket(s), r.bracket(s).grade(2));
    }
}

#[test]
fn identities_hold_in_every_algebra() {
    check_identities::<G2>();
    check_identities::<G3>();
    check_identities::<Pga2>();
    check_identities::<Pga3>();
    check_identities::<Sta>();
    check_identities::<Cga3>();
}
```

The last line belongs to the next section.

### The commutator

There is one more product that this course uses, for bivectors only. Half of the difference
between $AB$ and $BA$ is the **commutator product**:

$$
A \times B = \frac12(AB - BA)
$$

Two basis bivectors share either both directions, one, or none. If they share both or none,
they commute. So the commutator consists of the terms that share *one*, and has grade 2: in
space, the commutator of two planes is a plane. It tells how much the order of two small
rotations matters (Exercise 3 of Chapter 8), and in Volume 2 it describes how a spinning
body wobbles.

> [!WARNING]
> The symbol is that of the cross product, and the two are related by a sign. For planes
> $A = I\mathbf{a}$ and $B = I\mathbf{b}$ in space,
> $A \times B = -I(\mathbf{a} \times \mathbf{b})$. This course uses $\times$ between
> bivectors only for the commutator.

The library's method is called `bracket` and returns $AB - BA$ without the half, because
whole numbers cannot be halved.

## At work: the density of iron

The outer product of $n$ vectors in $n$ dimensions is a number times $I$, and the number is
the volume of the slanted box on the vectors, with a sign for the orientation. In linear
algebra it is called the **determinant** of the matrix that has the vectors as its columns.
The usual definition of the determinant is a formula with many signs that students learn by
heart. Here it is a consequence: multiply out, sort, count swaps.

```rust
// Three vectors with whole coordinates: their volume is a determinant.
let [u, v, w] =
    [[2, 0, 1], [1, 3, 0], [0, 1, 4]].map(|[x, y, z]| e1 * x + e2 * y + e3 * z);
println!("\nu ∧ v ∧ w = {}", u.wedge(v).wedge(w));
```

```text
u ∧ v ∧ w = 25 e123
```

A volume of this kind connects two worlds. In a crystal of iron the atoms sit at the corners
and in the centers of cubes. X-rays show that the side of a cube is 2.8665 ten-millionths of
a millimeter. How dense is iron?

We need the volume that belongs to *one* atom. Go from an atom to three of its nearest
neighbors, those in the centers of the adjacent cubes. The slanted box on these three
vectors, repeated again and again, fills the crystal and contains one atom each time. Such a
box is called a primitive cell:

```rust
// Iron: the edges from an atom to its neighbors, in halves of the cube's side.
let edges = [[-1, 1, 1], [1, -1, 1], [1, 1, -1]];
let [p, q, r] = edges.map(|[x, y, z]| e1 * x + e2 * y + e3 * z);
let cell = p.wedge(q).wedge(r);
println!("\ncell      = {cell}");
// The cube's side in centimeters, and the mass of one atom in grams.
let (side, mass): (f64, f64) = (2.8665e-8, 55.845 * 1.66054e-24);
let volume = 4.0 * (side / 2.0).powi(3);
println!("density   = {:.2} g/cm³", mass / volume);
```

```text
cell      = 4 e123
density   = 7.87 g/cm³
```

In units of half the side, the volume is 4, which is half of the cube's $2^3 = 8$. That is
right, because each cube holds two atoms: one in the center, and eight at the corners that
are shared by eight cubes each. The mass of an iron atom divided by this volume gives 7.87
g/cm³, and that is what a scale and a measuring cylinder say.

## What breaks when a square is zero

One warning for the chapters ahead. In projective algebras one basis vector squares to 0,
and then the number part of a product can vanish although the factors are not zero:

```rust
// With a basis vector that squares to 0, products can vanish.
let [e0, e1] = [0, 1].map(Multivector::<Pga3, i64>::basis);
println!("\n(e0 e1)(e0 e1) = {}", (e0 * e1) * (e0 * e1));
println!("e0 ⌋ (e0 ∧ e1) = {}", e0.contract(e0.wedge(e1)));
```

```text
(e0 e1)(e0 e1) = 0
e0 ⌋ (e0 ∧ e1) = 0
```

Taking $\mathbf{e}_0$ out of the plane $\mathbf{e}_0 \wedge \mathbf{e}_1$ should leave
$\mathbf{e}_1$, but the contraction knows directions only through their squares. All
identities above still hold. What fails is the reading of $A \rfloor B$ as "the part of $B$
perpendicular to $A$". Chapter 14 introduces a duality that does not depend on squares, and
Chapter 17 uses it.

## Common confusions

**"Is the contraction symmetric?"** No. $\mathbf{a} \rfloor B$ is a vector, and
$B \rfloor \mathbf{a}$ is zero, as the example shows: a plane cannot be taken out of a line.
There is also a *right* contraction that mirrors everything. By the reverse it can be
expressed with the left one.

**"Why not operators for all of them?"** Rust has a limited set of operators, each with a
fixed precedence that suits arithmetic and not our products. One operator for the main
product, and words for the others, can be read without a table.

**"Which products are basic?"** Only the geometric product is associative *and* can be
inverted. All others can be obtained from it. The reverse is not true: from the outer
product alone you cannot get lengths.

## Summary

- The product of grades $r$ and $s$ contains the grades $|r - s|, \dots, r + s$ in steps of
  two.
- The outer product keeps the grade $r + s$, the contraction $s - r$, the scalar product 0.
- The reverse turns products around, and the involution changes the sign of vectors.
  $\langle M\widetilde{M} \rangle$ is the square of the size.
- A vector's product with anything is a contraction plus an outer product. In a scalar part,
  factors can be moved around in a circle.
- The determinant is the outer product of the columns.
- The commutator of two bivectors is a bivector.

## Exercises

1. Which grades can the product of two bivectors have in space? In four dimensions? Give an
   example for each.
   *Hint:* how many directions can two planes share, and how many directions are there in
   total?

2. Prove $\langle AB \rangle = \langle BA \rangle$ for basis blades, and explain why this
   proves it for all multivectors.
   *Hint:* when is the XOR of two bit patterns zero? Both sides are linear in $A$ and in
   $B$.

3. Solve the system $x\thinspace \mathbf{a} + y\thinspace \mathbf{b} + z\thinspace \mathbf{c} = \mathbf{d}$ for $x$
   with outer products, and write the function for `Multivector<G3, i64>` that returns
   numerator and denominator.
   *Hint:* take the outer product of both sides with $\mathbf{b} \wedge \mathbf{c}$.

4. Aluminum has atoms at the corners and in the *middles of the faces* of cubes with a side
   of 4.0495 ten-millionths of a millimeter. An atom weighs 26.98 units. Find the density.
   *Hint:* the edges of the primitive cell are $(0, 1, 1)$, $(1, 0, 1)$ and $(1, 1, 0)$ in
   halves of the side. The measured value is 2.70 g/cm³.

5. Find a multivector $M$ of the plane for which the size of $MM$ is not the square of the
   size of $M$. Then find out with a program whether it can also be smaller.
   *Hint:* try $1 + \mathbf{e}_1$, and then think of $(1 + \mathbf{e}_1)(1 - \mathbf{e}_1)$.
