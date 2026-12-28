# Chapter 14 · Subspaces: Duality, Meet and Join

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
type Whole = Multivector<G3, i64>;
let [e1, e2, e3] = [0, 1, 2].map(Whole::basis);
let (a, b) = (e1 + e3, e2 + e3);
let plane = a.wedge(b);
println!("A = a ∧ b            = {plane}");
println!("(a + b) ∧ (a - b)    = {}", (a + b).wedge(a - b));
println!("(2a - 3b) ∧ A        = {}", (a * 2 - b * 3).wedge(plane));
println!("e1 ∧ A               = {}", e1.wedge(plane));
println!("normal n = A*        = {}", plane.dual());
println!("n ⌋ A                = {}", plane.dual().contract(plane));
```

```text
A = a ∧ b            = e12 + e13 - e23
(a + b) ∧ (a - b)    = -2 e12 - 2 e13 + 2 e23
(2a - 3b) ∧ A        = 0
e1 ∧ A               = -e123
normal n = A*        = -e1 - e2 + e3
n ⌋ A                = 0
```

The second blade is $-2$ times the first. It is the same plane, but the parallelogram is
twice as large and turns the other way. So a blade says a little more than which subspace is
meant. It has a **weight**, its size, and an **orientation**, its sign. If you only care
about the subspace, ignore both.

> [!WARNING]
> Not every bivector is a blade. In four dimensions, no plane belongs to
> $B = \mathbf{e} _{12} + \mathbf{e} _{34}$: it is the sum of two areas that share no
> direction. The test is $B \wedge B$, which is zero for every bivector that is a blade, and
> here it is $2\thinspace \mathbf{e} _{1234}$. In space the problem does not arise, because there is
> no room for a grade 4.

## Everything perpendicular

In Chapter 7, multiplying a plane by the unit volume gave its normal. That works for
subspaces of any dimension. The **dual** of $A$ is

$$
A^* = A\thinspace I^{-1}
$$

If $A$ has grade $k$ in $n$ dimensions, its dual has grade $n - k$. The factors that $A$
contains cancel against those of $I$, and what remains is the subspace of everything
perpendicular to $A$. In space, the dual of a plane is its normal, and the dual of
$\mathbf{a} \wedge \mathbf{b}$ is the cross product.

The proof that the dual is perpendicular is short, and it gives us a tool. All of $A$ is
contained in $I$, so the product with $I^{-1}$ is a contraction, $A^\ast = A \rfloor I^{-1}$.
Chapter 13 had the rule $(A \wedge B) \rfloor C = A \rfloor (B \rfloor C)$. Put
$C = I^{-1}$:

$$
(A \wedge B)^* = A \rfloor B^*
$$

Dualizing exchanges the two products. In particular, $\mathbf{x} \wedge A = 0$ holds exactly
if $\mathbf{x} \rfloor A^\ast = 0$. In words: being contained in $A$ and being perpendicular to
$A^\ast$ are the same thing. The exchange works in the other direction too:

$$
(A \rfloor B)^* = A \wedge B^*
$$

The code needs the inverse of $I$. In the algebras we use, $I^2$ is $1$ or $-1$, so $I^{-1}$
is $I$ or $-I$:

```rust
impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// The product `I` of all basis vectors.
    pub fn unit_volume() -> Self {
        Self::term(volume_blade::<A>(), T::ONE)
    }
}

impl<A: Nondegenerate, T: Scalar> Multivector<A, T> {
    /// The dual `A I⁻¹`: for a blade, everything perpendicular to it.
    pub fn dual(self) -> Self {
        let volume = Self::unit_volume();
        // I² is 1 or -1, so I⁻¹ = I² I.
        self * volume * (volume * volume).scalar()
    }

    /// The multivector whose dual this is: `A I`.
    pub fn undual(self) -> Self {
        self * Self::unit_volume()
    }
}
```

Dualizing twice gives $A\thinspace I^{-2}$, which is $A$ or $-A$, depending on the algebra. Nobody
should have to remember which. So the library has two functions, and `undual` always takes
back what `dual` did.

### When there is no dual

$I^{-1}$ exists only if no basis vector squares to 0. The projective algebras of Chapters 17
and 18 have such a vector, and there $I^2 = 0$. A function could return an `Option` for this
case. But whether the dual exists does not depend on the multivector. It depends on the *algebra*,
which is known when the program is compiled. So the type system can settle it:

```rust
/// An algebra in which no basis vector squares to 0.
///
/// Only there does the unit volume have an inverse, and only there is a [dual] the
/// subspace of everything perpendicular.
///
/// [dual]: Multivector::dual
pub trait Nondegenerate: Algebra {}

impl Nondegenerate for G2 {}
impl Nondegenerate for G3 {}
impl Nondegenerate for Sta {}
impl Nondegenerate for Cga3 {}
```

A trait without methods is called a **marker trait**. It adds nothing that a type can *do*.
It records a fact *about* the type, and an `impl` block can ask for the fact, as in
`impl<A: Nondegenerate, …>` above. Using the dual in the wrong algebra is now an error with
a clear reason:

```rust
//! Projective space has a basis vector with the square 0, and so no dual.

use bladeworks::Multivector;
use bladeworks::algebra::Pga3;

pub fn perpendicular(plane: Multivector<Pga3>) -> Multivector<Pga3> {
    plane.dual()
}
```

```text
error[E0599]: the method `dual` exists for struct `Multivector<Pga3>`, but its trait bounds were not satisfied
 --> compile_fail/ch14_dual_needs_squares.rs:8:11
  |
8 |     plane.dual()
  |           ^^^^ method cannot be called on `Multivector<Pga3>` due to unsatisfied trait bounds
  |
  = note: the following trait bounds were not satisfied:
          `Pga3: Nondegenerate`
```

For such algebras there is a replacement that uses no squares at all. The **complement** of
a basis blade consists of the missing factors, with the sign that makes

$$
A \wedge \overline{A} = I
$$

For $\mathbf{e}_1$ in space this is $\mathbf{e} _{23}$, and for $\mathbf{e}_2$ it is
$-\mathbf{e} _{13}$. Up to a sign, complement and dual are the same if all squares are $1$ or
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
(\mathbf{a} \wedge \mathbf{c}) \vee (\mathbf{c} \wedge \mathbf{b}) = [\mathbf{a} \wedge \mathbf{c} \wedge \mathbf{b}]\thinspace \mathbf{c}
$$

The brackets mean the number in front of $I$. The common line appears, multiplied by the
volume that all three directions span.

The library computes the meet with complements, so that it works in every algebra:

```rust
impl<A: Algebra, T: Scalar> Multivector<A, T> {
    /// The missing factors: `a ∧ a.complement()` is `I` for every basis blade `a`.
    ///
    /// Unlike the dual, it asks for no squares and exists in every algebra.
    pub fn complement(self) -> Self {
        self.exchange(|blade, missing| blade.order_sign(missing))
    }

    /// The multivector whose complement this is.
    pub fn uncomplement(self) -> Self {
        self.exchange(|missing, blade| blade.order_sign(missing))
    }

    /// Replaces every blade by the blade of the missing factors, with a sign.
    fn exchange(self, sign: impl Fn(Blade, Blade) -> i8) -> Self {
        self.terms()
            .map(|(blade, x)| {
                let other = volume_blade::<A>().symmetric_difference(blade);
                (other, if sign(blade, other) == 1 { x } else { -x })
            })
            .collect()
    }

    /// The product `A ∨ B`: the outer product of the complements, translated back.
    ///
    /// For two subspaces that together span the whole space, this is their
    /// intersection. If they do not, it is zero.
    pub fn vee(self, rhs: Self) -> Self {
        self.complement().wedge(rhs.complement()).uncomplement()
    }
}
```

Both directions of the translation do the same, except for the sign, so they share the
private method `exchange` and give it a closure for the part that differs. That this
function agrees with the formula above is checked in whole numbers, together with the
exchange rules:

```rust
fn check_duals<A: Nondegenerate>() {
    let mut random = Random::new(31);
    for _ in 0..20 {
        let [a, b] = std::array::from_fn(|_| digits::<A>(&mut random));
        assert_eq!(a.dual().undual(), a);
        assert_eq!(a.wedge(b).dual(), a.contract(b.dual()));
        assert_eq!(a.contract(b).dual(), a.wedge(b.dual()));
        // The meet, with squares and without.
        assert_eq!(a.vee(b), b.dual().contract(a));
        assert_eq!(a.vee(b).dual(), b.dual().wedge(a.dual()));
    }
}

#[test]
fn duality_exchanges_the_products() {
    check_duals::<G2>();
    check_duals::<G3>();
    check_duals::<Sta>();
    check_duals::<Cga3>();
}
```

Now cut the plane from the first example with the floor:

```rust
let floor = e1.wedge(e2);
let line = plane.vee(floor);
println!("\nL = A ∨ floor        = {line}");
println!(
    "L ∧ A, L ∧ floor     = {}, {}",
    line.wedge(plane),
    line.wedge(floor)
);
println!("floor ∨ A            = {}", floor.vee(plane));
println!("A ∨ 2A               = {}", plane.vee(plane * 2));
```

```text
L = A ∨ floor        = -e1 + e2
L ∧ A, L ∧ floor     = 0, 0
floor ∨ A            = e1 - e2
A ∨ 2A               = 0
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
/// Methods that measure sizes. They expect an algebra with positive squares.
impl<A: Algebra> Multivector<A> {
    /// The size `√⟨M M̃⟩`: a length, an area, a volume.
    pub fn norm(self) -> f64 {
        self.norm_squared().abs().sqrt()
    }

    /// The same blade with size 1, or `None` if the size is zero.
    pub fn normalized(self) -> Option<Self> {
        let norm = self.norm();
        (norm > 0.0).then(|| self * (1.0 / norm))
    }

    /// Perpendicular vectors with this blade as their product.
    ///
    /// `None` for zero and for numbers, which have no factors.
    pub fn factors(self) -> Option<Vec<Self>> {
        // The basis blade that the subspace resembles most.
        let (nearest, _) = self
            .terms()
            .max_by(|(_, x), (_, y)| x.abs().total_cmp(&y.abs()))?;
        let mut rest = self;
        let mut factors = Vec::new();
        for index in nearest.factors().skip(1) {
            // The shadow of a basis vector lies in the blade: take it out.
            let shadow = Self::basis(index).along(rest)?;
            rest = shadow.inverse()?.contract(rest);
            factors.push(shadow);
        }
        factors.push(rest);
        (nearest.grade() > 0).then_some(factors)
    }
}
```

The idea of `factors` is simple. Take the basis blade with the largest coefficient; the
subspace resembles it most. Project one of its basis vectors into the subspace. The shadow
is a vector that lies in the subspace, so it can be a factor. Then take it out by a
contraction, which leaves everything in the subspace that is perpendicular to it. Repeat
until one vector is left. In linear algebra, making vectors perpendicular one after the
other is known as the Gram–Schmidt method. The method `along` is explained in the next
section.

```rust
impl<A: Algebra> Multivector<A> {
    /// The smallest subspace that contains both blades, as a blade of size 1.
    ///
    /// `None` if a blade is zero, or if `rhs` is a number, which has no directions. A
    /// direction counts as new if it leaves the other subspace at an angle whose
    /// sine is larger than `tolerance`.
    pub fn join(self, rhs: Self, tolerance: f64) -> Option<Self> {
        let directions = rhs.factors()?;
        directions
            .into_iter()
            .try_fold(self.normalized()?, |joined, direction| {
                let new = direction.normalized()?.across(joined)?;
                if new.norm() > tolerance {
                    joined.wedge(new).normalized()
                } else {
                    Some(joined)
                }
            })
    }

    /// The subspace that both blades share, also when they do not span the space.
    ///
    /// A number means that they share nothing but the origin.
    pub fn meet(self, rhs: Self, tolerance: f64) -> Option<Self> {
        // The formula for the whole space, with the join in the role of `I`.
        let whole = self.join(rhs, tolerance)?;
        Some(rhs.contract(whole.inverse()?).contract(self))
    }
}
```

The method `try_fold` is a `fold` whose steps can fail: as soon as one of them returns
`None`, the whole fold does. It replaces a loop with a `?` inside.

Both functions have a parameter that the formulas did not have: `tolerance`. It cannot be
avoided. Here are two planes that differ by a tilt of $10^{-9}$, about the angle of a hair
seen from a distance of 70 km:

```rust
// Two planes that differ by a tilt of 10⁻⁹.
type M = Multivector<G3>;
let [e1, e2, e3] = [0, 1, 2].map(M::basis);
let (flat, tilted) = (e1.wedge(e2), e1.wedge(e2 + e3 * 1e-9));
for tolerance in [1e-6, 1e-12] {
    let shared = flat.meet(tilted, tolerance).and_then(M::normalized);
    let shared = shared.ok_or("a plane is zero")?;
    println!("tolerance {tolerance:e}: they share {shared:.1}");
}
```

```text
tolerance 1e-6: they share 1.0 e12
tolerance 1e-12: they share 1.0 e1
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
P_B(\mathbf{a}) = (\mathbf{a} \rfloor B)\thinspace B^{-1}
$$

The contraction takes $\mathbf{a}$ out of $B$, and only the part of $\mathbf{a}$ inside $B$
matters for that. Dividing by $B$ puts it back. The inverse of a blade is found as for a
vector: $B\widetilde{B}$ is a number, so $B^{-1} = \widetilde{B}/(B\widetilde{B})$.

```rust
impl<A: Algebra, T: Real> Multivector<A, T> {
    /// The inverse `M̃ / (M M̃)` of a blade or of a product of vectors.
    ///
    /// `None` if `M M̃` is zero, or if it is not a number up to rounding errors.
    pub fn inverse(self) -> Option<Self> {
        let product = self * self.reverse();
        let number = product.scalar();
        let rest = product - Self::from(number);
        // How large the rounding errors of a sum of squares can be.
        let errors = |m: Self| {
            m.terms().fold(T::ZERO, |sum, (_, x)| sum + x * x) * T::from(1e-12)
        };
        let limit = errors(self);
        let is_number = rest.terms().all(|(_, x)| -limit <= x && x <= limit);
        // Blades whose square is zero have no part in the number.
        let counts = |&(b, _): &(Blade, T)| blade_product::<A>(b, b).0 != 0;
        let tiny = errors(self.terms().filter(counts).collect());
        let is_large = number > tiny || number < -tiny;
        (is_number && is_large).then(|| self.reverse() * (T::ONE / number))
    }

    /// The part inside a blade `B`, its projection: `(A ⌋ B) ⌋ B⁻¹`.
    pub fn along(self, blade: Self) -> Option<Self> {
        Some(self.contract(blade).contract(blade.inverse()?))
    }

    /// The rest, `A - A.along(B)`. For a vector, the part perpendicular to `B`.
    pub fn across(self, blade: Self) -> Option<Self> {
        Some(self - self.along(blade)?)
    }
}
```

`inverse` works whenever $M\widetilde{M}$ is a number, as it is for blades and for products
of vectors, and refuses everything else. A sum such as $1 + \mathbf{e}_1$ may have an
inverse or not (this one does not), but the formula with the reverse would give a wrong
answer for it.

The formula projects not only vectors. A blade can be projected onto a blade, and the result
is its shadow:

```rust
let x = e1 * 3.0 + e2 + e3 * 2.0;
let plane = (e1 + e3).wedge(e2 + e3);
let along = x.along(plane).ok_or("the plane is zero")?;
let across = x.across(plane).ok_or("the plane is zero")?;
println!("\nx = {x} = ({along:.3}) + ({across:.3})");
// The shadow of the floor on the plane is a smaller area.
let shadow = e1.wedge(e2).along(plane).ok_or("the plane is zero")?;
println!("shadow of e12: {shadow:.3}, size {:.3}", shadow.norm());
```

```text
x = 3 e1 + e2 + 2 e3 = (2.333 e1 + 0.333 e2 + 2.667 e3) + (0.667 e1 + 0.667 e2 - 0.667 e3)
shadow of e12: 0.333 e12 + 0.333 e13 - 0.333 e23, size 0.577
```

The unit area of the floor casts a shadow of size $0.577$ on the slanted plane. That is
$1/\sqrt3$, the cosine of the angle between the planes. The same number would follow from
the normals. But this way you get the shadow itself, as an oriented area, and it works in
any number of dimensions.

## At work: how X-rays see a crystal

The density of iron in Chapter 13 used a number that fell from the sky: the side of iron's
cube, measured with X-rays. A camera cannot see atoms. What can X-rays do that light cannot?

The atoms of a crystal sit at the positions
$i\thinspace \mathbf{a}_1 + j\thinspace \mathbf{a}_2 + k\thinspace \mathbf{a}_3$, with whole numbers $i, j, k$ and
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
\mathbf{b}_1 = (\mathbf{a}_2 \wedge \mathbf{a}_3)\thinspace (\mathbf{a}_1 \wedge \mathbf{a}_2 \wedge \mathbf{a}_3)^{-1}
$$

Dividing by the volume of the cell makes the first product 1. With $\mathbf{b}_2$ and
$\mathbf{b}_3$, found in the same way, these vectors are the **reciprocal frame**. Many
books write them as $\mathbf{a}^1, \mathbf{a}^2, \mathbf{a}^3$, with the index at the top.

```rust
/// The reciprocal frame: vectors `bᵢ` in the same subspace with `bᵢ · aⱼ = 1` for
/// `i = j` and 0 otherwise.
///
/// `None` if the given vectors are linearly dependent.
pub fn reciprocal_frame<A: Algebra, T: Real, const N: usize>(
    vectors: [Multivector<A, T>; N],
) -> Option<[Multivector<A, T>; N]> {
    let one = Multivector::from(T::ONE);
    let volume = vectors.into_iter().fold(one, Multivector::wedge);
    let inverse = volume.inverse()?;
    Some(std::array::from_fn(|i| {
        // The outer product of all the others, with `aᵢ` moved to the front.
        let (before, after) = (&vectors[..i], &vectors[i + 1..]);
        let others = before.iter().chain(after).copied();
        let sign = if i % 2 == 0 { one } else { -one };
        others.fold(sign, Multivector::wedge).contract(inverse)
    }))
}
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
// The edges of iron's primitive cell; lengths in ångströms (10⁻¹⁰ m).
let half = 2.8665 / 2.0;
let cell = [[-1.0, 1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, -1.0]]
    .map(|[x, y, z]| (e1 * x + e2 * y + e3 * z) * half);
let reciprocal = reciprocal_frame(cell).ok_or("the cell is flat")?;
println!("\nedge b1              = {:.4}", cell[0]);
println!("reciprocal of b1     = {:.4}", reciprocal[0]);
let products = cell.map(|edge| edge.scalar_product(reciprocal[0]));
println!("products with edges  = {products:.1?}");
```

```text
edge b1              = -1.4332 e1 + 1.4332 e2 + 1.4332 e3
reciprocal of b1     = 0.3489 e2 + 0.3489 e3
products with edges  = [1.0, 0.0, 0.0]
```

X-rays have wavelengths of about the size of an atom. Each plane of atoms reflects a little
of a beam, like a weak mirror. The reflections from two neighboring planes have traveled
paths that differ by $2d\sin\alpha$, where $d$ is the distance of the planes and $\alpha$
the angle between beam and plane. If the difference is one wavelength, all the weak
reflections add up to a strong one. This is **Bragg's law**. The beam is then turned by
$2\alpha$:

```rust
let spacing = 1.0 / reciprocal[0].norm();
let wavelength = 1.5406; // the X-rays of a copper tube
let angle = 2.0 * (wavelength / (2.0 * spacing)).asin().to_degrees();
println!("distance of planes   = {spacing:.4} Å");
println!("X-rays turned by     = {angle:.2}°");
```

```text
distance of planes   = 2.0269 Å
X-rays turned by     = 44.67°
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
x\thinspace \mathbf{a} + y\thinspace \mathbf{b} + z\thinspace \mathbf{c} = \mathbf{d}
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
/// The volume of the box on three vectors, with its sign.
fn volume([a, b, c]: [Whole; 3]) -> i64 {
    a.wedge(b).wedge(c).dual().scalar()
}

/// Numerators and common denominator of the solution of `x a + y b + z c = d`.
fn solve([a, b, c]: [Whole; 3], d: Whole) -> ([i64; 3], i64) {
    let numerators = [[d, b, c], [a, d, c], [a, b, d]].map(volume);
    (numerators, volume([a, b, c]))
}
```

```rust
let [red, green, blue] = [[90, 20, 5], [25, 80, 15], [10, 25, 85]].map(light);
let white = light([70, 70, 70]);
report("three lamps", [red, green, blue], white);

// Check: the mixture is the target.
let ([x, y, z], denominator) = solve([red, green, blue], white);
assert_eq!(red * x + green * y + blue * z, white * denominator);
```

```text
three lamps      [299250, 278250, 376250] / 537875: [55.6, 51.7, 70.0] %, uprightness 0.767
```

With whole numbers the result is an exact fraction. The three lamps must run at 55.6, 51.7
and 70.0 percent to give a neutral white.

The denominator tells how well the question is posed. Divide the volume of the box by the
product of its three edges, and you get a number between 0 and 1: 1 for three perpendicular
vectors, 0 if they lie in a plane. We call it the uprightness of the box. For these lamps it
is 0.767. Now somebody replaces the blue lamp by a yellow one, whose light is almost a
mixture of red and green:

```rust
// The third lamp is now a yellow one, nearly a mixture of the other two.
let yellow = light([58, 50, 12]);
report("yellow for blue", [red, green, yellow], light([58, 50, 11]));
report("one unit more", [red, green, yellow], light([58, 50, 12]));
report("two units more", [red, green, yellow], light([58, 50, 13]));
```

```text
yellow for blue  [3390, 3340, 6650] / 13350: [25.4, 25.0, 49.8] %, uprightness 0.022
one unit more    [0, 0, 13350] / 13350: [0.0, 0.0, 100.0] %, uprightness 0.022
two units more   [-3390, -3340, 20050] / 13350: [-25.4, -25.0, 150.2] %, uprightness 0.022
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
- The dual $A^\ast = A\thinspace I^{-1}$ is everything perpendicular to $A$. It exchanges the outer
  product and the contraction.
- The complement does the same without squares, and exists in every algebra. A marker trait
  tells the compiler where the dual exists.
- $A \vee B = B^\ast \rfloor A$ is the common part of two subspaces that together span the
  space. For all others, find the join first, and decide on a tolerance.
- $(\mathbf{a} \rfloor B)\thinspace B^{-1}$ is the part of a vector inside any subspace.
- The vectors of the reciprocal frame read off components in a slanted frame. In a crystal
  they are the normals of the planes of atoms.
- Linear equations are solved by ratios of volumes. A flat box means that the answer cannot
  be trusted.

## Exercises

1. Write down the dual and the complement of all eight basis blades of space. For which
   grades do they agree?
   *Hint:* $I^{-1} = -I$ in space. For the complement, use $A \wedge \overline{A} = I$.

2. In four dimensions, compute $\mathbf{e} _{12} \vee \mathbf{e} _{34}$ and
   $\mathbf{e} _{12} \vee \mathbf{e} _{23}$ and explain both results. What do `join` and
   `meet` say?
   *Hint:* declare the algebra with `algebra!`. What do the two planes span together?

3. Show that projecting twice is the same as projecting once,
   $P_B(P_B(\mathbf{a})) = P_B(\mathbf{a})$. Which blades have the projection zero?
   *Hint:* the first projection lies in $B$. For a vector in $B$, the contraction with $B$
   is the whole product.

4. Other planes of atoms in iron belong to the vectors
   $h\thinspace \mathbf{b}_1 + k\thinspace \mathbf{b}_2 + l\thinspace \mathbf{b}_3$ with whole numbers $h, k, l$. Take
   the edges of the *cube* as the frame, and compute the angles for $(1, 1, 0)$, $(2, 0, 0)$
   and $(2, 1, 1)$.
   *Hint:* the first one is the line of the example. Measured values are 44.7°, 65.0° and
   82.3°.

5. Write a function that solves a system with $n$ unknowns with outer products, for any
   algebra with $n$ basis vectors and whole numbers. Test it with four unknowns.
   *Hint:* `fold` the vectors with `wedge`, with $\mathbf{d}$ in the place of one of them.
   The coefficient of the highest blade is the volume.
