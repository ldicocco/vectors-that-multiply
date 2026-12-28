# Finding a Pose

A satellite photographs the sky and recognizes a dozen stars. The camera has measured the
directions in which it sees them. A catalog contains the directions in which they really
are. Which rotation takes one set to the other? No rotation does so exactly, because every
measurement has an error. The question is which one does it best.

The same problem appears when two laser scans are to be laid on top of each other, or when a
camera is bolted to a robot and nobody knows precisely how. The mathematician Grace Wahba
posed it in 1965, for satellites. It has a beautiful answer. The error is a quadratic
function of the rotor, so the best rotor is an eigenvector.

**In this chapter you will learn:**

- how to find the best rotation between two sets of directions;
- why this is easier with the four coefficients of a rotor than with a matrix;
- how to predict the uncertainty of the result;
- how to align two scans when nobody says which points belong together;
- how to average rotations, and how to calibrate a camera on a robot.

## The best rotor

We have pairs of vectors $\mathbf{x}_i$ and $\mathbf{y}_i$, and look for a rotor $R$ that takes
each $\mathbf{x}_i$ close to its $\mathbf{y}_i$:

![Measured directions (blue) and those of the catalog (dashed), before and after the best rotation.](../images/ch10-stars.svg)

"Best" needs a definition. As usual, we take the sum of the squared errors. Expand the
squares. The lengths do not depend on $R$, because a rotation does not change them, and only
the mixed term is left:

$$
\sum_i \lVert \mathbf{y}_i - R\,\mathbf{x}_i\widetilde{R} \rVert^2 = c - 2 \sum_i \langle \mathbf{y}_i R\, \mathbf{x}_i \widetilde{R} \rangle
$$

So the sum on the right has to be as large as possible. It contains $R$ twice. If you write
$R$ as four coefficients $q_0, \dots, q_3$, the sum is

$$
\sum_{j,k} F_{jk}\,q_jq_k
$$

with a symmetric table $F$ of 4×4 numbers. This is a quadratic form, and the condition is
that $q$ has the length 1. In Volume 1, Chapter 15 and Volume 2, Chapter 14 you have seen
where such a form is the largest: along the principal direction with the largest factor. In
other words, $q$ is the eigenvector of $F$ for its largest eigenvalue.

How does one find the table? One evaluates the form for the basis elements $1$,
$\mathbf{e}_{23}$, $\mathbf{e}_{31}$ and $\mathbf{e}_{12}$. No formula has to be derived:

```rust
{{#include ../../../bladeworks/src/fit.rs:rotor}}
```

The function `principal_directions` comes from Volume 2, Chapter 14. There it found the
vibrations of a molecule. In attitude control, the method is named after Paul Davenport, who
developed it for NASA, and its table is usually written with quaternions. It has a well-known
relative: collect the products of the coordinates in a 3×3 matrix, and take its singular
value decomposition. Both find the same rotation, since both minimize the same sum.

Why is it a good idea to look for a rotor instead of a matrix? A rotation matrix has nine
entries with six conditions. The four coefficients of a rotor have one condition, and it is
of the simplest kind. An eigenvector fulfills it by definition. This is a real advantage of
rotors. Quaternions have it as well.

A weight is not needed as a parameter. If a measurement is more reliable than the others,
make both vectors longer.

The test does not trust the derivation. It takes pairs of vectors that have nothing to do
with each other, and checks that no other rotation is better:

```rust
{{#include ../../../bladeworks/src/fit.rs:test}}
```

## How sure is it?

One direction is not enough. The satellite could still turn about it, and nothing would
change. In this case the two largest eigenvalues are equal, and `best_rotor` returns `None`.
Two directions are enough in principle. But what if they are close together?

There is a picture that answers this without any calculation. Imagine the stars as small
masses on the sphere, at the ends of long rods. A small turn of this object by the angle
$\varepsilon$ about an axis moves each star by $\varepsilon$ times its distance from the
axis. The sum of the squares is $\varepsilon^2$ times the *moment of inertia*. A large moment
of inertia means that even small turns would be noticed. For errors of the size $\sigma$ in
each direction, the uncertainty of the angle is

$$
\frac{\sigma}{\sqrt{I}}
$$

with the moment of inertia $I$ about this axis, and with a mass of 1 for each star. This
holds for a principal axis. For any other one, with the components $b_1, b_2, b_3$ along the
principal axes, it is $\sigma\sqrt{b_1^2/I_1 + b_2^2/I_2 + b_3^2/I_3}$. The program
`ch10_star_tracker` uses the function `Inertia::of_points` from Volume 2, Chapter 7 for it.
It was written for tennis rackets.

The camera sees 10° to each side, and each star is measured with an error of 10 seconds of
arc. This is about the size of a coin seen from 500 meters.

```rust
{{#include ../../code/examples/ch10_star_tracker.rs:runs}}
```

```text
{{#include ../../code/output/ch10_star_tracker.txt:1:9}}
```

The prediction is right, within what one can expect from 1,000 runs. With 40 stars, the
direction in which the camera looks is known to 1.6 seconds of arc. The rotation *about* this
direction is seven times less certain. All the stars are close to this axis, and their moment
of inertia about it is small. For this reason, satellites carry two star cameras that look in
different directions. Each one supplies what the other one lacks.

## Adding the translation

For points instead of directions, the motion has a translation, too. This part is easy.
For any rotation, the best translation brings the *center* of the first set to the center of
the second one. So subtract the centers, find the rotation, and shift:

```rust
{{#include ../../../bladeworks/src/fit.rs:motor}}
```

One could ask why the motor, with its eight coefficients, is not found in one step, as an
eigenvector. The reason is the metric of the projective algebra. The four coefficients with
$\mathbf{e}_0$ do not contribute to the length, and the condition that they have to fulfill
is of a different kind. It can be done, and it leads to the same two steps.

## Nobody knows the pairs

A laser scanner stands in front of a part and measures thousands of points. Then it is
carried to the other side. To join the scans, we need the motion from one position to the
other. But no point says to which point of the other scan it belongs.

A famous method guesses. Suppose that each point belongs to the one that is the *closest at
the moment*. For these pairs, find the best motion. Now the scans are a little closer
together, and the guess gets better. Repeat this until nothing changes. It is known as
*iterative closest point*, and was published by Paul Besl and Neil McKay in 1992.

![The method at the start, after 3 rounds and after 30: every point of the blue scan looks for its closest partner.](../images/ch10-scans.svg)

```rust
{{#include ../../../bladeworks/src/fit.rs:align}}
```

The parameter `share` is important. Each scanner sees sides of the part that the other one
does not see. Points on these sides have no partner, but the method gives them one all the
same, and they pull in a wrong direction. So the pairs with the largest distances are left
out.

In the figure you can see a weakness of the method. After 3 rounds, the blue curve is close
to the outline, but it is turned. To get into the right position, it has to slide along the
outline. The pairs of closest points hold it back, because each point would have to move away
from its partner. This can take many rounds, and the method can also get stuck for good.

The remedy is not to ask for the *point*, but for the *surface* at this point. A scanner
knows the direction in which the surface looks, from the neighbors of each point. The new
condition is that a point gets into the plane of its partner, and it may slide in it.

For a small motion with the screw $\Theta$, how far does a point move in the direction
$\mathbf{n}$? We know the answer from the last chapter. Let $N$ be the line through the point
in this direction. The number is $\Theta \vee N$, as the power of a force is $V \vee W$. This
is one linear equation for the six coefficients of $\Theta$:

```rust
{{#include ../../../bladeworks/src/fit.rs:planes}}
```

`ch10_two_scans` tries everything on a steel bracket that is 80 mm long. It has the points of
two scans from different sides, and starts with a wrong position:

```rust
{{#include ../../code/examples/ch10_two_scans.rs:runs}}
```

```text
{{#include ../../code/output/ch10_two_scans.txt}}
```

- With planes and with 70% of the pairs, the error falls to 0.07 mm, in five rounds or a few
  more. The points themselves have errors of 0.05 mm.
- With all pairs, the result is wrong by several millimeters. The hidden sides pull.
- With points as partners, the result is not good either, and more rounds do not help. The
  method is stuck in a position in which the pairs hold each other back. There are 1,500
  points of the model, and between them there is a distance of one or two millimeters, so a
  point seldom has an exact partner. A denser model helps only if the start is good.
- If the start is wrong by 80°, every method fails, or needs luck. All of them look only at
  what is near.

The last item is the real limit. No linear algebra helps against wrong pairs. One needs a
good first guess, for example from the encoders of a turntable, or from a few points that can
be recognized.

There is also a trap that has to do with the shape. In a first version, the bracket had only
flat sides, at right angles. The two scanners had only two directions of surfaces in common,
the top and the front. So the part could slide along both, and the result was wrong by more
than two millimeters, with excellent distances to all planes. The real part now has a pin and
a beveled edge. In measuring technology, one places small spheres next to the part for this
purpose.

## The mean of rotations

Three star cameras give three slightly different attitudes. What is the mean? Adding the
rotors and scaling the result is a good approximation, as in Chapter 8. But $R$ and $-R$ are
the same rotation, and one has to choose the signs.

With an eigenvector, the question of signs disappears. The product $q_jq_k$ of two
coefficients does not change if all of them change their sign. So sum these products over all
rotors, and look for the direction in which the sum is the largest:

```rust
{{#include ../../../bladeworks/src/fit.rs:mean}}
```

There is another definition that is closer to the geometry. In the mean of ordinary numbers,
the differences from the mean have the sum zero. For rotations, the differences are
logarithms. Start somewhere, take the mean of the logarithms of what is missing, turn by it,
and repeat. Do both agree?

```text
{{#include ../../code/output/ch10_star_tracker.txt:11:15}}
```

For measurements of the same thing, there is no difference that matters. For rotations that
point everywhere, there is one. But then it is a good question whether there should be a mean
at all.

## A camera on a robot

At the end, a problem from the factory. A camera is mounted on the hand of a robot. The arm
knows exactly where its hand is. The camera knows where it is relative to a board with a
pattern. But where is the camera, relative to the hand? One cannot measure this with a ruler,
because the center of the camera is somewhere inside the lens.

So let the robot look at the same board from several poses. Between two of them, the hand has
made the motion $A$, which the arm reports. The camera has made the motion $B$, which follows
from the images of the board. Both are the same motion, seen from two frames, and between them
is the unknown pose $X$:

![Two ways from the old camera to the new hand. They must agree.](../images/ch10-loop.svg)

$$
AX = XB
$$

Multiply with $\widetilde{X}$ from the right, and this is $A = XB\widetilde{X}$. The motor $X$
*moves the motion* $B$ to $A$. The logarithm goes along:

$$
\log A = X\,(\log B)\,\widetilde{X}
$$

And what is the logarithm? A screw: a line in space, with an angle and a slide. So the
problem has turned into something that we can imagine. **The camera sees an axis of rotation,
and the arm sees an axis of rotation. Bring these lines on top of each other.** If you have
two axes that are not parallel, there is only one way to do it.

The directions of the lines supply the rotation, and we already know how. The moments supply
the translation. If a line with the direction $\mathbf{d}$ is shifted by $\mathbf{t}$, its
moment changes by $\mathbf{t} \times \mathbf{d}$. That is linear in $\mathbf{t}$:

```rust
{{#include ../../../bladeworks/src/fit.rs:lines}}
```

Rotations by large angles have long direction vectors, and so they get more weight. This is
what we want, because their axes are known better.

Homer Chen described the problem with the axes of screws in 1991. Konstantinos Daniilidis
turned this into a method with dual quaternions in 1999, which finds the rotation and the
translation in one step. Dual quaternions are the motors of the projective algebra under
another name. Our method takes two steps, like the older one by Roger Tsai and Reimar Lenz
(1989), which uses matrices. This is one of the best examples for the algebra of lines.

By the way, there is a check that needs no $X$ at all. The angle of $A$ must be that of $B$,
and the slides along the axes must agree, too. If they do not, somebody has bumped into the
board.

## At work: planning a calibration

How many poses does one need, and which ones? `ch10_hand_eye` simulates it, with errors that
are typical for a good arm and a good camera:

```rust
{{#include ../../code/examples/ch10_hand_eye.rs:views}}
```

```text
{{#include ../../code/output/ch10_hand_eye.txt}}
```

Each row is the result of 200 simulated calibrations. Compare the first three rows. With the
same number of poses, the error gets seven to eight times smaller if the hand turns by up to 40°
instead of 5°. Compare the last one with the third. Four times as many poses make the error
only half as large.

So a careful choice of poses is worth more than patience. The picture with the lines says
why. If the hand turns by a small angle, the axis is uncertain, as the crossing of two lines
at a small angle is uncertain. Tsai and Lenz derived the same rule from their formulas. With
the lines, one can see it.

## Common confusions

**"More pairs give a better result."** Only if the errors are independent, and with the
square root of their number. Good directions are worth more, and wrong pairs do harm.

**"The best rotor has a small error, so it is right."** The error says how well the pairs fit
together. A scan of a flat table fits perfectly, wherever you push it.

**"The mean of the rotation angles is the angle of the mean."** Only if all rotations have
the same plane.

**"The arm is exact, so the calibration must be exact."** The camera has errors as well, and
they remain in the result. Many poses make them smaller, but slowly. In Chapter 12, we will
use the images themselves instead.

## Summary

- The best rotation between two sets of vectors is the eigenvector for the largest eigenvalue
  of a 4×4 table. A rotor has only one condition, and an eigenvector fulfills it.
- The uncertainty about an axis is the measuring error, divided by the root of the moment of
  inertia of the directions.
- For points, the centers supply the translation.
- If the pairs are unknown, guess the closest points and repeat. Leave out the pairs that are
  far apart, and use the planes of the surface instead of its points.
- A camera on a robot is calibrated by laying axes of rotation on top of each other. Large
  angles about different axes make it exact.

## Exercises

1. Two stars are measured, one of them with an error ten times smaller than the other. How do
   you tell `best_rotor`? *Hint:* the squared errors have to be divided by the squares of the
   uncertainties.

2. A magnetometer and an accelerometer supply the directions north and down. Find the attitude
   of a phone with `best_rotor`. What is wrong with the result if the phone is accelerated?
   *Hint:* Volume 2, Chapter 2.

3. In `ch10_two_scans`, start with several rotations, such as the 24 that take a cube to
   itself, and keep the best result. *Hint:* you need a number that says how good a result
   is. The mean distance of the pairs is a candidate.

4. Each scan of a rotating table is aligned with the one before. After a full turn, the last
   scan should match the first one, and it does not. How would you distribute the error?
   *Hint:* `log`, and Chapter 8.

5. Calibrate with a hand that only turns about the vertical axis and moves along it. Which
   part of $X$ remains open? *Hint:* shift the camera along the axis, and turn it about the
   axis. Do the lines change?

6. Show that the angle and the slide of $A$ and $B$ agree. *Hint:* for the scalar part, use
   $\langle XB\widetilde{X}\rangle = \langle B\widetilde{X}X\rangle$. What about the part with
   $\mathbf{e}_{0123}$?
