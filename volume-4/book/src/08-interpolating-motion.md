# Interpolating Motion

A measuring arm reports its pose ten times per second. Where was the probe between two
reports? For a position the answer is easy: walk along the straight line. A *pose*, position
and direction together, has no straight line to walk along. And interpolating the twelve
numbers of a matrix gives something that is not a rigid motion at all.

Volume 1 solved the problem for rotations. Take the logarithm of the step between two rotors,
scale it, and take the exponential. The same three words solve it for rigid motions, and
the path is a screw: a turn about a line, with a slide along it. But there are other
reasonable paths, and this chapter is about choosing. It is also about curves through many
poses, and about what "smooth" means for them.

**In this chapter you will learn:**

- how to interpolate between two poses along a screw;
- why there is more than one good path, and what distinguishes the screw;
- how to blend several motions quickly, and when this goes wrong;
- how to build smooth curves through many poses, and near many poses;
- how to read the velocity off as a sum of lines.

## The screw between two poses

A body has the pose $M_0$ and later the pose $M_1$. The motion that leads from one to the
other is $M_1\widetilde{M_0}$. By the theorem of Chasles, from Volume 1, Chapter 18, it is a
screw. Its logarithm is a bivector that contains the axis, the angle and the slide. Go a
fraction $t$ of the way:

$$
M(t) = e^{-t\,\Theta/2}\,M_0
$$

with

$$
e^{-\Theta/2} = M_1\widetilde{M_0}
$$

For the engine, the logarithm of a general motor was laborious. For `Motor`, with its two
halves $q + pI$, it is short enough to print:

```rust
{{#include ../../../bladeworks/src/rigid.rs:exp}}
```

The exponential is that of a rotation in the half $q$. In the other half there is what the
rules for dual numbers give, if the angle $\theta$ is replaced by $\theta - sI$ with the
slide $s$. For a small angle, the quotients such as $\sin(\theta/2)/\theta$ would divide
zero by zero, and their power series takes over. A pure translation is the extreme case, and
needs no code of its own.

Two things need care, as they did for rotors. The motors $M$ and $-M$ are the same motion, but
not the same way there. One takes the short way, and the other goes around the long way. `log`
chooses the short one. And for a half turn, both ways are equally long. The answer then
depends on the last digit.

## Another path, just as good

The program `ch08_screw_path` takes two reports of a measuring arm:

```rust
{{#include ../../code/examples/ch08_screw_path.rs:poses}}
```

The motion between them is a turn by about 100°, and the screw looks like this:

```text
{{#include ../../code/output/ch08_screw_path.txt:1:3}}
```

Is this what the probe has done? We do not know. Two reports do not tell what happened in
between. If the probe followed a straight edge, its *tip* moved on a straight line. This is a
different motion with the same ends:

```rust
{{#include ../../../bladeworks/src/path.rs:straight}}
```

![Two motions between the same poses.](../images/ch08-paths.svg)

```text
{{#include ../../code/output/ch08_screw_path.txt:5:10}}
```

In the middle they are more than 10 cm apart. So "the interpolated pose" does not exist, and
a program that offers a function of this name has made a decision for you.

Which one is better? The straight path depends on the *point* that moves straight. If
somebody else describes the same body by another point, they get another motion:

```rust
{{#include ../../code/examples/ch08_screw_path.rs:observers}}
```

```text
{{#include ../../code/output/ch08_screw_path.txt:12}}
```

The screw has no such dependence. It is made of products, one logarithm and one exponential,
and nothing in it refers to an origin. We can put this into a precise statement. Let $T$
change the frame of the world, and $X$ the frame of the body. Then the poses are
$T M_i X$, and the interpolated pose changes in the same way, to $T M(t) X$. For the
curves of the next sections it is true as well, and there is a test for it:

```rust
{{#include ../../../bladeworks/src/path.rs:invariant}}
```

So the screw is the right choice if you know nothing but the poses. If you know what the
motion was for, use that. A welder wants the tip on a straight line, and a door turns about
its hinge.

> [!NOTE]
> Is the screw the *shortest* path? For rotations alone, the turn about a fixed axis is. For
> rigid motions, the question makes no sense without a rule for how many meters a radian is
> worth. One can choose such a rule, but none treats all frames alike. The screw is rather
> the *straightest* path: it keeps its velocity.

## The mean of matrices

What happens if you interpolate the numbers of the matrices, since they are at hand?

```text
{{#include ../../code/output/ch08_screw_path.txt:13}}
```

In the mean of two matrices, a cube has lost a third of its size in two directions. Halfway
between two directions that are 100° apart, the mean of the two unit vectors is a short
vector. For small steps the error is small. But one has to repair the matrix after each
interpolation, for which one needs a method, and the result depends on it.

The numbers of a *motor* behave better. Take the sum of motors with weights, and scale it
back to a motion:

```rust
{{#include ../../../bladeworks/src/rigid.rs:blend}}
```

`renormalized` repairs both conditions, the size and the one that couples the halves. For two
poses with equal weights, the result is *exactly* the middle of the screw. For other weights
it has the right axis, but not quite the right angle. Here are the errors of the angle, for
one quarter of the way:

```text
{{#include ../../code/output/ch08_screw_path.txt:15:20}}
```

Up to 20° nobody will notice the difference. At 170°, it is more than 6°. The blend has two
advantages in return. It is faster, and it accepts *any number* of motions, while a screw
connects only two.

| Between two poses | Median | Fastest to slowest |
|---|---|---|
| `interpolate`, the screw | 96 ns | 84 to 131 |
| `straight` | 65 ns | 59 to 83 |
| `blend` | 19 ns | 17 to 22 |

(Apple M4 Pro, Rust 1.101, `ch08_screw_path times`.)

This is well known in computer animation, under the name of dual quaternion blending. Each
point of the skin of an arm moves with a mean of the motion of the upper arm and that of the
lower arm. With matrices, the elbow becomes thin, for the reason we have just seen. With
motors it keeps its size.

## Curves through many poses

With ten reports per second, one could go from each to the next along a screw. The path is
continuous, but at each report the velocity jumps. A real camera has a mass, and does not do
that.

For points, there is a construction by Paul de Casteljau, from the time when car bodies
began to be designed with computers. Take four points. Walk on the three connecting lines at
the same time, each time by the fraction $t$. This gives three points. Connect them, and
walk again: two points, and then one. While $t$ runs from 0 to 1, this last point runs along
a smooth curve from the first to the fourth. It leaves in the direction of the second, and
arrives from the direction of the third.

The construction uses straight lines, and nothing else. So replace "walk along the line" by
"walk along the screw":

```rust
{{#include ../../../bladeworks/src/path.rs:bezier}}
```

`through` uses this to pass through *all* poses. In each pose it wants the mean velocity of
the time around it: the screw from the neighbor before to the neighbor after, divided by two.
The curve starts with three times the first step, so the second control pose is a third of
this velocity away from the first. Two neighboring pieces agree in the pose *and* in the
velocity. The curve has no corners any more.

## Curves near many poses

Is it right to pass through all poses? If the reports have errors, the curve follows each
single error, and makes a small swing for it. A *spline* does not go through the poses. It
is drawn toward them, and stays smooth.

The usual cubic spline for points is a mean of four neighbors with weights that change over
time. For motions we would like to avoid the mean, for the reasons above. There is a second
way to write the same formula. Start at the first point and add the three *steps* between
the neighbors, each multiplied by a number that grows from 0 to 1. Steps between poses are
screws, so this can be translated:

$$
M(u) = e^{-c_3(u)\Theta_3/2}\,e^{-c_2(u)\Theta_2/2}\,e^{-c_1(u)\Theta_1/2}\,M_0
$$

The three polynomials $c_1$, $c_2$, $c_3$ are the sums of the usual weights:

```rust
{{#include ../../../bladeworks/src/path.rs:spline}}
```

When $u$ arrives at 1, the first step is complete, the second is at the value that the first
had at the beginning, and so on. The next four poses take over, and the position, the
velocity *and* the acceleration fit together without a jump.

The function returns the velocity too. This is a bivector: the $V$ in
$\dot{M} = -\frac12 V M$, as in Volume 2, Chapter 8. A `Line` can store it, as the sum
of an axis of rotation and a translation. When a motor $P$ is applied after a motion with
the velocity $V$, the new velocity is $P V\widetilde{P}$ plus that of $P$ itself.
This is the product rule, and it is the last line of the listing. To read off how fast a
certain point moves, one needs a formula that you know from mechanics:

```rust
{{#include ../../../bladeworks/src/path.rs:velocity}}
```

![Three ways to connect eight poses. Each arrow is a pose of a flat body.](../images/ch08-tracks.svg)

## At work: the camera between its reports

A camera is carried around a machine, on a circle of 2 meters, and nods a little on the way:

```rust
{{#include ../../code/examples/ch08_camera_track.rs:truth}}
```

The program reconstructs the motion from the reports in three ways, first with exact reports
and then with noisy ones. It follows a point 3 meters in front of the camera, because this
is where one notices whether an image is steady:

```text
{{#include ../../code/output/ch08_camera_track.txt}}
```

With exact reports, the curve through all poses is the best. It is off by less than a tenth
of a millimeter, and its acceleration is right. The spline cuts the corners by 2 mm. Going
screw by screw is also not bad in position. But look at the acceleration: 37 m/s² instead
of 2, all of it in the moments of the reports. (It is not infinite, only because the program
looks at short intervals.) If a motor had to follow this path, you would hear it.

With noisy reports, the order changes. The curve through all poses faithfully reproduces the
noise, and its acceleration is three times too large. The spline has the smallest error and
the quietest motion. All errors are now about as large as the noise itself. None of the
three can do better, since each uses only a few neighbors. To get more out of the data, one
has to use more of them for each unknown, and ask for the curve that fits best. This is a
problem of optimization, and it has to wait until Chapter 12.

## Motors, dual quaternions, matrices

How does this chapter look in other languages?

*Dual quaternions* are motors, as Chapter 2 has shown. All formulas are the same, and the
literature about dual quaternions is worth reading. The axis of the screw is again a line
there, but one has to extract it by a formula, and lines are not elements that one could
move or intersect.

*Matrices* have a logarithm and an exponential too. Robotics uses them a lot, with 4×4
matrices for the motions and *twists* for the velocities. A twist has the same six numbers as
our `Line`. Everything in this chapter can be written that way. A product of two 4×4 matrices
costs more than that of two motors, 64 multiplications against 48 (or 36, if one leaves out
the last row), and the logarithm of a 4×4 matrix has its own case distinctions.

So the algebra did not give us an ability that the others lack. The gain is that there is a
single product for poses, velocities, axes and points, and that nothing has to be converted.

## Common confusions

**"The spline is wrong, since it does not go through the poses."** It is not supposed to. If
the poses are exact, use `through`.

**"An acceleration of a pose can be computed from the second differences of its matrix."**
For one point of the body, yes. For the body as a whole, take the derivative of the velocity
$V$.

**"The velocity in the middle of the screw is that of the origin."** The moment of $V$
is the velocity of the point of the body that happens to be at the origin *of the world*. For
any other point, use `velocity_of`.

## Summary

- The motion between two poses is a screw. A fraction of its logarithm gives the poses in
  between: $M(t) = e^{-t\Theta/2}M_0$.
- The screw does not depend on frames. Moving one chosen point on a straight line is an
  equally good motion, if that point matters.
- The mean of matrices shrinks. A blend of motors is a rigid motion after scaling, exact for
  two equal weights and good for nearby poses.
- De Casteljau's construction and splines work for motions, with screws in place of lines.
- A curve through all poses suits exact data, and a spline noisy data.

## Exercises

1. Show that the middle of the screw is the scaled sum of the two motors. *Hint:* write
   $M_1 = S^2 M_0$ with the motor $S$ of half of the way. Then
   $M_0 + M_1 = (\widetilde{S} + S)\,S M_0$. What kind of element is $S + \widetilde{S}$?

2. Let the flange of the arm move on a straight line instead of the tip. How far does the tip
   swing away from its line? *Hint:* the output above has the number for the middle.

3. Is `through` also right if the reports do not come at regular times? Change the function so
   that each pose has a time. *Hint:* the velocity is the screw divided by the difference of
   the times, and the length of the control step has to be adjusted.

4. The path of a robot has to begin and end at rest. How can you get this with `through`?
   *Hint:* change the time and not the path. Use $s(t) = 3t^2 - 2t^3$ in place of $t$.

5. Compute with `spline` how fast the tip of a probe moves, and how fast the flange. When is
   one of them faster? *Hint:* `velocity_of` for the places of both.

6. Smooth the noisy reports *twice*: use the poses of the spline at whole-number times as the
   input for another spline. Does the error become smaller? What happens to the nodding?
   *Hint:* at a pose, the spline is the mean of three neighbors, with the weights ⅙, ⅔, ⅙.
