# Optimizing over Motions

Finding the lowest point of a valley is simple in principle: look where the ground falls, and
take a step. The rule assumes that you may step in any direction. A rotor may not. Its four
coefficients lie on a sphere, and a step along the slope leaves the sphere at once.

One can step anyway and scale back, or add a penalty for leaving. There is a cleaner way, and
Volume 2 used it to derive the motion of a rigid body from an action. Do not change the
coefficients of the rotor. Multiply it by a small rotation. The unknown of each step is then
a bivector, which is free to be anything, and the result is a rotor by construction.

We have done this three times already without giving it a name: for the robot arm in Chapter 9,
for the scans in Chapter 10, and for the vehicle in Chapter 11. In this chapter the pattern
becomes a tool, and it will solve problems with hundreds of unknowns.

**In this chapter you will learn:**

- how to define the slope of a function of a rotor or a motor;
- how to compute it with the dual numbers of Volume 1;
- the method of Gauss and Newton, and why it needs so few steps;
- how to combine a gyroscope with other sensors;
- how photos of a part tell where the cameras and the points were.

## Steps that stay on the surface

Take a function $f$ of a rotor, such as the error of an attitude. How does it change with the
rotor? The question needs small changes that are rotors again. So look at

$$
f(e^{-\eta/2} R)
$$

for a small bivector $\eta$. For space, $\eta$ has three coefficients. The slopes of $f$ for
these three form a bivector as well, and we call it the *gradient*. The function falls most
steeply in the opposite direction. With a rate $\alpha$, a step downhill is

$$
R \leftarrow e^{\,\alpha\, \mathrm{grad} f / 2}\, R
$$

![Two ways to make a step. On the right, there is no way to leave the circle.](../images/ch12-steps.svg)

For motors nothing changes, except that $\eta$ has six coefficients: three turns and three
shifts. Here one has to be careful, since a turn is measured in radians, and a shift in
meters. What is the steepest direction? It depends on whether you measure in meters or in
millimeters. No algebra can decide this for you. We will soon see a method that does not ask.

## Slopes for free

The slopes come from dual numbers, as in Volume 1, Chapter 20. Our error is written once, for
any type of numbers, with the engine:

```rust
{{#include ../../code/examples/ch12_descent.rs:error}}
```

And there is a small gift. A dual number forgets everything beyond the first order. For the
exponential of a small bivector, this means

$$
e^{-\eta/2} = 1 - \tfrac12\eta
$$

*exactly*. No sine has to be differentiated, and no division by a small angle can go wrong:

```rust
{{#include ../../code/examples/ch12_descent.rs:gradient}}
```

Each of the three slopes needs one evaluation of the function. This is good for three or six
unknowns. For a function with thousands of them, one would like to have all slopes from a
single evaluation. That is possible, with a different method, and the next chapter builds it.

## Errors instead of their sum

In nearly all problems of this volume, $f$ is a sum of squared errors. This is a lot of
information, and going downhill ignores it. The method of Gauss and Newton uses it. It asks
how *each error* changes with a small step. For small steps, this is a linear function. So
one can write down linear equations that would make all errors zero, solve them as well as
possible, make this step, and repeat.

For a rotor and pairs of vectors, this is quickly done. Let $\mathbf{h}$ be the axis of the
small turn $\eta$, with the angle as its length. The turn moves the vector
$\mathbf{p} = R\mathbf{x}\widetilde{R}$ by $\mathbf{h} \times \mathbf{p}$:

```rust
{{#include ../../code/examples/ch12_descent.rs:ways}}
```

`ch12_descent` compares it with three ways to follow the slope: with the coefficients of the
rotor and scaling, with a penalty that pushes the length toward 1, and with small turns. Each
of the three may use the rate that is best for it. The problems are 20 random attitudes with
noise, and the right answers come from the eigenvectors of Chapter 10.

```text
{{#include ../../code/output/ch12_descent.txt}}
```

One might expect that the small turns are better than the scaled coefficients. They are not.
The three descents need the same number of steps, within a few percent. The elegance of the
formula is one thing, and the speed is another. If you are writing a program with a library
that follows slopes, scaling the coefficients is perfectly fine.

The difference is in the last row. Gauss–Newton needs six steps instead of forty, and *no
rate* that must be found first. And here the bivector is not only elegant. The linear
equations need unknowns that are free. With four coefficients, one of the unknowns is the
length of the rotor, which means nothing. If the length is divided out, the equations leave
this direction open. If not, a step changes a length that has to be scaled away again. With
three, there is exactly one solution.

## The tool

Now we make it general. A problem consists of a *guess* for all its unknowns, of whatever
type. We must know the equations for a small step, and what the guess is after the step:

```rust
{{#include ../../../bladeworks/src/adjust.rs:guess}}
```

The trait does not say what the unknowns are. They can be motors, points, or the offset of a
sensor. Only the *steps* are plain numbers. This is the idea of the first section, as a type.

Far from the solution, the linear equations can be misleading, and a full step can make
everything worse. So we do not trust them blindly. The damping of Chapter 9 returns, in a
form that adapts itself. If a step made things better, reduce the damping. If it did not,
forget the step, and try a more careful one:

```rust
{{#include ../../../bladeworks/src/adjust.rs:minimize}}
```

This is the method of Levenberg and Marquardt, the workhorse of measuring technology. The
damping is not the same for all unknowns. Each one is held by a certain *share* of what the
equations know about it. So it does not matter whether you measure in meters or in
millimeters, and the question from above has disappeared.

## At work: the drone

In Volume 2, Chapter 2, we left a phone with a problem. Its gyroscope measures how it turns,
with little noise, but with a constant offset that adds up. Its other sensors measure where
*down* is, and where the magnetic field points. They have no offset, but a lot of noise.
Either is bad, and they are bad in different ways.

Here is a drone with the same sensors. It flies for half a minute, and there are ten readings
per second. The unknowns are all 300 attitudes, and the offset of the gyroscope. What do we
know about them?

- For each moment, the two directions in the frame of the drone should be the ones that were
  measured.
- For two consecutive moments, the turn from one attitude to the next should be the one that
  the gyroscope has felt, without its offset.

```rust
{{#include ../../code/examples/ch12_attitude.rs:track}}
```

Look at how two motions are compared, `felt.inverse() * turn`. One does not *subtract* them,
one *divides*. If both agree, the quotient is 1, and its logarithm is zero. Since the
quotient is close to 1, all the difficulties of logarithms are far away, and a small turn of
the later attitude simply adds to it. A small turn of the earlier attitude has to be carried
over to the later one first. This is the only place where one has to think.

Each kind of error is divided by its typical size. An error of 1 then means "as expected", for
a gyroscope as well as for a compass. In this way they can be added.

```text
{{#include ../../code/output/ch12_attitude.txt}}
```

With the directions alone, the attitude is wrong by 10°. With the gyroscope alone, it is
wrong by 11° after half a minute, and this will grow. Together, the typical error is 0.8°,
and 1.5° at the end. And two thirds of the offset of the gyroscope have come out as well,
although nobody measured it. (It was 0.5 degrees per second.) With another offset, the turns
would not fit together with the directions at the end.

A drone cannot wait until the end of the flight. It uses a filter that only looks back, and
improves the last attitude with each new reading. The best known one is the Kalman filter,
and for attitudes it is written with small turns, exactly as here. The version that looks at
everything is used where the truth is needed afterwards: in a survey from an airplane, or in
the film industry.

Do you remember the camera track in Chapter 8? We wanted the smooth curve that fits best to
sixty noisy poses. Now you can do it. The unknowns are the control poses of the spline, and
each report supplies six equations. It is an exercise.

## Many cameras, many points

You have eight photos of a machine part, taken from different sides. You can recognize 60
points in them, such as corners and drill marks, although not every point in every photo.
Nobody has written down where the camera was. Where are the points?

This looks hopeless, because everything is unknown. Let us count. Every point in a photo
supplies two numbers. In our example, there are 310 such observations, so 620 numbers. The
unknowns are 8 poses with 6 numbers, and 60 points with 3. That is 228. There is much more
information than needed.

The method is called *bundle adjustment*, for the bundles of light rays that must be made to
meet. We need to know how a pixel moves if the camera or the point makes a small motion. This
is one evaluation of the camera with dual numbers:

```rust
{{#include ../../../bladeworks/src/adjust.rs:slopes}}
```

The six small motions of a camera are six *lines*: the three axes, and the three lines at
infinity for the shifts. The velocity of a point under such a motion was a one-line function
in Chapter 8. And if the camera moves, the point seems to move in the opposite way.

```rust
{{#include ../../code/examples/ch12_bundle.rs:bundle}}
```

One thing cannot be found in photos. If you double the size of the part and all distances, the
images are the same. If you turn everything together, they are the same as well. These are
seven unknowns that no photo can determine. So four of the points have been measured with a
ruler beforehand.

```text
{{#include ../../code/output/ch12_bundle.txt}}
```

The start is terrible. The poses are wrong by some degrees and centimeters, the points by a
centimeter. The errors in the images are hundreds of times larger than expected. After three
steps, everything is in place. The typical error is 0.98 of what we expect from the pixels,
and this is how one recognizes a good result. A value of 3 would say that something is wrong
with the model or with the data. A value of 0.3 would say that you have been too pessimistic
about your camera.

The points are now right within a tenth of a millimeter, from photos with an error of 0.2
pixels. The variances of Chapter 11 had predicted an error of this size.

## A matrix full of nothing

The equations for 228 unknowns contain a matrix with 52,000 numbers. For a whole city, with
ten thousand photos and a million points, one could not even store it. But look at which
unknowns occur together:

![Which unknowns are connected: cameras and points, but never two cameras or two points.](../images/ch12-pattern.svg)

Each observation connects one camera with one point. Two points never occur in the same
equation, and neither do two cameras. So the largest part of the matrix is empty. The part
for the points consists of small blocks of 3×3.

This can be used. If the cameras were known, each point could be calculated for itself. So
express every point by the cameras, and put this into the other equations. Only the cameras
are left as unknowns, 48 instead of 228. Then calculate the points, one after the other. In
the literature, this step is called the *Schur complement*. All large programs for bundle
adjustment are built around it. For our 228 unknowns, the simple way takes some milliseconds,
and we leave it at that.

The attitudes of the drone form another pattern. Each one is connected only with its
neighbors, and with the offset. Exploiting this leads directly to the Kalman filter.

If you need this in earnest, do not write it yourself. Ceres and g2o are proven libraries in
C++, and they allow you to define your own small steps for unknowns such as rotations. The
word to look for in their documentation is *manifold*. Now you know what to put there.

## Common confusions

**"The gradient of a rotor is a rotor."** It is a bivector. It says how to *change* a rotor.

**"The small turn has to be on the left."** Both $e^{-\eta/2}R$ and $Re^{-\eta/2}$ work. In
the first case, the small turn is
given in the frame of the world, and in the second in that of the body. In the example with
the drone it was the body, because the sensors sit there. But do not mix them.

**"The method finds the best solution."** It finds a valley. If the start is in the wrong
one, it finds the bottom of the wrong one. Chapter 10 has methods for a good start.

**"The error got small, so the result is right."** A small error means that the result fits
the data. If the variances are large, many other results fit just as well.

## Summary

- Small steps of a rotor or a motor are multiplications with $e^{-\eta/2}$. The unknown is a
  bivector and free of conditions.
- With dual numbers, $e^{-\eta/2} = 1 - \frac12\eta$ is exact, and slopes cost one evaluation
  each.
- For sums of squares, linearize the errors and not the sum. Gauss–Newton needs a few steps
  and no rate. Damping makes it safe.
- Motions are compared by division. The logarithm of the quotient is the error.
- Sensors with different weaknesses are combined by dividing each error by its expected size.
- In bundle adjustment, cameras and points are found together. The matrix is nearly empty, and
  large programs live from this.

## Exercises

1. Show that Gauss–Newton for the best rotor finds the solution of Chapter 10. *Hint:* at the
   end, the step is zero. What does this say about
   $\sum \mathbf{p}_i \wedge \mathbf{y}_i$?

2. Give the drone a bad moment: for two seconds, a motor disturbs the magnetic field by 90°.
   What happens to the attitude? *Hint:* the square of a large error is very large. Limit the
   weight of errors that are larger than 3.

3. Fit a spline to the noisy camera track of Chapter 8. *Hint:* the unknowns are the control
   poses. For the slopes, move each control pose by a small step and look at the difference.
   Only four of them influence a point in time.

4. In `ch12_bundle`, use three known points instead of four, then two. What do the variances
   say? *Hint:* with two points, everything can turn about the line through them.

5. The focal length of the camera is not known exactly. Add it as an unknown that all cameras
   share. *Hint:* the slope of the pixel with respect to the focal length is
   $x/z$ and $y/z$.

6. How can one eliminate the points? Write the equations with the blocks $A$ for the cameras,
   $B$ for the mixed part and $D$ for the points, and solve for the cameras. *Hint:*
   $D$ consists of blocks of 3×3 that can be inverted one by one.
