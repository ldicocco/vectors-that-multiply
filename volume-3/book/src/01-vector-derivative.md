# The Vector Derivative

A weather map shows arrows, one for the wind at each station. A meteorologist looks at them
and asks: does more air flow into this region than out of it? If so, the air has only one
way to go, and that is up. Rising air cools, and the water in it becomes clouds. No single
arrow answers the question. The answer is in the *differences* between neighboring arrows.

Volume 1, Chapter 21 introduced the tool for such questions, the vector derivative $\nabla$.
We defined it, met its two halves, and stopped there with a promise. This volume keeps it.
Everything that follows, electricity, light, spacetime and the electron, is written with
this one symbol, and the most important equations of the volume say that $\nabla$ of a field
equals its source. So we begin by learning to calculate with $\nabla$ as confidently as with
ordinary vectors.

**In this chapter you will learn:**

- the few rules that differentiate most fields of this volume without components;
- how the product rule survives when the order of factors matters;
- why $\nabla^2$ behaves like a number, and why $\nabla \wedge \nabla = 0$;
- how $\nabla F = 0$ in the plane is complex analysis, with the flow around a pillar as an
  example;
- how good a derivative from measured differences can be, and why the dual numbers have no
  such limit.

## What we have

A field $F(\mathbf{x})$ has a value at every point: a number, a vector, a plane, or a sum of
these. The vector derivative collects its changes along the axes,

$$
\nabla F = \mathbf{e}_1 \frac{\partial F}{\partial x} + \mathbf{e}_2 \frac{\partial F}{\partial y} + \mathbf{e}_3 \frac{\partial F}{\partial z}
$$

and multiplies each with its direction. The products are geometric products, so $\nabla$
takes a field of grade $r$ apart into two:

$$
\nabla F = \nabla \cdot F + \nabla \wedge F
$$

The first half has the grade $r - 1$, the second the grade $r + 1$. (The dot is the left
contraction $\rfloor$ of Volume 1. For $\nabla$ everybody writes a dot, and we follow.) For
a field of numbers, only the second half exists and is the gradient. For a field of vectors,
the first half is the divergence and the second half the rotation, a bivector. Volume 1 has
an example for each: a spring has a divergence, a turning disk a rotation, and the whirlpool
neither.

The definition uses basis vectors, but the result does not depend on them. Take another
frame of perpendicular unit vectors $\mathbf{f}_j$. The slope of $F$ along $\mathbf{e}_k$ is
the sum of the slopes along the $\mathbf{f}_j$, each times
$\mathbf{e}_k \cdot \mathbf{f}_j$. Insert this into $\nabla F$ and collect: the slope along
$\mathbf{f}_j$ is multiplied by
$\sum_k \mathbf{e}_k\,(\mathbf{e}_k \cdot \mathbf{f}_j) = \mathbf{f}_j$, and the definition
appears again with the other frame. So $\nabla$ belongs to the space and not to the axes.
You may choose the axes that make a calculation short.

## Rules

Here is the first calculation without components. In $n$ dimensions, what is
$\nabla(\mathbf{x}\,\mathbf{a})$, with a constant vector $\mathbf{a}$? Walking along
$\mathbf{e}_k$ changes $\mathbf{x}$ by $\mathbf{e}_k$, so the sum is
$\sum_k \mathbf{e}_k\,\mathbf{e}_k\,\mathbf{a} = n\,\mathbf{a}$. And
$\nabla(\mathbf{a}\,\mathbf{x})$ is $\sum_k \mathbf{e}_k\,\mathbf{a}\,\mathbf{e}_k$. We may
turn the axes such that $\mathbf{a}$ is parallel to one of them. This one contributes
$\mathbf{a}$, and each of the $n - 1$ others, being perpendicular, contributes
$-\mathbf{a}$. The sum is $(2 - n)\,\mathbf{a}$.

Most of the following rules need no more than this. In the table, $n$ is the dimension,
$\mathbf{a}$ is a constant vector, and $r = |\mathbf{x}|$ is the distance from the origin.

| Field | Vector derivative |
| :--- | :--- |
| $\mathbf{x}$ | $n$ |
| $\mathbf{x}^2$ | $2\mathbf{x}$ |
| $\mathbf{a} \cdot \mathbf{x}$ | $\mathbf{a}$ |
| $\mathbf{a} \wedge \mathbf{x}$ | $(1 - n)\,\mathbf{a}$ |
| $\mathbf{x}\,\mathbf{a}$ | $n\,\mathbf{a}$ |
| $\mathbf{a}\,\mathbf{x}$ | $(2 - n)\,\mathbf{a}$ |
| $r$ | $\mathbf{x}/r$ |
| $r^k$ | $k\,r^{k-2}\,\mathbf{x}$ |

The library can test such a table at random points, in the plane and in space, with the same
code. `vector_derivative` is the function from Volume 1:

```rust
{{#include ../../code/examples/ch01_rules.rs:rules}}
```

```text
{{#include ../../code/output/ch01_rules.txt:1:7}}
```

The last two rows of the table follow from the second. Since $r^2 = \mathbf{x}^2$, the chain
rule gives $2r\,\nabla r = 2\mathbf{x}$, and so on. The gradient of the distance is the unit
vector that points away from the origin. Walk that way, and the distance grows by one meter
per meter.

### The product rule

For two fields, the ordinary product rule holds in every single direction: first change $F$,
then change $G$. But $\nabla$ is a vector, and in the second term it cannot simply step over
$F$ to reach $G$:

$$
\nabla(F G) = (\nabla F)\,G + \sum_k \mathbf{e}_k\,F\,\frac{\partial G}{\partial x_k}
$$

The second sum has a common short notation, $\dot\nabla F \dot G$. The dots are *overdots*.
They mark which factor is differentiated, while the vector $\nabla$ stays where it is. (They
have nothing to do with time derivatives. Where both could occur, we write the sum.) If $F$
is a field of numbers, it does commute with everything, and the rule is the one you know:

$$
\nabla(f G) = (\nabla f)\,G + f\,\nabla G
$$

If $G$ is constant, it can wait outside on the right. These two special cases are enough for
nearly everything in this volume. Here is the most important one. Which power of the
distance makes the field $\mathbf{x}/r^k$ free of sources and rotation?

$$
\nabla\,\frac{\mathbf{x}}{r^k} = \left(\nabla\,r^{-k}\right)\mathbf{x} + r^{-k}\,\nabla\,\mathbf{x} = -k\,r^{-k-2}\,\mathbf{x}\,\mathbf{x} + n\,r^{-k} = (n - k)\,r^{-k}
$$

The answer is $k = n$. In the plane, the field $\mathbf{x}/r^2$ has the vector derivative
zero, everywhere except at the origin. In space it is $\mathbf{x}/r^3$, a vector of length
$1/r^2$. This is the inverse square law of Newton and Coulomb, and its exponent is the
dimension of space minus one. We did not put any physics into the calculation. We have only
asked which field around a point has no derivative anywhere else. Chapter 2 will turn this
field into the inverse of $\nabla$, and Chapter 4 into the field of a charge.

## Twice the derivative

What is $\nabla\nabla F$? The square of a vector is a number, and the same calculation holds
for $\nabla$. The products $\mathbf{e}_j\,\mathbf{e}_k$ with different $j$ and $k$ occur in
pairs with opposite signs, and the second derivatives that belong to them are equal, because
it does not matter in which order you differentiate. They cancel. What remains is

$$
\nabla^2 = \frac{\partial^2}{\partial x^2} + \frac{\partial^2}{\partial y^2} + \frac{\partial^2}{\partial z^2}
$$

This operator is called the **Laplacian**. It has no direction and does not mix grades. It
acts on every component of a field alone. Its meaning is easiest to see from differences. On
a line, the second difference $f(x+h) - 2f(x) + f(x-h)$ is twice the distance between the
value at $x$ and the average of its two neighbors. So $\nabla^2 f$ says how much the
surroundings of a point lie above the point itself, on average. Heat flows until this is
zero.

The cancellation of the mixed terms has a name of its own:

$$
\nabla \wedge \nabla = 0
$$

Two rules of vector calculus that students learn separately are both this line. The rotation
of a gradient is $\nabla \wedge \nabla f = 0$. The statement that "the divergence of a curl
is zero" is its dual: in space, the curl is $-I\,(\nabla \wedge \mathbf{v})$, and its
divergence is $-I$ times $\nabla \wedge \nabla \wedge \mathbf{v}$. Remember it as "the edge
of an edge is empty". Chapter 3 will take this literally.

There is one more way to read $\nabla^2$. Whoever solves $\nabla^2 \phi = J$ for a given $J$
has also solved $\nabla F = J$, with $F = \nabla\phi$. The Laplacian is an equation of
second order, and $\nabla$ is its square root. Remember this for Chapter 15, where Dirac
looks for a square root of an equation and finds the electron.

In the library, the function `laplacian` uses dual numbers whose parts are dual numbers, as
Volume 1 did for the curvature:

```rust
{{#include ../../../bladeworks/src/calculus.rs:laplacian}}
```

The factor `(e * e).scalar()` is 1 in the plane and in space. In spacetime it will be $-1$
for three of the four directions, and the same function will be the operator of waves.

## Complex analysis in one equation

In the plane, take a field with the values $f = u + v\,I$, a number and a multiple of the
unit area $I = \mathbf{e}_{12}$. As in Volume 1, Chapter 5, these are the complex numbers.
The vector derivative of $f$ is

$$
\nabla f = \mathbf{e}_1\left(\frac{\partial u}{\partial x} - \frac{\partial v}{\partial y}\right) + \mathbf{e}_2\left(\frac{\partial u}{\partial y} + \frac{\partial v}{\partial x}\right)
$$

(Use $\mathbf{e}_1 I = \mathbf{e}_2$ and $\mathbf{e}_2 I = -\mathbf{e}_1$.) If you have met
complex analysis, you know the two brackets. They are the equations of Cauchy and Riemann,
the condition for a complex function to have a derivative. A whole branch of mathematics
studies the solutions of the single equation

$$
\nabla f = 0
$$

in the plane. The complex coordinate of a point is $z = \mathbf{e}_1\mathbf{x}$, and by the
rule for $\mathbf{a}\,\mathbf{x}$, $\nabla z = (2 - n)\,\mathbf{e}_1$ is zero for $n = 2$
and in no other dimension. All powers of $z$ have the derivative zero as well, and so do
sums of powers with constant factors.

Why do the powers inherit it? The product rule gives
$\nabla(z\,z) = (\nabla z)\,z + \sum_k \mathbf{e}_k\,z\,\mathbf{e}_1\mathbf{e}_k$. In the
second term, complex numbers commute with each other, so $z$ can change places with
$\mathbf{e}_1\mathbf{e}_k$ and step out to the right. What is left in front of it is
$\nabla z$ again. The argument needs numbers that commute, and this is why the plane is
special: in space there are solutions of $\nabla F = 0$ in abundance, but the product of two
solutions is usually not a solution.

## At work: water around a pillar

**Engineering.** A wide river flows with the speed 1 along $\mathbf{e}_1$. How does it pass
a round pillar? If the water has no springs, does not turn, and does not feel friction, then
its velocity satisfies $\nabla\mathbf{v} = 0$. Far away, $\mathbf{v}$ must be
$\mathbf{e}_1$, and at the wall no water may flow into the stone.

We can build the solution from what we have. The function $1 - z^{-2}$ is a sum of powers of
$z$, and $\mathbf{e}_1$ is a constant on its right, so

$$
\mathbf{v} = \left(1 - z^{-2}\right)\mathbf{e}_1 = \mathbf{e}_1 - \mathbf{x}^{-1}\,\mathbf{e}_1\,\mathbf{x}^{-1}
$$

has the derivative zero outside of the origin. For the second form, note that
$\mathbf{x}^{-1} = z^{-1}\mathbf{e}_1$. This form shows the geometry. Far away, the second
term vanishes. At the wall of a pillar with the radius 1, $\mathbf{x}$ is a unit vector
$\mathbf{n}$ perpendicular to the wall. The sandwich $\mathbf{n}\,\mathbf{e}_1\,\mathbf{n}$
keeps the part of $\mathbf{e}_1$ along $\mathbf{n}$ and reverses the part along the wall
(Volume 1, Chapter 6). Subtract it from $\mathbf{e}_1$: the part through the wall cancels,
and the part along the wall doubles.

![The flow around a round pillar. At the two points in front and behind, the water stands still. At the sides it flows twice as fast as the river.](../images/ch01-cylinder.svg)

The program needs four lines for the field, and it tests a few powers of $z$ as well:

```rust
{{#include ../../code/examples/ch01_cylinder.rs:flow}}
```

```rust
{{#include ../../code/examples/ch01_cylinder.rs:check}}
```

```text
{{#include ../../code/output/ch01_cylinder.txt:1:1}}
```

For the speeds at the wall, one product answers both questions. The number in
$\mathbf{v}\,\mathbf{n}$ is the flow through the wall, and the size of the bivector is the
flow along it:

```rust
{{#include ../../code/examples/ch01_cylinder.rs:speeds}}
```

```text
{{#include ../../code/output/ch01_cylinder.txt:3:7}}
```

The angle is measured from the direction downstream, so $180°$ is the front of the pillar.
There the water stops. At the side it flows with twice the speed of the river, for a pillar
of any size. This is why the ground beside a bridge pillar is washed out, and why wind is
strongest at the corners of a tall building.

An honest word about the picture. It is symmetric, front to back, so the pressure behind the
pillar equals the pressure in front, and the river does not push the pillar at all. Every
swimmer knows better. Real water sticks to the wall, the layer at the wall does turn, and
behind the pillar this layer comes off and makes eddies. The equation $\nabla\mathbf{v} = 0$
describes the flow well in front of the pillar and beside it, and badly behind it. An
equation has to be right about the world, not only elegant.

## Measured derivatives

If a field is given as a formula, `vector_derivative` is exact up to rounding. Measurements
do not come as formulas. They come as numbers at a few places, and we must take differences:

$$
\nabla F \approx \sum_k \mathbf{e}_k\,\frac{F(\mathbf{x} + h\,\mathbf{e}_k) - F(\mathbf{x} - h\,\mathbf{e}_k)}{2h}
$$

How good is this? The test field is water that turns around a drain and runs into it:

```rust
{{#include ../../code/examples/ch01_rules.rs:field}}
```

```rust
{{#include ../../code/examples/ch01_rules.rs:differences}}
```

```text
{{#include ../../code/output/ch01_rules.txt:9:18}}
```

Each time the distance $h$ shrinks by a factor of 10, the error shrinks by a factor of 100.
That goes well up to a distance of about $10^{-5}$. Beyond that the error grows again,
because the two values agree in more and more digits, and the subtraction throws the common
digits away. You have seen the same curve in Volume 1, Chapter 20. The dual numbers do not
take a difference, so they have no best distance and no such limit.

## At work: will it rain?

**Physics.** Back to the weather map. The wind around a low-pressure area on the northern
hemisphere turns counterclockwise, and near the ground it also flows a little toward the
center. A simple model, with a west wind added:

```rust
{{#include ../../code/examples/ch01_weather.rs:wind}}
```

![The wind around a low-pressure area, with four stations around a place northeast of the center. Around the center all arrows also point a little inward.](../images/ch01-cyclone.svg)

Imagine a flat cylinder of air over a region, one kilometer high. Air near the ground can be
treated as incompressible for this purpose, so what flows in at the sides must flow out at
the top. If the divergence of the wind is $-6 \cdot 10^{-5}$ per second in the whole layer,
the air at its top rises with $6 \cdot 10^{-5} \cdot 1000$ meters per second, which is 6
centimeters per second. This is slow, but in ten hours it lifts the air by two kilometers.

Four stations around the place, each at a distance of 100 km, give the derivative:

```rust
{{#include ../../code/examples/ch01_weather.rs:stations}}
```

```text
{{#include ../../code/output/ch01_weather.txt}}
```

The numbers for divergence and rotation are in units of $10^{-5}$ per second. The first row
can be checked by hand. At the center the formula for the wind is
$\mathbf{x}\,\mathbf{e}_{12}$ minus a quarter of $\mathbf{x}$, times $12000/90000 = 0.133$
meters per second and kilometer. The rotation of $\mathbf{x}\,\mathbf{e}_{12}$ is 2 and the
divergence of $\mathbf{x}$ is also 2, so the rotation is 0.267 and the divergence $-0.067$
in these units, which are thousandths per second.

The stations smooth the field. In the center, where it changes most, they find about ten
percent too little. For the question of the meteorologist, this is good enough. The large
number is the rotation, and it is easy to measure. The divergence is a small difference
between strong winds, so an error of 1 m/s at a single station would ruin it. (With our
distances it changes the divergence by $1/200000$ per second, or 0.5 in the units of the
table.) That is a property of the weather and not of the formula, and it is one reason why
rain is harder to forecast than wind.

The west wind has not left a trace in the table. It is the same everywhere, and $\nabla$
sees only changes.

## Common confusions

**"Is $\nabla \cdot \mathbf{v}$ the same as $\mathbf{v} \cdot \nabla$?"** No. The first is a
number at every point, the divergence. The second is an operator that still waits for a
field: "the change along $\mathbf{v}$". The symbol $\nabla$ multiplies like a vector, but it
also differentiates what stands to its right.

**"If $\nabla F = 0$, then $F$ is constant."** That is so on a line, where walking along the
single axis is all there is. In more dimensions, changes along different axes can cancel in
the sum. The flow around the pillar is not constant at all.

**"The divergence of $\mathbf{x}/r^3$ must be positive, since the arrows point apart."**
They point apart, and they also get shorter. The two effects cancel exactly for the inverse
square law in three dimensions, and for no other power.

**"The overdot means a time derivative."** In mechanics it does. In a product with $\nabla$
it marks the factor to be differentiated. The context decides, and in this volume we avoid
situations where it does not.

## Summary

- $\nabla$ is a vector of derivatives. It raises and lowers the grade at the same time, and
  it does not depend on the axes.
- $\nabla\mathbf{x} = n$, $\nabla\mathbf{x}^2 = 2\mathbf{x}$ and
  $\nabla(\mathbf{a} \cdot \mathbf{x}) = \mathbf{a}$, together with the product rule,
  differentiate most fields.
- In a product, a constant on the right can wait outside. A factor on the left stands in the
  way, and the overdot notation $\dot\nabla F \dot G$ keeps track of it.
- $\mathbf{x}/r^n$ is the field around a point that has $\nabla F = 0$ everywhere else. In
  space this is the inverse square law.
- $\nabla^2$ is the Laplacian, an operator without a direction. $\nabla \wedge \nabla = 0$
  contains "curl of a gradient" and "divergence of a curl".
- In the plane, $\nabla f = 0$ is the condition of Cauchy and Riemann, and powers of
  $z = \mathbf{e}_1\mathbf{x}$ satisfy it.
- Differences of measured values approximate $\nabla F$ with an error proportional to $h^2$,
  until rounding or noise takes over.

## Exercises

1. Compute $\nabla(\mathbf{a}\,\mathbf{x}\,\mathbf{a})$ for a unit vector $\mathbf{a}$ in
   space, first with the rules and then by thinking about what the field looks like.
   *Hint:* $\mathbf{a}\,\mathbf{x}\,\mathbf{a}$ keeps the part along $\mathbf{a}$ and
   reverses two others.
2. A planet consists of a uniform material. Inside it, gravity is $-g\,\mathbf{x}/R$, and
   outside $-g R^2\,\mathbf{x}/r^3$. Compute $\nabla$ of both. What does the result say
   about where the sources of gravity are? *Hint:* use the formula for $\mathbf{x}/r^k$ with
   $k = 0$ and $k = 3$.
3. Show that $\nabla(\mathbf{x} \rfloor B) = 2B$ and $\nabla(\mathbf{x} \wedge B) = B$ for a
   constant bivector $B$ in space. *Hint:* take $B = \mathbf{e}_{12}$. Which of the three
   directions change the first field, and which the second? The sum of both is
   $\nabla(\mathbf{x} B)$.
4. Add a circulation to the flow around the pillar: the whirlpool of Volume 1, Chapter 21,
   times a constant. Test that the sum still has the derivative zero and does not flow
   through the wall. Where are the two points at which the water stands still now?
   *Hint:* for a strong whirlpool there are none left on the wall. This is a rough model of
   the lift of a rotating ball.
5. In `ch01_weather`, add a random error of up to 0.5 m/s to every measured component, and
   print the divergence for distances of 50, 100, 200 and 400 km between the center and the
   stations. Which distance would you choose? *Hint:* one error falls with the distance, the
   other grows with it.
