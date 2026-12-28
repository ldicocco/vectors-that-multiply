# The Geometric Product

We have two ways to multiply vectors. The dot product of Chapter 2 measures how far two
vectors agree, and the outer product of Chapter 3 measures the area between them. Chapter 1
found both inside a single product, by insisting that a vector times itself be the square of
its length.

This chapter makes that product precise and implements it. The definition fits on one line.
What takes more care is the question of types: a product of two vectors is not a vector, a
product of three is, and Rust wants to know in advance. The reward comes at the end, where a
problem from every physics course, a crate on a ramp, is solved without a single sine.

**In this chapter you will learn:**

- the geometric product $\mathbf{a}\mathbf{b} = \mathbf{a} \cdot \mathbf{b} + \mathbf{a}
  \wedge \mathbf{b}$ and its multiplication table;
- how to recover the dot and outer products from it;
- why it is associative, on paper and in a test;
- how to split a vector along and across a direction, and to solve equations;
- how Rust's operator traits express a product whose result type depends on its factors, and
  why the library does not use `^` for the outer product.

## One product

The **geometric product** of two vectors is the sum of the products we have:

$$
\mathbf{a}\mathbf{b} = \mathbf{a} \cdot \mathbf{b} + \mathbf{a} \wedge \mathbf{b}
$$

The dot product is symmetric, the outer product changes its sign when the factors are
swapped. So

$$
\mathbf{b}\mathbf{a} = \mathbf{a} \cdot \mathbf{b} - \mathbf{a} \wedge \mathbf{b}
$$

and adding or subtracting the two lines gives each part back:

$$
\mathbf{a} \cdot \mathbf{b} = \tfrac{1}{2}(\mathbf{a}\mathbf{b} + \mathbf{b}\mathbf{a}),
\qquad
\mathbf{a} \wedge \mathbf{b} = \tfrac{1}{2}(\mathbf{a}\mathbf{b} - \mathbf{b}\mathbf{a})
$$

These two formulas are worth remembering. They say that the geometric product is the
fundamental one: the dot product is what remains of it when the order does not matter, and
the outer product is what depends on the order. Two extreme cases follow. **Parallel vectors
commute**, because the area between them is zero. **Perpendicular vectors anticommute**,
because their dot product is zero.

## The table

A product that distributes over sums is known completely once the products of the basis
elements are known. The plane has four of them: the number 1, the vectors $\mathbf{e}_1$ and
$\mathbf{e}_2$, and the area $\mathbf{e}_{12}$. Chapter 1 derived everything that the table
needs: equal neighbors cancel, and different neighbors swap with a sign. For example,

$$
\mathbf{e}_{12}\,\mathbf{e}_1 = \mathbf{e}_1\mathbf{e}_2\mathbf{e}_1 =
-\mathbf{e}_1\mathbf{e}_1\mathbf{e}_2 = -\mathbf{e}_2
$$

| left × right | $1$ | $\mathbf{e}_1$ | $\mathbf{e}_2$ | $\mathbf{e}_{12}$ |
|---|---|---|---|---|
| $1$ | $1$ | $\mathbf{e}_1$ | $\mathbf{e}_2$ | $\mathbf{e}_{12}$ |
| $\mathbf{e}_1$ | $\mathbf{e}_1$ | $1$ | $\mathbf{e}_{12}$ | $\mathbf{e}_2$ |
| $\mathbf{e}_2$ | $\mathbf{e}_2$ | $-\mathbf{e}_{12}$ | $1$ | $-\mathbf{e}_1$ |
| $\mathbf{e}_{12}$ | $\mathbf{e}_{12}$ | $-\mathbf{e}_2$ | $\mathbf{e}_1$ | $-1$ |

A sum of multiples of these four elements is called a **multivector**. The plane's geometric
algebra is the set of all multivectors with this product. Its name is $\mathcal{G}(2,0,0)$,
and Chapter 11 explains the numbers.

The number of factors matters more than their size. We say that numbers have **grade** 0,
vectors grade 1 and bivectors grade 2. Look at the table again: a product of two elements of
even grade is even, a product of an even and an odd one is odd, and a product of two odd ones
is even. Every multiplication by a vector switches between two worlds:

- the **even** elements $s + b\,\mathbf{e}_{12}$: numbers, areas and their sums;
- the **odd** elements, which in the plane are just the vectors.

## The product in Rust

The two worlds become two types. We have the odd one, `Vector2`. The even one is a struct
with a number and an area:

```rust
{{#include ../../../bladeworks/src/plane.rs:even}}
```

A number *is* an even element, and so is an area, so there are `From` implementations for
both. The geometric product of two vectors is now the definition, word for word:

```rust
{{#include ../../../bladeworks/src/plane.rs:geometric}}
```

This is where the associated type `Output` earns its place. `Vector2 * f64` is a `Vector2`,
and `Vector2 * Vector2` is an `Even2`. The compiler picks the implementation from the types of
both factors, and it knows the type of every intermediate result.

The other products come from multiplying out with the table:

```rust
{{#include ../../../bladeworks/src/plane.rs:mixed}}
```

The second implementation takes a shortcut. The table shows that $\mathbf{e}_{12}$
anticommutes with every vector of the plane, so moving a vector from the right side of
$s + b\,\mathbf{e}_{12}$ to the left only flips the sign of $b$. The method `reverse` does that
flip; Chapter 5 says more about it. (In space this shortcut fails, and Chapter 7 will not use
it.) The products of a vector and a pure area go through `Even2`:

```rust
{{#include ../../../bladeworks/src/plane.rs:bivector_products}}
```

The example `code/examples/ch04_products.rs` prints the table:

```rust
{{#include ../../code/examples/ch04_products.rs:table}}
```

```text
{{#include ../../code/output/ch04_products.txt:1:9}}
```

### Why not `a ^ b`?

Many geometric algebra libraries write the outer product as `a ^ b`, because the character
looks like a wedge. In Rust that would be a trap. The precedence of an operator is fixed by
the language, and `^` was made for bits. It binds *more weakly* than `+`:

```rust,ignore
a ^ b + c      // Rust reads a ^ (b + c), a mathematician reads (a ^ b) + c
```

Both readings have a meaning in geometric algebra, often even the same type, so nobody would
notice. The library therefore gives an operator only to the geometric product, for which `*`
has the right precedence, and spells the others out: `a.wedge(b)`, `a.dot(b)`.

> [!TIP]
> Overload an operator only if a reader who knows the mathematics would guess both its
> meaning and its precedence.

## Associativity

The wish list of Chapter 1 asked for $(\mathbf{a}\mathbf{b})\mathbf{c} =
\mathbf{a}(\mathbf{b}\mathbf{c})$. Since the product distributes over sums, it is enough to
check it for basis elements. A product of basis vectors is a word such as
$\mathbf{e}_1\mathbf{e}_2\mathbf{e}_1$. To simplify it, we sort the letters, with a sign for
every swap, and cancel equal neighbors. The brackets say only in which order to do the
simplifications, and the claim is that the order does not matter.

It does not, because the final word contains exactly the letters that occur an odd number of
times, and the sign counts the pairs that stood in the wrong order at the beginning. Neither
depends on where the brackets were. Chapter 10 turns this argument into the program that
multiplies in any dimension.

The library checks the law on a thousand random triples, with the test you saw in Chapter 2:
`(a * b) * c` against `a * (b * c)`. The left side multiplies an `Even2` by a `Vector2`, the
right side a `Vector2` by an `Even2`. The first uses the shortcut with the reverse, and the
second the formula itself. A wrong sign in either of them fails the test.

## Division, and two parts of a vector

Chapter 1 showed that every vector except zero has the inverse $\mathbf{b}^{-1} =
\mathbf{b}/\mathbf{b}^2$. So this small mystery can be solved:

```rust
{{#include ../../code/examples/ch04_products.rs:solve}}
```

```text
{{#include ../../code/output/ch04_products.txt:10:10}}
```

With the dot product alone it cannot. Two quite different vectors give the same number:

```rust
{{#include ../../code/examples/ch04_products.rs:forgetful}}
```

```text
{{#include ../../code/output/ch04_products.txt:11:11}}
```

Division has a second use, and it is the one you will need most. Multiply $\mathbf{a}$ by
$\mathbf{b}\mathbf{b}^{-1} = 1$ and split the first product:

$$
\mathbf{a} = (\mathbf{a}\mathbf{b})\mathbf{b}^{-1} =
(\mathbf{a} \cdot \mathbf{b})\,\mathbf{b}^{-1} + (\mathbf{a} \wedge \mathbf{b})\,\mathbf{b}^{-1}
$$

The first term is a number times $\mathbf{b}^{-1}$, a vector **along** $\mathbf{b}$. The
second is what is missing to $\mathbf{a}$, and it is perpendicular to $\mathbf{b}$: an area
times a vector in its plane is that vector turned by a quarter turn and stretched. So this is
the part of $\mathbf{a}$ **across** $\mathbf{b}$.

![Dividing by b splits a vector into its part along b and its part across b.](../images/ch04-along-across.svg)

```rust
{{#include ../../../bladeworks/src/plane.rs:inverse}}
```

The question mark works on an `Option` as it does on a `Result`: if `direction` is zero,
`inverse` returns `None`, and so does the whole method.

```rust
{{#include ../../code/examples/ch04_products.rs:parts}}
```

```text
{{#include ../../code/output/ch04_products.txt:12:12}}
```

## At work: a crate on a ramp

A crate rests on a ramp. Gravity pulls straight down, but the crate can move only along the
ramp. The usual solution draws a triangle and decides which part goes with $\sin\alpha$ and
which with $\cos\alpha$, and it is easy to swap them. With the two parts of a vector there is
nothing to decide. The part of gravity along the ramp accelerates the crate. The
part across presses it onto the ramp, and the friction is proportional to it. The program is
`code/examples/ch04_slope.rs`:

```rust
{{#include ../../code/examples/ch04_slope.rs:slope}}
```

The function never mentions an angle. It takes the direction of the ramp as a vector, of any
length, and would work the same for a ramp given by two measured points. Only the table needs
angles, to describe the ramps to us:

```text
{{#include ../../code/output/ch04_slope.txt}}
```

The frictionless column is $g\sin\alpha$, as it should be. With friction the crate does not
move at all at 10°, because the friction can balance the pull. It begins to slide when the
part along exceeds 0.3 times the part across, a little below 17°.

## Common confusions

**"How can $\mathbf{a} \cdot \mathbf{b} + \mathbf{a} \wedge \mathbf{b}$ be useful if I always
want one of the two?"** You often do want one of them, and then you take it. The sum is
useful because *it* is associative and invertible, and its parts are not. The formula for the
two parts of a vector used both properties.

**"Does $\mathbf{a}\mathbf{b}^{-1}$ equal $\mathbf{b}^{-1}\mathbf{a}$?"** Only if the vectors
are parallel. Writing a fraction $\frac{\mathbf{a}}{\mathbf{b}}$ would hide the order, so we
do not write it.

**"Can every multivector be inverted?"** No. The element $1 + \mathbf{e}_1$ is not zero, and
yet $(1 + \mathbf{e}_1)(1 - \mathbf{e}_1) = 1 - 1 = 0$. If it had an inverse, multiplying by
it would give $1 - \mathbf{e}_1 = 0$. Products of vectors that are not zero, however, can
always be undone, one vector at a time.

## Summary

- The geometric product is $\mathbf{a}\mathbf{b} = \mathbf{a} \cdot \mathbf{b} + \mathbf{a}
  \wedge \mathbf{b}$. Its symmetric half is the dot product, its antisymmetric half the outer
  product.
- Parallel vectors commute, perpendicular vectors anticommute.
- The plane's algebra has four basis elements, $1, \mathbf{e}_1, \mathbf{e}_2,
  \mathbf{e}_{12}$. Multiplying by a vector switches between even and odd elements, and the
  library has a type for each.
- The product is associative, so vectors can be divided by. Dividing splits a vector into its
  parts along and across a direction.
- In Rust, `Output` carries the type of the product. Only the geometric product gets an
  operator.

## Exercises

1. Compute $(\mathbf{e}_1 + \mathbf{e}_2)(\mathbf{e}_1 - \mathbf{e}_2)$. Why is it not
   $\mathbf{e}_1^2 - \mathbf{e}_2^2 = 0$, as it would be for numbers?
   *Hint:* the two middle terms add instead of canceling. The result is an area. Which one?

2. Show that $\mathbf{a}\mathbf{b}\mathbf{a}$ is always a vector, and find it for
   $\mathbf{a} = \mathbf{e}_1$ and $\mathbf{b} = 3\mathbf{e}_1 + 2\mathbf{e}_2$. What does it
   do to $\mathbf{b}$?
   *Hint:* count grades first. Chapter 6 is about products of this form.

3. Prove that the vector $(\mathbf{a} \wedge \mathbf{b})\,\mathbf{b}^{-1}$ is perpendicular to
   $\mathbf{b}$.
   *Hint:* multiply it by $\mathbf{b}$ from the right. A product of two vectors that has no
   number in it belongs to perpendicular vectors.

4. Show that $|\mathbf{a}|^2|\mathbf{b}|^2 = (\mathbf{a} \cdot \mathbf{b})^2 + |\mathbf{a}
   \wedge \mathbf{b}|^2$, where $|\mathbf{a} \wedge \mathbf{b}|$ is the size of the area.
   *Hint:* multiply $\mathbf{a}\mathbf{b}$ by $\mathbf{b}\mathbf{a}$ in two ways.

5. Extend `ch04_slope.rs` with a rope that pulls the crate up the ramp with a given force at
   an angle to the ramp. When does the crate begin to move upward?
   *Hint:* the part of the rope's force across the ramp lifts the crate a little and reduces
   the friction. Use `along` and `across` for the rope too.
