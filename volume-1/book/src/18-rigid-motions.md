# Rigid Motions in Space

Pick up a book and put it down somewhere else, turned any way you like. However complicated
your movement was, the same result can be reached by one simple motion: a turn around some
axis, combined with a slide along the same axis, like a nut on a bolt. This is the theorem
of Chasles, and it is a surprising fact about the space we live in.

In most software, a rigid motion is a rotation and a translation, stored side by side and
combined by a rule that is easy to get in the wrong order. In the projective algebra of
space it is a single element, a **motor**, and the axis of the bolt can be read off its
logarithm. The step from the plane to space is short. Everything from Chapter 17 carries
over, with planes in the role of lines.

**In this chapter you will learn:**

- planes, points and lines in `Pga3`, and how to intersect and join them;
- motors: rotation and translation in one element with eight numbers;
- the screw axis, and the exponential that has it as its exponent;
- how to move evenly from one pose to another;
- how motors compare with matrices and dual quaternions, in numbers and in cost.

## Planes, points and lines

In space, the mirrors are planes. So the vectors of `Pga3` stand for planes, and the plane
$ax + by + cz + d = 0$ is

$$
\pi = a\,\mathbf{e}_1 + b\,\mathbf{e}_2 + c\,\mathbf{e}_3 + d\,\mathbf{e}_0
$$

with $\mathbf{e}_0^2 = 0$ as before. Two planes cross in a line, so $\pi_1 \wedge \pi_2$, a
bivector, is a **line**. Three planes meet in a point, so a **point** has grade 3:

$$
P = \mathbf{e}_{123} + x\,\mathbf{e}_{032} + y\,\mathbf{e}_{013} + z\,\mathbf{e}_{021}
$$

The library writes this down in the module `pga3`:

```rust
{{#include ../../../bladeworks/src/pga3.rs:elements}}
```

The rule from the plane still holds: **wedge to cross, vee to join.** Two points $P \vee Q$
give a line, and three points $P \vee Q \vee R$ give a plane. A plane and a line meet in the
point $\pi \wedge L$. For a plane of size 1, $\pi \vee P$ is the distance of the point,
positive on the side to which the normal points. If you see the three corners $P, Q, R$ in
counterclockwise order, that is your side.

As an example, take a sloping table top through three points, and a drill that comes down
vertically:

```rust
{{#include ../../code/examples/ch18_screw.rs:elements}}
```

```text
{{#include ../../code/output/ch18_screw.txt:1:5}}
```

The plane is $-0.447\,y + 0.894\,z - 0.894 = 0$. You can check that $(1, 0.4, 1.2)$
satisfies the equation. The hole is straight below the tip of the drill, 1.8 away, but the
nearest point of the table is another one, and it is only 1.61 away.

### Lines have six numbers

There are six basis bivectors, so a line has six coefficients. Three of them, those of
$\mathbf{e}_{23}$, $\mathbf{e}_{31}$ and $\mathbf{e}_{12}$, give the direction, as the plane
perpendicular to the line. The other three contain $\mathbf{e}_0$ and say where the line is.
For the line through $P$ and $Q$ they are
$\mathbf{e}_0 \wedge (\mathbf{p} \times \mathbf{q})$, and the size of the line is the
distance of $P$ and $Q$. Julius Plücker introduced these six numbers in the 19th century,
long before anybody saw an algebra behind them.

Not every bivector is a line. Six numbers are too many. A line in space has only four
degrees of freedom, and one more number is the size, which makes five. The product of two
vectors satisfies $L \wedge L = 0$, and that is the missing condition. What are the
bivectors that violate it? Keep the question in mind. The answer is the subject of this
chapter.

Two lines in space usually miss each other. Their join is a number, and it answers how
closely. For unit lines, $|L_1 \vee L_2|$ is the distance times the sine of the angle
between them:

```rust
{{#include ../../code/examples/ch18_screw.rs:bores}}
```

```text
{{#include ../../code/output/ch18_screw.txt:7}}
```

If the first bore has a radius of 4 mm and the second one of 5 mm, there is 1 mm of metal
left between them. The formula divides by the sine, so parallel lines need a different one.
An exercise asks for it.

## Motors

A rotation is a product of two planes that cross, and a translation of two that are
parallel. With a unit line $L$ as the axis, and a vector $\mathbf{t}$ for the shift,

$$
R = e^{-\theta L/2}, \qquad T = 1 - \tfrac12\,\mathbf{e}_0\,\mathbf{t}
$$

Unit lines square to $-1$, like the points of the plane. The rotors of Chapter 8 are the
case in which $L$ passes through the origin. Then the line has no part with $\mathbf{e}_0$,
and $\mathbf{e}_{12}$ is the third axis. In the plane, you turned *around* the point
$\mathbf{e}_{12}$. In space, you turn around the line $\mathbf{e}_{12}$. In both cases you
turn *in* the plane with this name.

Every product of such elements is an even versor of `Pga3`. It has a name of its own, **motor**,
because it moves things. There are eight even blades, so a motor has eight numbers. The
library defines no new type for motors, because `Versor<Pga3>` is just that. It adds the
constructors:

```rust
{{#include ../../../bladeworks/src/pga3.rs:motors}}
```

Motors compose with `*`, and the second motion stands on the left, as for rotors. They act
with `apply` on points, lines and planes. Nobody has to remember that a normal turns but
does not shift, or how the six numbers of a line change under a motion. The sandwich knows
it.

## Screws

Turn a bolt. It turns around its axis and slides along it at the same time, and the two do
not disturb each other. You could also turn first and slide afterwards. As in the last
sections of Chapter 16, two motions that commute have one common exponential, the
exponential of the sum. What is the sum here?

The slide along $L$ is generated by a bivector at infinity. In `Pga3` there is a short way
to write it. The unit volume $I = \mathbf{e}_{0123}$ squares to zero, and it commutes with
every bivector. The product $I L$ keeps the three numbers for the direction of $L$, but
attaches them to $\mathbf{e}_0$. That is exactly the generator of a translation along the
line, up to its sign. So for a turn by $\theta$ and a slide by $d$:

$$
M = e^{-\Theta/2}, \qquad \Theta = (\theta - d\,I)\,L
$$

A positive $d$ moves the way a right-handed screw advances. Now look at the square of the
exponent:

$$
\Theta \wedge \Theta = 2\theta d\,I
$$

It is zero only if the motion is a pure turn or a pure slide. So this is what the other
bivectors are: **a line with a slide is a screw**, and every bivector of `Pga3` is one.

![A plate moves along a screw: it turns around the axis L and slides along it.](../images/ch18-screw.svg)

In code, a screw is a small struct, and the formula is its conversion into a motor:

```rust
{{#include ../../../bladeworks/src/pga3.rs:screw}}
```

A normal M8 bolt advances by 1.25 mm in each turn. Give it three and a quarter turns:

```rust
{{#include ../../code/examples/ch18_screw.rs:bolt}}
```

```text
{{#include ../../code/output/ch18_screw.txt:9:13}}
```

The mark on the head has moved by a quarter turn, from $(9, 0)$ to $(5, 4)$, and up by
$3.25 \cdot 1.25 = 4.0625$ mm. The two orders of turning and sliding give the same motor.
Note that the motor has forgotten the three complete turns. It knows where things end up,
not how they got there.

### A number with a slide in it

The factor $\theta - d\,I$ is made of an ordinary number and a multiple of something that
squares to zero. We met such numbers in Chapter 11, under the name of dual numbers. For them
every power series stops early, because $I^2 = 0$. In particular

$$
\cos(\varphi + \delta\,I) = \cos\varphi - \delta\,\sin\varphi\;I
$$

and similarly for the sine. With $\varphi = \theta/2$ and $\delta = -d/2$, the exponential
of a screw is therefore only the formula for a rotor, with a dual number as the angle:

$$
M = \cos\tfrac{\theta - dI}{2} - \sin\tfrac{\theta - dI}{2}\;L
$$

Written out, that is a motor with its eight coefficients:

$$
M = \cos\tfrac\theta2 + \tfrac d2 \sin\tfrac\theta2\,I - \left(\sin\tfrac\theta2 - \tfrac d2 \cos\tfrac\theta2\,I\right) L
$$

Compare it with the output above. The coefficient of `e0123` is
$\frac{4.0625}{2} \sin\frac\theta2 = -1.4363$.

## The theorem of Chasles

A crate is turned by 90° where it stands and then carried away. Its motion has no visible
axis. The theorem says that there is one, and in algebraic form the proof takes one line: *the
logarithm of a motor is a bivector, and every bivector of `Pga3` is a screw.* The logarithm
solves the last formula for $\Theta$:

```rust
{{#include ../../../bladeworks/src/pga3.rs:log}}
```

The number part and the size of the bivector part give the angle, as for `Rotor3`. The
coefficient of $I$ gives the slide. `factor` is a dual number again, by which the bivector
part has to be multiplied. For very small angles the code cannot divide by the sine, but in
this case the bivector itself is the answer, up to the factor $-2$. That is also the branch
for pure translations. The tests approach the limit from both sides.

Now split the logarithm into axis, angle and slide. This is `Screw::of` in the listing
above, and here is the crate:

```rust
{{#include ../../code/examples/ch18_screw.rs:chasles}}
```

```text
{{#include ../../code/output/ch18_screw.txt:15:18}}
```

The crate has turned around the vertical line through $(1, 2)$ and has been lifted by 2.
Check it with the corner at the origin: its position relative to the axis is $(-1, -2)$,
which a quarter turn changes to $(2, -1)$, so it arrives at $(3, 1)$, as it should.

A motion without a turn has no particular axis, and `Screw::of` returns `None` for it. Any
line in the direction of the shift would do.

## From one pose to another

Chapter 8 used the logarithm to interpolate between two attitudes. The same three lines work
for motors: take the motion from start to target, its logarithm, a fraction of it, and the
exponential of that. The result is an even movement along one screw:

```rust
{{#include ../../code/examples/ch18_screw.rs:path}}
```

```text
{{#include ../../code/output/ch18_screw.txt:19:23}}
```

The usual alternative interpolates the rotation and the translation separately:

```rust
{{#include ../../code/examples/ch18_formats.rs:separate}}
```

Both are correct at the ends, and they differ in between. Take two poses of a scanner that
are 400 mm apart and turned by 120°, and follow the origin of its coordinates:

```rust
{{#include ../../code/examples/ch18_formats.rs:two_paths}}
```

```text
{{#include ../../code/output/ch18_formats.txt:8:13}}
```

The separate method moves the origin along a straight line. The motor takes it along an arc
that is 115 mm away from the line in the middle. Which one is better? It depends on what you
want. If a hand has to pass through a slot, a straight line for the *right point* is what
you need, and the motor is the wrong choice.

The straight line has a hidden condition, however. It is straight only for the point that
somebody has chosen as the origin of the scanner. Let another programmer put the origin into
the lens, 150 mm away, and describe the same two poses:

```rust
{{#include ../../code/examples/ch18_formats.rs:other_origin}}
```

```text
{{#include ../../code/output/ch18_formats.txt:15:16}}
```

With the separate method, the lens is in two different places, 75 mm apart, for the same
poses and the same $t$. The motion depends on a choice that has nothing to do with the
scanner. The screw does not depend on it, because the axis belongs to the motion itself.

## Motors, matrices and dual quaternions

| | Motor | 3×4 matrix | Dual quaternion |
|---|---|---|---|
| Numbers stored | 8 | 12 | 8 |
| Multiplications to compose | 48 | 36 | 48 |
| Repairing rounding errors | one short formula | orthogonalization | one short formula |
| Acts on planes and lines | the same sandwich | other matrices | with extra rules |
| Interpolation | logarithm | after conversion | logarithm |

A motor has 64 products of coefficients to compute when it is multiplied by another one, and
a quarter of them vanish because of $\mathbf{e}_0^2 = 0$. A matrix is cheaper, and moving a
point by a matrix is much cheaper than any sandwich. Chapter 22 measures both. So the advice
of Chapter 9 stands: compose, invert and interpolate with motors, and convert to a matrix
once when a million points are waiting.

```rust
{{#include ../../../bladeworks/src/pga3.rs:matrix}}
```

`from_matrix` finds the rotation with the mirrors of Chapter 16, so it recognizes matrices
that are not rigid motions. Robots and cameras deliver their poses in this format:

```rust
{{#include ../../code/examples/ch18_formats.rs:matrix}}
```

```text
{{#include ../../code/output/ch18_formats.txt:1:3}}
```

**Dual quaternions** are the same algebra under another name, as quaternions were in Chapter 9.
The even elements of `Pga3` are pairs of quaternions, $q + q'\,I$, and William Kingdon
Clifford, who gave our algebras their other name, wrote about them in 1873. If you have a
good library for dual quaternions, you have motors. What it usually lacks are the planes,
lines and points that a motor moves, in the same algebra.

### Rounding errors

Eight numbers for a motion that has six degrees of freedom: two conditions must hold, and
$M\widetilde{M} = 1$ contains both, one for the coefficient of 1 and one for that of $I$.
After many multiplications they hold only approximately. The remedy is to divide by the
square root of $M\widetilde{M}$, which is a dual number once more:

```rust
{{#include ../../../bladeworks/src/pga3.rs:normalize}}
```

```rust
{{#include ../../code/examples/ch18_formats.rs:drift}}
```

```text
{{#include ../../code/output/ch18_formats.txt:5:6}}
```

After 100,000 steps the error is still tiny, and one repair removes it.

## At work: a bolt, a robot's wrist, a scanner

**Computer science.** You have seen the main uses already. The pose of a camera or a robot's
hand is a motor. The step from one joint of an arm to the next is a motor, and the whole arm
is a product of motors (Volume 4, Chapter 9). Two scans of the same object, taken from two
positions, differ by a motor, and finding it is a problem in Volume 4, Chapter 10.

**Physics.** Bivectors of `Pga3` describe more than positions. A moving rigid body has at
every moment a rate $\Theta$, the logarithm of a tiny motion divided by the time. By the
theorem of Chasles, at every moment it moves along a screw, whose axis may change from
moment to moment. For a wheel that rolls on the road, the axis is the line on which it
touches the ground, and that is why the lower part of a photographed wheel looks sharper
than the upper part.

Forces belong here as well. A force acts along a *line*, and it makes a difference along
which one: push a door near its hinge. A line with a size is exactly a force with its line
of action. Add several of them, and the sum is in general not a line but a screw: a force
and a torque around the same axis, which engineers call a *wrench*. Volume 2, Chapter 8
builds the mechanics of rigid bodies on this pair of screws.

> [!TIP]
> The view `cargo run --example screw` in `viewer/` shows a plate between two poses, with
> its axis and the two paths of this chapter.

## Common confusions

**"Is $\mathbf{e}_{12}$ now a plane or a line?"** In `Pga3` it is the line in which the
planes $x = 0$ and $y = 0$ cross, the third axis. As the generator of a rotation, it turns
in the plane perpendicular to the line. The picture of a bivector as a turning plane and
that of an axis have become two views of one blade.

**"Is the screw the shortest path?"** It is an even motion with constant speed and constant
rate of turning. "Shortest" has no meaning here before you say how many millimeters are
worth one degree.

**"Can a motor turn by 270°?"** `log` takes the smaller angle, 90° in the other direction. A
motor stores the result of a motion. If you need full turns, as for the bolt, keep the
`Screw`.

**"Why does the compiler reject `Multivector::plane`?"** `Pga3` and the algebra of the next
chapter both have a function with this name. Say which one you mean:
`Multivector::<Pga3>::plane`. A type alias such as `M` in the examples does it for a whole
file.

## Summary

- In `Pga3`, vectors are planes, bivectors with $L \wedge L = 0$ are lines, and elements of
  grade 3 are points. Wedge to cross, vee to join.
- A motor is an even versor. It contains rotation and translation in eight numbers and moves
  planes, lines and points by the same sandwich.
- $M = e^{-\Theta/2}$ with $\Theta = (\theta - dI)L$ is a turn by $\theta$ around $L$ with a
  slide by $d$ along it.
- Every rigid motion is such a screw. The logarithm finds it.
- Interpolation along the screw does not depend on the choice of the origin.
- Matrices compose and move points faster. Motors are smaller, easy to repair and to
  interpolate. Dual quaternions are motors.

## Exercises

1. Which line do the planes $x = 1$ and $z = 2$ have in common? Write it as a bivector, and
   find its direction and the point nearest to the origin.
   *Hint:* $(\mathbf{e}_1 - \mathbf{e}_0) \wedge (\mathbf{e}_3 - 2\,\mathbf{e}_0)$.

2. Show that $I = \mathbf{e}_{0123}$ commutes with $\mathbf{e}_{12}$ and with
   $\mathbf{e}_{01}$, but not with $\mathbf{e}_1$. What is $I^2$?
   *Hint:* count how many vectors have to change places.

3. Write a function for the distance between any two lines that also works if they are
   parallel.
   *Hint:* take a point on the first line. For a line $L$ of size 1, what is the size of
   $L \vee P$?

4. A spiral staircase makes one turn in 3 m of height. A person walks from the bottom to a
   door 7 m higher. Describe the motion with a `Screw`, and find out which angle `Screw::of`
   reports for the motor. Why?
   *Hint:* 7 m are $2\frac13$ turns.

5. Compose two half turns around the third axis and around a parallel axis at the distance
   $a$. Then do the same with two axes that cross at a right angle, and with two that pass
   each other at a right angle at the distance $a$. Which motions do you get?
   *Hint:* the motor is the product of the two lines, up to its sign. `Screw::of` checks
   your answer.

6. Take the motor of a crate, disturb all eight coefficients by a thousandth, and compare
   `normalize` with what you get if you only divide by the norm. Move two points and the
   line through them with both elements. What is different?
   *Hint:* look at $M\widetilde{M}$, and at $L \wedge L$ for the moved line.
