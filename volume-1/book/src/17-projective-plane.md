# The Projective Plane: Points and Lines

Everything so far has gone through the origin. A vector is an arrow from zero, a bivector is
a plane through zero, and a rotor turns the world around zero. Real lines do not cooperate:
the edge of a table, the path of a ray and the wall of a room are somewhere.

The remedy is one extra basis vector, $\mathbf{e}_0$, with an unusual property: it squares
to zero. In return, lines get a position, points become the places where lines cross, and
moving a figure is as easy as turning it. Parallel lines stop being an exception. They meet
too, in a point that is infinitely far away and that the algebra handles like any other.
This is **projective geometric algebra**, and its rules are the ones you know.

**In this chapter you will learn:**

- how a line $ax + by + c = 0$ becomes a vector, and a point a bivector;
- how to cross lines and join points, without a special case for parallel lines;
- how to read distances and angles off a product;
- rotations around any point, and translations, as products of two mirrors;
- why every motion of the plane has a center, and how to find it.

## Lines are vectors

Chapter 16 ended its tour of the exponentials with a surprise. In the algebra `Pga2`, with
the basis vectors $\mathbf{e}_0, \mathbf{e}_1, \mathbf{e}_2$ and $\mathbf{e}_0^2 = 0$, two
parallel mirrors made a translation. The vector $\mathbf{e}_1 - c\,\mathbf{e}_0$ was the
mirror along the line $x = c$. We now take this seriously for all lines. In school you wrote
a line as an equation, $ax + by + c = 0$. Three numbers describe it, and the algebra has
three basis vectors:

$$
\ell = a\,\mathbf{e}_1 + b\,\mathbf{e}_2 + c\,\mathbf{e}_0
$$

The part $a\,\mathbf{e}_1 + b\,\mathbf{e}_2$ is the normal of the line, as it was for the
mirrors of Chapter 6. The new part says how far away the line is. Its square does not count,

$$
\ell^2 = a^2 + b^2
$$

so a line has size 1 if its normal has. A multiple of the equation describes the same line,
and in the same way $\ell$ and $5\ell$ are the same line with different sizes.

The library needs no new type for this. The engine of Chapter 12 knows the algebra already,
and the new module `pga2` gives names to its elements:

```rust
{{#include ../../../bladeworks/src/pga2.rs:elements}}
```

These are functions of `Multivector<Pga2, T>` only. Rust allows an `impl` block for one
choice of a type parameter, so the call `Multivector::<Pga2>::line(1.0, 0.0, -3.0)`
compiles, and the same call for `G3` does not.

## Points are where lines cross

The outer product of two vectors in Chapter 14 was the subspace they span. Lines are vectors
that stand for mirrors, and for them the outer product has another meaning: it is *what the
two mirrors have in common*. Take the vertical line $x = p$ and the horizontal line $y = q$:

$$
P = (\mathbf{e}_1 - p\,\mathbf{e}_0) \wedge (\mathbf{e}_2 - q\,\mathbf{e}_0) = \mathbf{e}_{12} + p\,\mathbf{e}_{20} + q\,\mathbf{e}_{01}
$$

They cross in the point $(p, q)$, and the product contains exactly these two numbers. So a
point is a bivector. This is less strange than it sounds. In Part I, the bivector
$\mathbf{e}_{12}$ was the plane in which a rotor turns, and its fixed point was the origin.
Here $\mathbf{e}_{12}$ *is* the origin, and the other two basis bivectors move it elsewhere.

![Left: two lines cross in the point ℓ ∧ m. Right: two points are joined by the line P ∨ Q, and a third point has a distance from it.](../images/ch17-cross-and-join.svg)

Lines that cross at another angle give the same point with a **weight** in front:

```rust
{{#include ../../code/examples/ch17_points_and_lines.rs:cross}}
```

```text
{{#include ../../code/output/ch17_points_and_lines.txt:1:4}}
```

The lines $x + y = 4$ and $2x - y = 2$ cross at $(2, 2)$, with the weight 3. To read the
coordinates, divide by it. (The engine prints blades with ascending indices, so it writes
$-2\,\mathbf{e}_{02}$ for $2\,\mathbf{e}_{20}$.) The function `position` does the division,
and uses the complement of Chapter 14 to get the numbers in a convenient order:

```rust
{{#include ../../../bladeworks/src/pga2.rs:position}}
```

If you have seen computer graphics, you know these three numbers. They are **homogeneous
coordinates**: a point $(x, y)$ is stored as $(x, y, 1)$, and all multiples of it mean the
same point. There the extra 1 is a trick that makes matrices work. Here it is the
coefficient of $\mathbf{e}_{12}$, and it comes out of a product.

> [!WARNING]
> `position` reads the coefficients by their blades. The tempting alternative, a dot product
> with $\mathbf{e}_0$, always gives zero, because $\mathbf{e}_0$ squares to zero. The
> mistake is easy to make, and no type system will save you from it.

### Parallel lines

What if the lines are parallel?

```rust
{{#include ../../code/examples/ch17_points_and_lines.rs:parallel}}
```

```text
{{#include ../../code/output/ch17_points_and_lines.txt:6:7}}
```

There is no division by zero and no error, but a perfectly good bivector whose weight is
zero. It is a **point at infinity**, and it has a direction instead of a position: the
common direction of the two lines, $(1, -1)$, here with the factor 3. Only when we insist on
coordinates does `position` answer `None`. You can go on calculating with such a point. Join
it to an ordinary point $P$, and the result is the parallel to both lines through $P$.

This is the practical advantage. A program that intersects lines with fractions has to test
for parallel lines before every division. Here the test comes once, at the end, if you want
to know where something is.

## Joining points

Two points determine a line, and we want it as a product. The outer product cannot give it,
since two bivectors have the grade 4 together, and there are only three dimensions. But we
have met the answer. In Chapter 14 the meet $A \vee B$ was computed with complements, "the
blade of the missing factors": take the complements, multiply them with $\wedge$, and
translate back. It works without a dual, and so it works in an algebra with a zero square.

The complement of a point is simply the vector of its homogeneous coordinates,

$$
\overline{P} = \mathbf{e}_0 + p\,\mathbf{e}_1 + q\,\mathbf{e}_2
$$

and if you follow the calculation for $P = (p_1, p_2)$ and $Q = (q_1, q_2)$, you get

$$
P \vee Q = -(q_2 - p_2)\,\mathbf{e}_1 + (q_1 - p_1)\,\mathbf{e}_2 + (p_1 q_2 - p_2 q_1)\,\mathbf{e}_0
$$

Old friends: the first two terms are the vector from $P$ to $Q$, turned by a quarter turn to
be a normal. The last coefficient is the oriented area of Chapter 3. The size of $P \vee Q$
is the distance of the points, because turning does not change a length.

Subspaces and mirrors exchange the roles of the two products. For lines and points in this
algebra, remember: **wedge to cross, vee to join.**

## Distances and angles

Multiply a line and a point with the outer product. All three basis vectors are needed, so
the result is a multiple of $I = \mathbf{e}_{012}$:

$$
\ell \wedge P = (a p + b q + c)\,I
$$

The number is the left side of the line's equation with the point inserted. It is zero if
the point lies on the line. If the line has size 1 and the point has weight 1, it is their
distance, with a sign that tells the sides apart. The library offers the same number without
the $I$, as $\ell \vee P$.

```rust
{{#include ../../code/examples/ch17_points_and_lines.rs:join}}
```

```text
{{#include ../../code/output/ch17_points_and_lines.txt:9:11}}
```

The line from $(1, 0)$ to $(4, 4)$ has the size 5. The distances are positive on its left
and negative on its right, as with the areas in Chapter 3. You can check the first one with
the formula: $(-4 \cdot 0 + 3 \cdot 5 + 4)/5 = 3.8$.

The program also prints the *foot*, the point of the line nearest to the given one. The
formula is the projection of Chapter 14 with the roles exchanged. A point has a higher grade
than a line, so here the line is contracted into the point:

```rust
{{#include ../../../bladeworks/src/pga2.rs:projective}}
```

Now for the full product of two lines. For unit lines it is

$$
\ell\,m = \cos\theta + \sin\theta\;P
$$

with the angle $\theta$ from $\ell$ to $m$, and the point $P$ in which they cross. One
product contains the answer to both questions, *at what angle* and *where*. In the example,
the wall $x = 3$ and the line $x + y = 5$ cross at 45° in the point $(3, 2)$:

```rust
{{#include ../../code/examples/ch17_points_and_lines.rs:product}}
```

```text
{{#include ../../code/output/ch17_points_and_lines.txt:13}}
```

Divide the bivector by $0.707$ and you have
$\mathbf{e}_{12} + 3\,\mathbf{e}_{20} + 2\,\mathbf{e}_{01}$. The factor in front, the sine,
has a practical meaning too. Where two lines cross at a small angle, the crossing is badly
determined, because a small error in one line moves it a long way. The weight warns you.

For parallel lines the sine is zero, and the crossing is at infinity. Its `norm` is then
zero, but its `ideal_norm`, the size of the part with $\mathbf{e}_0$, is the distance
between the lines.

## Moving things

A unit point satisfies

$$
P^2 = (\mathbf{e}_{12} + p\,\mathbf{e}_{20} + q\,\mathbf{e}_{01})^2 = -1
$$

because every term with $\mathbf{e}_0$ drops out, once with $\mathbf{e}_0^2 = 0$ and once
because the mixed terms cancel. Every point of the plane is an "imaginary unit" of its own.
You know what to do with a bivector that squares to $-1$: put it into an exponential,

$$
R = e^{-\theta P/2} = \cos\tfrac{\theta}{2} - \sin\tfrac{\theta}{2}\;P
$$

and you have the rotation by $\theta$ **around the point** $P$. It is the product of two
mirrors that cross in $P$ at the angle $\theta/2$, just as in Chapter 6. The point 0 is no
longer special.

If the two mirrors are parallel, the same product is a translation. By the vector
$\mathbf{t}$ it is

$$
T = 1 - \tfrac12\,\mathbf{e}_0\,\mathbf{t}
$$

This is the exponential of a point at infinity, whose series ends after two terms. The
library uses the versors of Chapter 16 as they are:

```rust
{{#include ../../../bladeworks/src/pga2.rs:motions}}
```

```rust
{{#include ../../code/examples/ch17_points_and_lines.rs:motions}}
```

```text
{{#include ../../code/output/ch17_points_and_lines.txt:15:17}}
```

A quarter turn around $(4, 4)$ carries $(1, 0)$ to $(8, 1)$. The same versor moves the line
$y = 0$: the output $8\,\mathbf{e}_0 - \mathbf{e}_1$ is the line $x = 8$. Points, lines, and
whatever you build from them all go through one function, `apply`.

### Every motion has a center

Turn a sheet of paper on your desk, and then push it somewhere else. Is there a single
rotation that does the same? In matrix form this question takes a small calculation. Here
you can see the answer without one. An even versor of `Pga2` consists of a number and a
bivector, and in this algebra *every* bivector is a point. If it is a finite point, the
motion is a rotation around it. If it is at infinity, the motion is a translation. There is
nothing else.

![A flag is turned by 90° around its foot and then shifted. One rotation around the center does the same.](../images/ch17-center.svg)

So to find the center, look at the bivector part:

```rust
{{#include ../../code/examples/ch17_points_and_lines.rs:center}}
```

```text
{{#include ../../code/output/ch17_points_and_lines.txt:19:22}}
```

A quarter turn around the origin and a shift by 10 to the right are together a quarter turn
around $(5, 5)$. The next lines show the exception. A turn by 90°, followed by the turn
back, is nothing at all, *if* the second center is the same. Around a different center the
angles cancel and a translation remains: $1 + 4\,\mathbf{e}_{02}$ is the shift by $(0, -8)$.
A car that turns its wheels left and then right by the same amount ends up in the next lane.

## Points with weights

So far the weight was a nuisance to divide by. It can also be put to use. Give a point the
weight $m$, a mass, and add several such points. The weights add up, and so do the products
of mass and position, and `position` divides one by the other. That is the definition of the **center
of mass**:

```rust
{{#include ../../code/examples/ch17_points_and_lines.rs:mass}}
```

```text
{{#include ../../code/output/ch17_points_and_lines.txt:24:25}}
```

A hole is a negative mass. August Ferdinand Möbius built a whole geometry on this idea in
1827, in his book *Der barycentrische Calcul*. The homogeneous coordinates of today's
graphics cards go back to it.

## At work: surveying a site

**Physics and measurement.** You want the position of a chimney that you cannot walk to.
From two stations with known coordinates you measure its bearing, the direction in degrees
clockwise from north. Each measurement gives a line of sight, and the chimney is where they
cross. A line of sight is the join of the station with a point at infinity:

```rust
{{#include ../../code/examples/ch17_survey.rs:sight}}
```

Careful surveyors use a third station. Its line never passes exactly through the crossing of
the other two, and the three lines form a small triangle, the *triangle of error*.

![Three lines of sight that do not quite meet. The triangle is drawn much larger than in a real survey.](../images/ch17-bearings.svg)

```rust
{{#include ../../code/examples/ch17_survey.rs:bearings}}
```

```text
{{#include ../../code/output/ch17_survey.txt:1:3}}
```

The three crossings agree to within fifteen centimeters. Their norms are the sines of the
angles between the lines. The lines from B and C cross at the smallest angle, and this
crossing is the least reliable one. How large is the triangle?

```rust
{{#include ../../code/examples/ch17_survey.rs:triangle}}
```

```text
{{#include ../../code/output/ch17_survey.txt:4:6}}
```

Everything is a join. A line and a point give a distance, and three points give the area of
a parallelogram, twice that of the triangle. The sum of the three corners, each with the
weight 1, is their center of mass, a reasonable estimate for the chimney. A better one would
trust sharp crossings more than flat ones, and that is a matter of statistics. The bearings
are rounded to 0.01°, which is about 10 cm at a distance of 600 m, so the triangle has the
size we should expect. If it were a hundred times larger, somebody would have read a number
wrong. With two stations, nobody would notice.

**Computer science.** Chapter 3 tested with signs of areas whether two segments cross. It
did not say *where*, because that needs a division, and divisions leave the whole numbers.
With weights, the division can wait:

```rust
{{#include ../../code/examples/ch17_survey.rs:whole}}
```

```rust
{{#include ../../code/examples/ch17_survey.rs:pipes}}
```

```text
{{#include ../../code/output/ch17_survey.txt:8:9}}
```

Everything here is exact. The four signs decide whether the segments cross, without
rounding, and the result is a fraction with a common denominator, about $(58.98, 37.72)$.
Exact arithmetic has a price: the numbers grow with every step, and an `i64` overflows
sooner than you would like. Volume 4, Chapter 5 deals with that.

Whole numbers also make good tests. In the fourth century, Pappus of Alexandria wrote down
that if you take three points on each of two lines and connect them crosswise, the three
crossings always lie on a line. The library checks him with 200 random drawings, and not
merely "up to $10^{-9}$":

```rust
{{#include ../../../bladeworks/src/pga2.rs:pappus}}
```

Some of the 200 drawings contain parallel lines or points that coincide. The test needs no
exceptions for them.

## Which way up?

Many books and programs do the opposite: points are vectors,
$\mathbf{e}_0 + p\,\mathbf{e}_1 + q\,\mathbf{e}_2$, and lines are bivectors, joined with
$\wedge$. That is our complement, so each convention is the other one seen in a mirror:

| | Points are vectors | Lines are vectors (this course) |
|---|---|---|
| Join two points | $P \wedge Q$ | $P \vee Q$ |
| Cross two lines | $\ell \vee m$ | $\ell \wedge m$ |
| A product of two vectors is | not a motion of the plane | a rotation or a translation |
| Common in | computer vision, projective geometry | robotics, motion, this course |

If you only join and cross, both do the same work, and points as vectors look more natural.
The third row is the reason for our choice. Motions are made of mirrors, mirrors are
vectors, and the mirrors of the plane are lines.

And do you need this algebra at all? For one intersection in a program, the formula from a
textbook is shorter and faster, and 3×3 matrices move points as well as versors do. The
algebra pays off when a problem mixes lines, points, distances and motions, because then you
would otherwise need a page of separate formulas, each with its own special case.

## Common confusions

**"Is $\mathbf{e}_{12}$ the origin or the plane?"** In `G2` it is the plane, in `Pga2` the
point in which the lines $x = 0$ and $y = 0$ cross. The blade is the same; the algebra gives
it a meaning. Rust's types keep the two apart.

**"My reflected point has a negative weight."** That is right. Mirrors turn
$\mathbf{e}_{12}$ into $-\mathbf{e}_{12}$. The point is in the correct place, because
`position` divides by the weight. The sign only records that you look at the plane from the
other side.

**"What is the vector $\mathbf{e}_0$ itself?"** The line on which all points at infinity
lie. Every other line crosses it once, in its own direction. It has the size 0, so it cannot
be a mirror.

**"Why does the order matter in $P \vee Q$?"** Because the line has a direction. $Q \vee P$
is the same line in the opposite direction, and left and right are exchanged.

## Summary

- A line is the vector $a\,\mathbf{e}_1 + b\,\mathbf{e}_2 + c\,\mathbf{e}_0$, with
  $\mathbf{e}_0^2 = 0$. A point is the bivector
  $\mathbf{e}_{12} + p\,\mathbf{e}_{20} + q\,\mathbf{e}_{01}$, up to a weight.
- Lines cross in $\ell \wedge m$, points are joined by $P \vee Q$, whose size is their
  distance.
- Parallel lines cross in a point with the weight 0. No special case is needed until you ask
  for coordinates.
- $\ell \vee P$ is the distance of a point from a line, positive on the left. The product of
  two unit lines is $\cos\theta + \sin\theta\;P$.
- $e^{-\theta P/2}$ is the rotation around $P$, and $1 - \frac12\,\mathbf{e}_0\,\mathbf{t}$
  the translation by $\mathbf{t}$. The bivector part of a motion is its center.
- Points with masses add up to their center of mass.

## Exercises

1. By hand: where do the lines $x + 2y = 7$ and $3x - y = 0$ cross? Write both as vectors
   and multiply.
   *Hint:* the coefficient of $\mathbf{e}_{12}$ is the weight.

2. Show that the medians of a triangle, the lines from each corner to the middle of the
   opposite side, meet in one point. Do it with points $A$, $B$, $C$ of weight 1, without
   coordinates.
   *Hint:* the middle of $B$ and $C$ is $B + C$. What is $A + B + C$?

3. Two rotations by 180° around different points $P$ and $Q$, one after the other. Which
   motion is the result, and what does it have to do with $P$ and $Q$? Check with the
   library.
   *Hint:* the versors are $-P$ and $-Q$.

4. A sheet of paper lies on the desk, with one corner at $(0, 0)$ and the next one at
   $(21, 0)$. After somebody has moved it, they are at $(30, 10)$ and $(30, 31)$. Find the
   angle and the center of the motion.
   *Hint:* build the versor from a rotation and a translation, as in the text.

5. Write a function that takes the corners of a convex polygon, in counterclockwise order,
   and tells whether a point lies inside. Use `vee` only.
   *Hint:* on which side of every edge is an interior point?

6. In the survey, change the bearing from station B by 1°. Look at the triangle and at the
   three sines. Can you tell from the output *which* bearing is wrong?
   *Hint:* no. How many stations would you need?
