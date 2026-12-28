# Chapter 1 · Vectors That Multiply

Numbers are a comfortable place to live. You can add them, and undo the addition by
subtracting. You can multiply them, and undo that by dividing. If $3x = 12$, you know what
to do.

Now replace the numbers by arrows. A displacement, a velocity and a force are vectors, and
you can add and subtract them. But suppose that you know a vector $\mathbf{b}$ and are told
the dot product $\mathbf{x} \cdot \mathbf{b} = 5$. What is $\mathbf{x}$? You cannot say.
Infinitely many vectors have the same dot product with $\mathbf{b}$, because the dot product
keeps the part of $\mathbf{x}$ that lies along $\mathbf{b}$ and throws the rest away. The
equation cannot be solved because the product has forgotten something.

This chapter asks for a product that forgets nothing. We will write down one modest rule
that such a product should satisfy, and see that the rule leaves almost no freedom. It
forces a new kind of object on us, and that object squares to $-1$.

**In this chapter you will learn:**

- why neither the dot product nor the cross product can be divided by;
- the one rule on which geometric algebra is built;
- what the rule implies for perpendicular vectors, and why their product is a new thing;
- how to divide by a vector;
- how the four volumes of this course grow out of this rule.

## What we want

Let us make a wish list. We want to multiply two vectors $\mathbf{a}$ and $\mathbf{b}$ of
the plane and write the result simply as $\mathbf{a}\mathbf{b}$, like a product of numbers.
The product should obey the rules you use without thinking:

$$
(\mathbf{a}\mathbf{b})\mathbf{c} = \mathbf{a}(\mathbf{b}\mathbf{c}), \qquad
\mathbf{a}(\mathbf{b} + \mathbf{c}) = \mathbf{a}\mathbf{b} + \mathbf{a}\mathbf{c}, \qquad
(\mathbf{a} + \mathbf{b})\mathbf{c} = \mathbf{a}\mathbf{c} + \mathbf{b}\mathbf{c}
$$

The first law says that brackets do not matter: the product is **associative**. The other
two say that sums can be multiplied out: it is **distributive**.

Numbers should move freely through a product: $\mathbf{a}(2\mathbf{b}) = 2(\mathbf{a}\mathbf{b})$. One familiar rule is missing from the list on purpose. We do *not*
demand $\mathbf{a}\mathbf{b} = \mathbf{b}\mathbf{a}$. If it holds, we will find out.

These rules say how the product behaves, but nothing yet connects it to geometry. For
that we need one more, and we choose the simplest geometric fact about a single vector, its
length:

$$
\mathbf{a}\mathbf{a} = |\mathbf{a}|^2
$$

> [!IMPORTANT]
> **The rule of geometric algebra:** a vector times itself is the square of its length, an
> ordinary number. Everything in this course follows from this rule and the ordinary laws of
> multiplication, except the law that the order does not matter.

For a vector on a line, this is what numbers do already: $(-3)(-3) = 9$, the square of the
distance to zero. We only ask that it hold in every direction.

## What the rule forces

Take two perpendicular vectors $\mathbf{e}_1$ and $\mathbf{e}_2$ of length 1, pointing
right and up. Their sum is the diagonal of a square with side 1, so by Pythagoras its length
squared is 2. The rule says the same thing in another way:

$$
2 = (\mathbf{e}_1 + \mathbf{e}_2)(\mathbf{e}_1 + \mathbf{e}_2)
$$

Multiply out, and be careful to keep the order of the factors:

$$
2 = \mathbf{e}_1\mathbf{e}_1 + \mathbf{e}_1\mathbf{e}_2 + \mathbf{e}_2\mathbf{e}_1 +
\mathbf{e}_2\mathbf{e}_2 = 1 + \mathbf{e}_1\mathbf{e}_2 + \mathbf{e}_2\mathbf{e}_1 + 1
$$

The two ones already account for the 2. What remains must vanish:

$$
\mathbf{e}_1\mathbf{e}_2 = -\mathbf{e}_2\mathbf{e}_1
$$

So the order does matter. Perpendicular vectors **anticommute**: swapping them changes the
sign. We did not choose this. It is Pythagoras' theorem, read by someone who insists on
multiplying vectors.

What kind of thing is $\mathbf{e}_1\mathbf{e}_2$? Could it be a number? Numbers commute
with everything, so if $\mathbf{e}_1\mathbf{e}_2 = s$, then $\mathbf{e}_1 s = s\mathbf{e}_1$.
But

$$
\mathbf{e}_1(\mathbf{e}_1\mathbf{e}_2) = (\mathbf{e}_1\mathbf{e}_1)\mathbf{e}_2 = \mathbf{e}_2,
\qquad
(\mathbf{e}_1\mathbf{e}_2)\mathbf{e}_1 = -\mathbf{e}_2\mathbf{e}_1\mathbf{e}_1 = -\mathbf{e}_2
$$

and these are different. So it is not a number. Could it be a vector? A vector's square is
its length squared, which is never negative. But

$$
(\mathbf{e}_1\mathbf{e}_2)(\mathbf{e}_1\mathbf{e}_2) =
-\mathbf{e}_1\mathbf{e}_1\mathbf{e}_2\mathbf{e}_2 = -1
$$

It is neither. The product of two perpendicular vectors is a **new object**, and its square
is $-1$. If you have met the imaginary unit $i$, you may feel that you have just seen it
arrive without having been invited. Chapter 5 will confirm the suspicion. If you have not
met it, you have lost nothing: you now know something with the same property that has a
picture.

The picture is an **area**. The vectors $\mathbf{e}_1$ and $\mathbf{e}_2$ span a square, and
$\mathbf{e}_1\mathbf{e}_2$ stands for that square together with a sense of turning, from
$\mathbf{e}_1$ toward $\mathbf{e}_2$. The other order, $\mathbf{e}_2\mathbf{e}_1$, is the
same square turned the other way, with the opposite sign. Chapter 3 makes this precise. We
write $\mathbf{e} _{12}$ for $\mathbf{e}_1\mathbf{e}_2$.

## The product of any two vectors

Now nothing is left to decide. Write both vectors in components and multiply out:

$$
(a_1\mathbf{e}_1 + a_2\mathbf{e}_2)(b_1\mathbf{e}_1 + b_2\mathbf{e}_2) =
(a_1 b_1 + a_2 b_2) + (a_1 b_2 - a_2 b_1)\thinspace \mathbf{e}_{12}
$$

The first bracket is the dot product $\mathbf{a} \cdot \mathbf{b}$. The second bracket is,
as Chapter 3 shows, the area of the parallelogram on $\mathbf{a}$ and $\mathbf{b}$, with a
sign. The new product contains the dot product and something else besides:

![Two vectors can be added, and multiplied: their product keeps how far they point the same way and the area between them.](../images/ch01-sum-and-product.svg)

The result is a sum of a number and an area. That looks like adding apples and oranges, and
the usual objection deserves an answer. When you write a shopping list, "3 apples + 2
oranges" is meaningful as long as you do not try to merge the two terms into five of
something. The sum of a number and an area is the same kind of list. The two parts stay
apart, each can be read off, and the algebra tells you what each becomes when you multiply
further. Rust programmers have a word for such a list: it is a struct with two fields.

## A first program

The library that this course builds, `bladeworks`, contains the vectors of the plane, and
its `*` is the product we have just found. The program is in
`code/examples/ch01_first_product.rs`:

```rust
let a = Vector2::new(3.0, 1.0);
let b = Vector2::new(1.0, 2.0);

println!("a     = {a}");
println!("b     = {b}");
println!("a b   = {}", a * b);
println!("b a   = {}", b * a);
println!("a a   = {}", a * a);
```

```text
a     = 3 e1 + e2
b     = e1 + 2 e2
a b   = 5 + 5 e12
b a   = 5 - 5 e12
a a   = 10
```

Check the third line by hand: $3 \cdot 1 + 1 \cdot 2 = 5$ and $3 \cdot 2 - 1 \cdot 1 = 5$.
The next line shows the effect of the order: the number stays, the area changes its sign.
The last line is the rule: $3^2 + 1^2 = 10$, with no area at all.

The library writes `e12` for $\mathbf{e} _{12}$. How the types behind this program are made
is the subject of the next three chapters. For now, note what the compiler knows: `a * b` is
neither a number nor a `Vector2`. It has a type of its own.

## Dividing by a vector

The product was supposed to forget nothing. Here is the proof. Since
$\mathbf{b}\mathbf{b} = |\mathbf{b}|^2$ is an ordinary number, we can divide by it, and

$$
\mathbf{b}^{-1} = \frac{\mathbf{b}}{|\mathbf{b}|^2} \qquad \text{satisfies} \qquad
\mathbf{b}\thinspace \mathbf{b}^{-1} = 1
$$

Every vector except zero has an inverse. It points in the same direction, and its length is
one over the original length. Now the equation of the introduction has an answer. If
$\mathbf{x}\mathbf{b} = M$ is known, then

$$
M\thinspace \mathbf{b}^{-1} = (\mathbf{x}\mathbf{b})\mathbf{b}^{-1} =
\mathbf{x}(\mathbf{b}\mathbf{b}^{-1}) = \mathbf{x}
$$

The step in the middle uses associativity, the law that the cross product lacks. In Rust:

```rust
let b_inverse = b.inverse().expect("b is not zero");
println!("b⁻¹   = {b_inverse}");
println!("a b b⁻¹ = {:.3}", a * b * b_inverse);
assert_close!(a * b * b_inverse, a);
```

```text
b⁻¹   = 0.2 e1 + 0.4 e2
a b b⁻¹ = 3.000 e1 + 1.000 e2
```

The method `inverse` returns an `Option`, because the zero vector has no inverse, just as
the number zero has none. The last line of the program squares the unit area, and prints the
`-1` that we found:

```rust
let area = Vector2::E1 * Vector2::E2;
println!("(e1 e2)² = {}", area * area);
```

```text
(e1 e2)² = -1
```

## At work: what the cross product hides

If you know the cross product from physics lessons, you may wonder why it does not do the
job. In space, $\mathbf{a} \times \mathbf{b}$ measures the same area that we have found, and
represents it by a vector perpendicular to it. That works, but only by a coincidence of the
number three: in space, exactly one direction is perpendicular to a plane. In the plane there
is none, and in the four dimensions of spacetime there are two.

The cross product is also not associative:

$$
(\mathbf{e}_1 \times \mathbf{e}_1) \times \mathbf{e}_2 = 0, \qquad
\mathbf{e}_1 \times (\mathbf{e}_1 \times \mathbf{e}_2) = \mathbf{e}_1 \times \mathbf{e}_3 =
-\mathbf{e}_2
$$

So there is no hope of solving $\mathbf{x} \times \mathbf{b} = \mathbf{c}$ by multiplying
with an inverse. Like the dot product, the cross product is half of a product. The dot
product keeps what two vectors have in common, the cross product keeps the area between
them, and each forgets the other half.

## Where this goes

The rest of the course takes the rule $\mathbf{a}^2 = |\mathbf{a}|^2$ into more dimensions
and into other sciences.

![The course grows from one rule: Volume 1 builds the algebra and its library, and the other volumes use them.](../images/ch01-map.svg)

In three dimensions there are three independent areas and one volume, and the product of
vectors rotates things without matrices. If you change the rule slightly, so that some
vectors have a square of $-1$ or $0$, you get the geometry of spacetime, or an algebra in
which parallel lines meet. Mechanics becomes clearer because angular momentum *is* an area.
And a general program for all of this needs only a loop, an XOR and a rule for signs, which
Part III derives.

## Common confusions

**"Is the product of two vectors a vector?"** No. Two vectors multiply to a number plus an
area. Three vectors multiply to a vector again, as `a * b * b_inverse` has shown. In the
plane, an even number of vectors gives a number plus an area, an odd number a vector.

**"Is $\mathbf{e}_1\mathbf{e}_2$ the number 0, because the vectors are perpendicular?"** The
*dot product* of perpendicular vectors is 0. Their geometric product is an area. The two
products agree only for parallel vectors, where the area vanishes.

**"Did we not simply define what we wanted?"** We asked for one rule and the ordinary laws of
algebra. Asking is free, but such a wish can be contradictory. That this one is not needs a
proof: an actual set of objects with an actual product that satisfies all the laws. The
library is such a construction for the plane, and Chapter 4 checks its associativity.

## Summary

- The dot product and the cross product each keep half of the relation between two vectors,
  so neither can be undone.
- Geometric algebra asks for an associative, distributive product with
  $\mathbf{a}\mathbf{a} = |\mathbf{a}|^2$.
- The rule forces perpendicular vectors to anticommute. Their product is an oriented area,
  and the unit area squares to $-1$.
- In the plane, $\mathbf{a}\mathbf{b}$ is the dot product plus the area between the vectors.
- Every vector except zero has the inverse $\mathbf{b}/|\mathbf{b}|^2$, so products can be
  undone.

## Exercises

1. Compute $\mathbf{a}\mathbf{b}$ and $\mathbf{b}\mathbf{a}$ by hand for
   $\mathbf{a} = 2\mathbf{e}_1$ and $\mathbf{b} = \mathbf{e}_1 + \mathbf{e}_2$. What are
   their sum and their difference?
   *Hint:* the sum contains only the number, the difference only the area.

2. Show from the rule alone, without components, that
   $\mathbf{a}\mathbf{b} + \mathbf{b}\mathbf{a}$ is a number for any two vectors.
   *Hint:* multiply out $(\mathbf{a} + \mathbf{b})^2$, and remember that the square of every
   vector is a number.

3. Let $\mathbf{c} = \mathbf{a} - \mathbf{b}$ be the third side of a triangle with sides
   $\mathbf{a}$ and $\mathbf{b}$. Which theorem from trigonometry do you get by squaring?
   *Hint:* use Exercise 2, and $\mathbf{a} \cdot \mathbf{b} = |\mathbf{a}||\mathbf{b}|\cos\theta$.

4. What is $\mathbf{e} _{12}\mathbf{a}$ for $\mathbf{a} = 3\mathbf{e}_1 + \mathbf{e}_2$? Draw
   $\mathbf{a}$ and the result. What does multiplying by $\mathbf{e} _{12}$ from the left do
   to an arrow, and what does multiplying from the right do?
   *Hint:* use $\mathbf{e} _{12}\mathbf{e}_1 = -\mathbf{e}_2$ from this chapter, and compute
   $\mathbf{e} _{12}\mathbf{e}_2$ in the same way.

5. Change `ch01_first_product.rs` so that it multiplies three vectors in two ways, as
   `(a * b) * c` and as `a * (b * c)`. Then try to compute `(a * b) * (a * b)`, and explain
   the result with the rules of this chapter.
   *Hint:* with $\mathbf{a}\mathbf{b} = s + t\thinspace \mathbf{e} _{12}$, the square is
   $s^2 - t^2 + 2st\thinspace \mathbf{e} _{12}$.
