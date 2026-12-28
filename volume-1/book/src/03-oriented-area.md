# Oriented Area

A surveyor walks around a field, notes the position of each corner, and wants to know how
large the field is. A planet moves around the Sun, and Kepler claims that the line between
them sweeps over equal areas in equal times. A program must decide whether a new water pipe
crosses a buried fence. All three need the same small tool: the area between two vectors,
with a sign that says which one comes first.

In Chapter 1, that area appeared by itself in the product of two vectors. In this chapter we
look at it alone. We will find its formula from three requirements that are almost too simple
to mention.

**In this chapter you will learn:**

- why areas should have a sign, and what the sign means;
- how three rules determine the outer product $\mathbf{a} \wedge \mathbf{b}$;
- what the determinant of a 2×2 matrix is;
- how to measure any polygon, from any point of view;
- how to decide on which side of a line a point lies;
- why Kepler's second law holds, in two lines.

## An area with a direction

Two vectors $\mathbf{a}$ and $\mathbf{b}$ span a parallelogram. We write
$\mathbf{a} \wedge \mathbf{b}$, read "a wedge b", for its **oriented area**: the size of the
parallelogram together with a sense of turning, first along $\mathbf{a}$ and then along
$\mathbf{b}$. The operation is called the **outer product**.

![The outer product is an area with a sense of turning: swapping the vectors reverses it, and sliding one side along the other leaves it unchanged.](../images/ch03-orientation.svg)

Why bother with the turning? Because oriented quantities can cancel. On a line, a step of 5
to the right and a step of 3 to the left make a step of 2, because the steps have signs. If
we want areas that can be added as easily, they need signs too. The field survey below works
only because some of its areas are negative.

Three rules say what we expect of an area:

1. **No area between a vector and itself:** $\mathbf{a} \wedge \mathbf{a} = 0$.
2. **Areas scale with their sides:** $(s\mathbf{a}) \wedge \mathbf{b} = s(\mathbf{a} \wedge
   \mathbf{b})$, and the same for $\mathbf{b}$.
3. **Areas on a common side add:** $\mathbf{a} \wedge (\mathbf{b} + \mathbf{c}) =
   \mathbf{a} \wedge \mathbf{b} + \mathbf{a} \wedge \mathbf{c}$, and the same on the left.

The third rule is Cavalieri's principle: two parallelograms on the same base, stacked on top
of each other, have the area of the one that goes straight from bottom to top.

### The sign follows

Apply rule 1 to a sum:

$$
0 = (\mathbf{a} + \mathbf{b}) \wedge (\mathbf{a} + \mathbf{b}) =
\mathbf{a} \wedge \mathbf{a} + \mathbf{a} \wedge \mathbf{b} + \mathbf{b} \wedge \mathbf{a} +
\mathbf{b} \wedge \mathbf{b} = \mathbf{a} \wedge \mathbf{b} + \mathbf{b} \wedge \mathbf{a}
$$

So $\mathbf{b} \wedge \mathbf{a} = -\mathbf{a} \wedge \mathbf{b}$. We asked only that a flat
parallelogram have no area, and the sign came with it. It is the same argument that made
$\mathbf{e}_1$ and $\mathbf{e}_2$ anticommute in Chapter 1.

### The formula follows

Now multiply out in components, with $\mathbf{e}_1 \wedge \mathbf{e}_1 = \mathbf{e}_2 \wedge
\mathbf{e}_2 = 0$ and $\mathbf{e}_2 \wedge \mathbf{e}_1 = -\mathbf{e}_1 \wedge \mathbf{e}_2$:

$$
\mathbf{a} \wedge \mathbf{b} = (a_1 b_2 - a_2 b_1)\;\mathbf{e}_1 \wedge \mathbf{e}_2
$$

The number in front is the area, measured in units of the square
$I = \mathbf{e}_1 \wedge \mathbf{e}_2$. Its size is $|\mathbf{a}||\mathbf{b}|\sin\theta$, the
length of the base times the height, and it is positive when the shorter turn from
$\mathbf{a}$ to $\mathbf{b}$ goes counterclockwise.

> [!NOTE]
> You may know $a_1 b_2 - a_2 b_1$ as the **determinant** of the matrix with the columns
> $\mathbf{a}$ and $\mathbf{b}$. The matrix sends the unit square to the parallelogram on its
> columns, so the determinant says by which factor it changes areas, and its sign says
> whether it turns them over. Chapter 15 defines determinants that way in any dimension.

## A type for areas

In the plane, every oriented area is a multiple of the unit area, so one number is enough.
Even so, it gets a type of its own:

```rust
{{#include ../../../bladeworks/src/plane.rs:bivector}}
```

An element made of area is called a **bivector**. Returning a bare `f64` would work, and many
libraries do it, but then nothing would stop you from adding an area to a length. With a type
of its own, the area also remembers how it behaves: it changes its sign when a mirror or a
swap reverses it, and a plain number does not.

The type needs the same operators as `Vector2`: add, subtract, negate, scale. Chapter 2 wrote
them out, and nobody wants to do that for every type to come. A **macro by example** writes
them for us:

```rust
{{#include ../../../bladeworks/src/plane.rs:linear_macro}}
```

Read `$type:ident { $($field:ident),+ }` as a pattern: a name, then in braces one or more
names separated by commas. In the body, `$($field: self.$field + rhs.$field),+` repeats once
for each field. The call `linear_space!(Bivector2 { xy })` produces nine implementations. One
of them is `Sum`, which an iterator needs for its method `sum`, and the last one compares
results by the largest deviation of a field. The second call is for a type of the next
chapter. Its fields are themselves of different types, and the macro does not mind, as long
as each field can be added and scaled.

## At work: measuring a field

Stand anywhere and take the vectors to the corners of a field, in order. Two neighboring
corners $\mathbf{p}_i$ and $\mathbf{p}_{i+1}$ and your own position form a triangle, which is
half a parallelogram, so its oriented area is $\frac12\,\mathbf{p}_i \wedge
\mathbf{p}_{i+1}$. Add all of them:

$$
A = \frac{1}{2}\left(\mathbf{p}_1 \wedge \mathbf{p}_2 + \mathbf{p}_2 \wedge \mathbf{p}_3 +
\dots + \mathbf{p}_n \wedge \mathbf{p}_1\right)
$$

If you stand inside the field, the triangles tile it. If you stand outside, the triangles on
the far side cover too much, and the ones on the near side, where the boundary runs the other
way, are negative and take the excess away. That is what the signs are for.

```rust
{{#include ../../../bladeworks/src/plane.rs:polygon}}
```

The iterator `corners.iter().cycle().skip(1)` runs one corner ahead and starts again at the
beginning, so that the last corner meets the first. `sum` adds the areas up. An empty list of
corners has area zero, without any special case.

The example `code/examples/ch03_land_survey.rs` measures a field with five corners, moves the
surveyor a kilometer away and measures again:

```rust
{{#include ../../code/examples/ch03_land_survey.rs:survey}}
```

```text
{{#include ../../code/output/ch03_land_survey.txt:1:2}}
```

The result does not depend on the point of view, and Exercise 2 asks you to prove it. In
computer science this method is known as the *shoelace formula*.

## At work: left or right?

The sign of an area answers a question that geometric programs ask all the time. A line runs
from $\mathbf{p}$ to $\mathbf{q}$. On which side is the point $\mathbf{x}$? Compute
$(\mathbf{q} - \mathbf{p}) \wedge (\mathbf{x} - \mathbf{p})$. If the turn from the line's
direction to the point goes counterclockwise, the point lies on the left.

```rust
{{#include ../../code/examples/ch03_land_survey.rs:side}}
```

Two segments cross when the ends of each lie on different sides of the other. Different sides
means opposite signs, so the product of the two areas is negative:

```rust
{{#include ../../code/examples/ch03_land_survey.rs:cross}}
```

```rust
{{#include ../../code/examples/ch03_land_survey.rs:pipes}}
```

```text
{{#include ../../code/output/ch03_land_survey.txt:3:4}}
```

No slopes, no division, and no special case for vertical lines. This *orientation test* is a
building block of convex hulls, triangulations and map overlays.

> [!WARNING]
> The sign is unreliable when the three points lie almost on a line. Then the area is the
> difference of two nearly equal products, and a rounding error can flip it. Volume 4,
> Chapter 5 deals with orientation tests whose sign is always right.

## At work: equal areas in equal times

In 1609 Kepler published the observation that the line from the Sun to a planet sweeps out
equal areas in equal times. The planet is fast when it is near the Sun and slow when it is
far away, and the products balance.

![A planet sweeps equal areas in equal times: each shaded sector takes the same time.](../images/ch03-kepler.svg)

During a short time $dt$ the planet moves by $\mathbf{v}\,dt$, and the line sweeps the
triangle with the area $\frac12\,\mathbf{x} \wedge \mathbf{v}\,dt$. Kepler's law says that
$\mathbf{x} \wedge \mathbf{v}$ does not change with time. The product rule for derivatives
holds for the outer product too, because it holds for each component, so

$$
\frac{d}{dt}(\mathbf{x} \wedge \mathbf{v}) = \dot{\mathbf{x}} \wedge \mathbf{v} +
\mathbf{x} \wedge \dot{\mathbf{v}} = \mathbf{v} \wedge \mathbf{v} + \mathbf{x} \wedge
\mathbf{a}
$$

A dot means the derivative with respect to time, and $\mathbf{a}$ is the acceleration. The
first term is zero by rule 1. The second is zero if the acceleration points along
$\mathbf{x}$, toward the Sun or away from it. That is the whole proof. It never used the inverse
square law: *every* force that points to a fixed center sweeps equal areas. Newton saw in it
the evidence that the force on the planets comes from the Sun.

The program `code/examples/ch03_equal_areas.rs` follows a planet on an elongated orbit. It
proceeds as Newton's own proof does, in small steps of two kinds: a *kick* toward the Sun
that changes the velocity, and a *drift* along a straight line:

```rust
{{#include ../../code/examples/ch03_equal_areas.rs:orbit}}
```

```text
{{#include ../../code/output/ch03_equal_areas.txt}}
```

The distance doubles, the speed drops by more than half, and the area stays the same in every
row, to the last printed digit. This is not because the steps are small. A kick adds a
multiple of $\mathbf{x}$ to $\mathbf{v}$, and a drift adds a multiple of $\mathbf{v}$ to
$\mathbf{x}$, and by rules 1 and 3 neither changes $\mathbf{x} \wedge \mathbf{v}$ *at all*.
The program obeys Kepler's law exactly, for any step size. Volume 2 returns to this
remarkable property, which belongs to the mechanics of Hamilton, in its Chapter 17.

Multiplied by the mass, $\mathbf{x} \wedge \mathbf{v}$ is the **angular momentum** of the
planet. In school it is a vector perpendicular to the orbit. Here it is the plane of the
orbit itself, with a size and a sense of turning, and it needs no third dimension.

## Common confusions

**"Which parallelogram is it?"** Two vectors determine an area, but an area does not
determine the vectors. $2\mathbf{e}_1 \wedge \mathbf{e}_2$, $\mathbf{e}_1 \wedge
2\mathbf{e}_2$ and $2\mathbf{e}_1 \wedge (\mathbf{e}_2 + 5\mathbf{e}_1)$ are the same
bivector. A bivector has a size and an orientation, but no shape.

**"Is a negative area smaller than zero?"** The sign is not a size. It compares the turning
with that of $\mathbf{e}_1 \wedge \mathbf{e}_2$, as the sign of a coordinate compares a
direction with that of the axis.

**"Is the wedge the same as the geometric product?"** No. The geometric product also contains
the dot product. For perpendicular vectors the dot product is zero, and then the two agree:
$\mathbf{e}_1 \wedge \mathbf{e}_2 = \mathbf{e}_1\mathbf{e}_2 = \mathbf{e}_{12}$. This is why
one name serves for both.

## Summary

- The outer product $\mathbf{a} \wedge \mathbf{b}$ is the oriented area between two vectors.
- Three rules, $\mathbf{a} \wedge \mathbf{a} = 0$, scaling and adding, force the sign rule
  $\mathbf{b} \wedge \mathbf{a} = -\mathbf{a} \wedge \mathbf{b}$ and the formula
  $a_1 b_2 - a_2 b_1$, the 2×2 determinant.
- Signed areas can be added. The area of a polygon is a sum over its edges, seen from any
  point.
- The sign tells left from right, and decides whether segments cross.
- $\mathbf{x} \wedge \mathbf{v}$ is constant for every force toward a center. That is
  Kepler's second law.

## Exercises

1. Find the area of the triangle with corners $(1, 1)$, $(4, 2)$ and $(2, 5)$ by hand, once
   with the origin as the point of view and once with the first corner.
   *Hint:* from the first corner, only one outer product is left.

2. Prove that the area of a polygon does not depend on the origin.
   *Hint:* replace each $\mathbf{p}_i$ by $\mathbf{p}_i + \mathbf{t}$ and multiply out. The
   extra terms contain the sum of all edges $\mathbf{p}_{i+1} - \mathbf{p}_i$, which is zero.

3. Solve $x\,\mathbf{a} + y\,\mathbf{b} = \mathbf{c}$ for the numbers $x$ and $y$ with outer
   products.
   *Hint:* take the outer product of both sides with $\mathbf{b}$: the unknown $y$ disappears.
   This is Cramer's rule.

4. Write a function that decides whether a point lies inside a triangle, whatever the order
   of the corners.
   *Hint:* the point must lie on the same side of all three edges.

5. Change the force in `ch03_equal_areas.rs` so that it points a little beside the Sun, for
   example by adding a small multiple of the velocity. What happens to the areas?
   *Hint:* compute $\mathbf{x} \wedge \mathbf{a}$ for your force. A drag, with a negative
   multiple, makes the areas shrink by the same factor in each row.
