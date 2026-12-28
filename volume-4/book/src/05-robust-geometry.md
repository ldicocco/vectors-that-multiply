# Robust Geometry

Three points, one question: does the path through them turn left or right? Volume 1 answers
it with the sign of $(\mathbf{b} - \mathbf{a}) \wedge (\mathbf{c} - \mathbf{a})$. If the
points are nearly in line, this area is tiny. Then the rounding errors are of the same size,
and the sign is a matter of luck.

A length that is slightly wrong does no harm. A sign that is wrong does. An algorithm that
builds a fence around points, or divides a surface into triangles, decides its next step
with such signs. If they contradict each other, it arrives at a shape that cannot exist, or
it crashes, or it runs forever. This chapter is about getting the sign right *every* time,
and paying for exactness only when it is needed.

**In this chapter you will learn:**

- why rounding errors break algorithms whose formulas are correct;
- a type of numbers that knows how wrong it can be;
- how to compute exactly with ordinary floats;
- how to combine the two, so that certainty costs a few nanoseconds;
- why four questions about lines, planes, circles and spheres are one operation.

## A picture of the damage

Take the line through the points $(12, 12)$ and $(24, 24)$, and ask about points near
$(\frac12, \frac12)$. The answer is easy: a point with $y > x$ is on one side, one with
$y < x$ on the other. Between ½ and 1, floats have a distance of $2^{-53}$. The program
moves the point in these smallest possible steps, and asks the formula of Volume 1:

```rust
{{#include ../../code/examples/ch05_orientation_map.rs:grid}}
```

The steps to the right are $i$, the steps upward $j$. The border between $+$ and $-$ should
be the diagonal of the picture. This is what comes out:

```text
{{#include ../../code/output/ch05_orientation_map.txt:1:25}}
```

There is no diagonal. There are blocks. In most of them the formula claims that the point is
*on* the line, although it is not. The figure shows larger grids. The left one belongs to
the same two points, and the others to two other pairs of points on the line $y = x$. In
some places, the answer is not only undecided but the opposite of the truth.

![The answers of plain floats next to a line that is given by three different pairs of points. Blue: left. Red: right. White: on the line. The true border is the dashed diagonal.](../images/ch05-orientation.svg)

The size of the errors is no scandal. A point is misjudged only if its distance from the
line is below $10^{-14}$. The trouble is that the answers *contradict each other*. For three
points in line, one call may say "left" for $(a, b, c)$ and another one "left" for
$(c, b, a)$. No arrangement of three points in the plane has this property. An algorithm
that was proved correct for points knows nothing about such a situation.

Lutz Kettner, Kurt Mehlhorn, Sylvain Pion, Stefan Schirra and Chee Yap collected such
pictures and the resulting failures in *Classroom Examples of Robustness Problems in
Geometric Computations* (2004). The example above follows theirs.

A popular repair is to replace "greater than 0" by "greater than $10^{-9}$". It moves the
problem to another place. Now the points whose area is close to $10^{-9}$ are judged by
luck, and in addition the test depends on whether you measure in meters or in millimeters.

## A number that knows its error

Every operation on floats returns the exact result, rounded to the nearest float. For `f64`,
this changes it by at most a part $2^{-53}$ of its size. So the computer can keep an account
of its own errors. Next to each value, we store a bound for its distance from the true value:

```rust
{{#include ../../../bladeworks/src/exact.rs:bounded}}
```

For a sum, the two bounds are added. For a product, $(a \pm \alpha)(b \pm \beta)$ is wrong
by at most $a\beta + b\alpha + \alpha\beta$. In both cases the new rounding error is added.
The bound itself is computed with floats too, and could be rounded down. The factor at the
end takes care of this.

At the end of a calculation, the method `sign` compares. If the value is larger than its
bound, the true value has the same sign. If not, the answer is `None`: *I do not know.*
That is more than a float ever says.

> [!NOTE]
> The method `sign` first used `total_cmp`, the comparison that is recommended for sorting
> floats. The test at the end of this chapter failed. For `total_cmp`, the number $-0.0$ is
> smaller than $0.0$, and a sum that was exactly zero was called negative.

## Exact arithmetic with floats

What do we do in the case of `None`? We compute the same formula again, without any rounding.
You might think of fractions, or of whole numbers with hundreds of digits. There is a more
elegant way, which uses the floating-point unit itself.

When two floats are added, the rounding error is itself a float. And one can compute it:

```rust
{{#include ../../../bladeworks/src/exact.rs:two}}
```

Read `two_sum` as if there were no rounding. Then `from_b` is $b$, `from_a` is $a$, and the
result of the last line is zero. *With* rounding, it is exactly what was lost. This is a
theorem about floating-point numbers, found by Ole Møller and by Donald Knuth. For the
product, processors have an instruction that computes $ab + c$ and rounds only once.
`a.mul_add(b, -product)` is the difference between the true product and the rounded one, and
it fits into a float.

So a number can be written as a sum of several floats, such as $1 + 10^{-30}$, which no
single float can represent. Such a sum is called an *expansion*:

```rust
{{#include ../../../bladeworks/src/exact.rs:expansion}}
```

`plus` carries a float through all parts. At each part, the sum goes on and the error stays.
To multiply, take all pairs, and add up the products and their errors. Nothing is ever lost.
The parts do not overlap, so the last one is larger than all others together, and its sign
is the sign of the number.

This method comes from Jonathan Richard Shewchuk, *Adaptive Precision Floating-Point
Arithmetic and Fast Robust Geometric Predicates* (1997). His version is faster than ours. It
avoids the lists, and uses the first approximation instead of starting again.

The method works as long as no number becomes too large or too small for a float. For
coordinates between about $10^{-48}$ and $10^{50}$ in size, or zero, there is no danger. And
note what "exact" means here. The *input* is taken at face value. If the points were rounded
before, the answer is right for the rounded points.

## First quick, then exact

Now combine the two. A question is a formula whose sign we want to know. It is written once,
for any type of coefficients:

```rust
{{#include ../../../bladeworks/src/exact.rs:question}}
```

The method `sign` evaluates it with `Bounded`. Only if this does not give an answer does it
evaluate the formula again, with `Expansion`. The question about left and right looks like
this:

```rust
{{#include ../../../bladeworks/src/exact.rs:area}}
```

There is a subtle point in the first line. The difference $b - a$ is a formula too, and it
can be rounded. An expansion of the already rounded difference would be exact arithmetic
with wrong numbers. So the coordinates are converted first, and subtracted afterward.

| One sign | Plain floats | `Turn` |
|---|---|---|
| points in random places | 0.5 ns (0.5 to 0.7) | 3.3 ns (3.1 to 4.2) |
| points along a road | 0.5 ns (0.4 to 0.8) | 138 ns (123 to 171) |

(Apple M4 Pro, Rust 1.101, `ch05_convex_hull times`.)

If the points are scattered, the exact calculation practically never happens, and certainty
costs three nanoseconds. For points nearly in line it happens often, and is expensive. In
that case plain floats would have given a quick and wrong answer.

## Four questions, one operation

There are relatives of this question in space and for circles. They are the working parts of
nearly every program that builds meshes:

- On which side of the plane through $\mathbf{a}$, $\mathbf{b}$, $\mathbf{c}$ is
  $\mathbf{d}$?
- Is $\mathbf{d}$ inside of the circle through $\mathbf{a}$, $\mathbf{b}$, $\mathbf{c}$?
- Is $\mathbf{e}$ inside of the sphere through four points?

Textbooks give a determinant for each. In geometric algebra all are the same operation. The
first is a volume,

$$
(\mathbf{b}-\mathbf{a})\wedge(\mathbf{c}-\mathbf{a})\wedge(\mathbf{d}-\mathbf{a})
$$

For the circle, remember Volume 1, Chapter 19. Lift each point of the plane to a paraboloid,
to the height $x^2 + y^2$ above it. Then points on a circle are lifted to points in a common
plane, and points inside of the circle lie below that plane. So *inside a circle* becomes
*on which side of a plane*, and the answer is the volume of the three lifted vectors, seen
from the fourth point. The sphere works the same way, one dimension higher.

```rust
{{#include ../../../bladeworks/src/exact.rs:lifted}}
```

The function `outer` multiplies the vectors with the sparse engine of Chapter 1. It accepts
numbers of any type, and here they are bounded floats or exact expansions. We have written
no determinant. For a library that answers millions of such questions, one would generate the
formulas as in Chapter 3. That is Exercise 5.

The test does not trust any of this. It uses points with whole-number coordinates, many of
them nearly or exactly in special position, and compares the signs with determinants in
integers of 128 bits. For small whole numbers these are exact, and they have nothing in
common with our code:

```rust
{{#include ../../../bladeworks/src/exact.rs:test}}
```

## At work: a fence along a road

Surveyors have set 200 marks along a straight road, and want the shortest fence around all of
them. This is the *convex hull*. A well-known method sorts the marks from left to right and
goes along them. When the path turns right at a mark, the mark is inside of the fence, and
is taken away again. Walking forth gives the lower half of the fence, walking back the upper
half.

```rust
{{#include ../../code/examples/ch05_convex_hull.rs:hull}}
```

The only thing that this function wants to know about geometry is whether three points turn
left. It gets the answer from a closure, so that we can run it with plain floats and with
exact signs. On a straight road, everything depends on that answer. The marks are in line,
except that their coordinates were rounded:

```rust
{{#include ../../code/examples/ch05_convex_hull.rs:road}}
```

Afterward, an inspector checks the fence, with exact signs. Does each corner turn left, and
is no mark outside?

```rust
{{#include ../../code/examples/ch05_convex_hull.rs:check}}
```

```text
{{#include ../../code/output/ch05_convex_hull.txt}}
```

With plain floats, 93 of 100 fences leave marks outside. All corners turn left, so the
result *looks* like a hull, and no program would notice. That is the dangerous kind of
error. With exact signs, all fences are right. The first one is not a fence with a small
error of rounding. It is the answer to a different question.

Does it matter, if the marks outside are off by $10^{-16}$ of a meter? For the fence, no.
But suppose the next step of the program divides the area between the fence and the marks
into triangles, and relies on every mark being inside. Then it matters whether this is true,
and not by how much it is false. Programs for meshes, maps and machining are built from such
steps, one on top of the other.

The last two lines say how often the quick test was enough. Along the road it was in 63% of
the cases, and for scattered marks in all of them.

## Common confusions

**"Use more digits, and the problem goes away."** It gets rarer, which makes it harder to
find. With any fixed number of digits, there are points for which they are not enough.

**"Exact arithmetic makes the result exact."** It makes the *decision* consistent with the
input. A measured point has an error of millimeters, before and after.

**"Rust is safe, so this cannot happen."** Memory safety does not protect against a wrong
sign. The function `hull` never crashes. It returns something wrong.

**"Then I should use exact numbers everywhere."** Only where a sign decides about the
structure of something. For positions, lengths and angles, ordinary floats are right.

## Summary

- Near the border between two answers, rounding errors decide, and the answers contradict
  each other. Algorithms that rely on them can fail, even if the errors are tiny.
- `Bounded` carries a bound for its error through a calculation. If the value is larger than
  the bound, the sign is certain.
- The error of a sum or a product of floats is a float, and can be computed. An expansion is
  an exact number made of such parts.
- A question is a formula that is generic over its numbers: first evaluated with bounds, and
  only if necessary exactly.
- Orientation in the plane and in space, and the tests for circle and sphere, are signs of
  outer products, of plain or of lifted points.

## Exercises

1. Show with a calculation on paper that `two_sum(1.0, 1e-30)` returns `(1.0, 1e-30)`. What
   are `from_b` and `from_a`? *Hint:* $1 + 10^{-30}$ is rounded to 1.

2. Find three points for which `plain` answers "left" for $(a, b, c)$ and also for
   $(c, b, a)$. *Hint:* search the grid of 256 by 256 points in `ch05_orientation_map`.
   About one in 230 of them does it. The small map in the text has none. Can this happen
   with `Turn`?

3. Sort the marks of the road along the *direction* of the road instead of by $x$. Is the
   comparison of two marks still exact? *Hint:* the inner product with the direction is
   rounded. Write it as a `Question`.

4. Write a `Question` that says which of two points is closer to a third. *Hint:* the
   difference of two squared distances. No square root is needed, which is fortunate, since
   the root of an expansion is not an expansion.

5. Generate the formula of `Side` with the generator of Chapter 3, and use it in
   `value`. How much faster does the first, quick evaluation get? *Hint:* the layouts are
   three vectors of `G3`, and the result has one number.

6. The bound in `Bounded` is computed at run time. Shewchuk computes it once for the whole
   formula: the sign of `Turn` is right if the area is larger than $c$ times the sum of the
   sizes of the two products, with a constant $c$ of about $3 \cdot 2^{-53}$. Explain where
   the 3 comes from. *Hint:* each of the two products contains two differences and one
   multiplication. What else is rounded, and what does it depend on?
