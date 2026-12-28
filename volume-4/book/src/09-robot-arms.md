# Robot Arms

An industrial robot with six joints is a chain of six hinges. Each hinge is a line in space.
If a joint turns, everything behind it turns about this line. Textbooks describe the chain
by a frame on every link and four parameters for each joint, and beginners spend their first
week finding out which axis is which.

With motors, the chain is a product. Write down the six lines, as they are when the arm is
in its home position, and multiply six exponentials. This is known in robotics as the
*product of exponentials*. It is usually written with matrices, and it does not need
geometric algebra. What the algebra adds is that the axes, the motions, the velocities and
the forces are elements of the same kind. In this chapter you will see that nearly every
quantity of robotics is a line, or a sum of lines.

**In this chapter you will learn:**

- how to describe an arm by its axes and nothing else;
- why the columns of the Jacobian are lines;
- how to find the angles for a pose, step by step and with a formula;
- what a singular position is, and what it does to a robot;
- how to compute the torques of the motors, at rest and in motion.

## Forward: a product of motors

Our arm stands on a table. Its first axis is vertical. The second one, in the shoulder, and
the third, in the elbow, are horizontal. The last three meet in one point, the wrist. At
home, the upper arm points up and the forearm forward:

![The arm at home, and reaching forward with a weight. The dashed lines are the axes.](../images/ch09-arm.svg)

```rust
{{#include ../../code/src/workshop.rs:arm}}
```

That is the complete description: six lines, and the pose of the tool at home. There is no
frame on any link. If you have a drawing of a real robot, you can fill this in within
minutes.

Which motion does the joint $i$ make when it turns by the angle $\theta_i$? The rotation
about its axis $L_i$. Turn the *last* joint first. All the others are still at home, so its
axis is where the drawing says. Then turn the last but one. It carries the last joint along,
and its own axis is still at home. Go on like this to the base:

$$
M(\theta) = e^{-\theta_1L_1/2}\;e^{-\theta_2L_2/2}\cdots e^{-\theta_6L_6/2}\;M_0
$$

Every axis enters as it is in the drawing. This works because we have chosen a clever order,
from the tool to the base. The result does not depend on the order in which the joints
*really* turn.

```rust
{{#include ../../../bladeworks/src/linkage.rs:arm}}
```

A joint that slides instead of turning has a line at infinity as its axis, and the
exponential of it is a translation. The formula does not change. This is one of the places
where the elements at infinity save an entire case.

## The Jacobian is a list of lines

If the joints turn with the rates $\dot\theta_i$, how does the tool move? Joint $i$ turns the
tool about the axis $L_i'$, *as it is now*. Velocities are bivectors, and add up:

$$
V = \dot\theta_1L_1' + \dot\theta_2L_2' + \cdots + \dot\theta_6L_6'
$$

The present position of an axis is its home position, moved by all joints before it. The
function `axes_now` above does this, and there is nothing else to it.

In robotics, the matrix that leads from the rates of the joints to the velocity of the tool
is called the *Jacobian*. It has six rows and six columns. The formula says what the columns
are: the six numbers of the axes. You can point at each of them with your finger. The
program `ch09_reach` prints them for one position, together with the velocity that each joint
gives to the tool:

```rust
{{#include ../../code/examples/ch09_reach.rs:axes}}
```

```text
{{#include ../../code/output/ch09_reach.txt:1:8}}
```

The sixth axis passes through the tool, so the last velocity is zero. The first joint is the
one with the longest lever. You could find all these numbers with a ruler.

## Backward: from the pose to the angles

A program for a robot has the opposite problem. The tool has to be *there*, and in *this*
direction. Which angles do it?

Start anywhere, for example with the present angles, and look at what is missing. The motion
that would bring the tool from its pose $M$ to the goal $G$ is $G\widetilde{M}$. Its
logarithm $\Theta$ is a screw, and thus a sum of lines. We need small changes of the angles
with

$$
\Delta\theta_1L_1' + \cdots + \Delta\theta_6L_6' = \Theta
$$

These are six linear equations for six unknowns. If the changes were infinitely small, we
would be there. They are not, so repeat this until the rest is zero. It is Newton's method,
with an arm.

For the linear equations, the library gets a small solver. It collects equations one by one,
and finds the solution with the smallest sum of squared errors. If there are as many
equations as unknowns, this error is zero. We need it again in the next three chapters, with
many more equations:

```rust
{{#include ../../../bladeworks/src/least_squares.rs:squares}}
```

And this is the search:

```rust
{{#include ../../../bladeworks/src/linkage.rs:reach}}
```

Three details are there for a reason. First, all lines are moved so that the tool is at the
origin. The moment of a line is the velocity of the *origin*, and the point that we care
about is the tool, not the foot of the robot. Second, no step is longer than half a radian,
because the linear equations are good only for small angles. Third, there is the *damping*.
We come to this in a moment.

```rust
{{#include ../../code/examples/ch09_reach.rs:search}}
```

```text
{{#include ../../code/output/ch09_reach.txt:10}}
```

The goals come from random angles, so all of them can be reached. In one of fifty cases, the
search does not get there within a hundred steps. A real program then tries again from
another start.

## A formula for this arm

There is a better way for arms like ours, and most industrial robots are of this kind. Three
axes that meet in a point allow a *closed solution*.

The three last joints do not move the point in which their axes meet. So the wrist depends
only on the first three angles, and we know where it has to be. The first angle turns the
arm toward it. After this, everything is in one vertical plane. Shoulder, elbow and wrist
form a triangle with three known sides, and school geometry gives the second and the third
angle. What is still missing is a rotation about the wrist, and it is split into turns about
three axes.

```rust
{{#include ../../code/examples/ch09_reach.rs:closed}}
```

```text
{{#include ../../code/output/ch09_reach.txt:12:21}}
```

There are *eight* solutions for the same pose. The arm can face the goal or reach backward
over its shoulder. The elbow can be up or down. And the wrist can bend one way, or turn by
180° and bend the other way. The search finds one of them, and which one depends on the
start. The formula returns all, without any iteration, and one can choose the one that does
not bang the elbow against the wall.

What is the part of geometric algebra here? It is small. The motor `first` and the pose of
the goal give the remaining rotation in one line. The rest is trigonometry, as in every
textbook. Do not look for an elegant solution when a triangle will do.

## Where the lines depend on each other

Look at the arm at home. The axes 4 and 6 are the same line. If both joints turn in opposite
directions, the tool does not move. And there is a movement that no joint can produce any
more. Six lines that are not independent do not reach all velocities. This is a *singular
position*.

Being close to it is bad enough. The program asks for a harmless movement, sideways at 10 cm
per second, and prints the speed of the fastest joint:

```text
{{#include ../../code/output/ch09_reach.txt:23:27}}
```

With a wrist that is almost straight, the joints 4 and 6 race in opposite directions, at a
full turn per second. Robots that are led through this position stop with an error, or
frighten somebody.

In the language of lines, one can see singular positions in a drawing. Two axes that
coincide are the simplest case. Three axes in a common plane that meet in one point, or are
parallel, are another one: as bivectors, one of them is a sum of the other two. An engineer
with some experience looks for them when the robot is placed in its cell.

For the search, a singular position means that the linear equations have no unique solution,
or one with enormous steps. This is what the damping is for. The equations
$\sqrt{\lambda}\,\Delta\theta_i = 0$ are added to the list. They are not important enough to
do harm in normal cases, but they decide if nothing else does. In `reach`, $\lambda$ gets
smaller together with the error, so that the last steps are as fast as in Newton's method.

## Forces are lines too

A part with a mass of 3 kg hangs at the tool. Which torque does this cause in each joint?

The force of its weight is a line: through the tool, straight down, with a size of 29
newtons. In Volume 2, Chapter 8, it was called $W$. And the number $V \vee W$ was the power
of a force on a body that moves with the velocity $V$. If only the joint $i$ turns, with one
radian per second, the velocity is its axis $L_i'$, and the power is the torque. So the motor
in the joint has to deliver

$$
\tau_i = -L_i' \vee W
$$

The two lines appear with equal rights, the axis of the joint and the line of the force.
Their product is zero if they meet or are parallel. This is why nobody gets tired holding a
heavy bag close to the body: the line of the force passes near the shoulder.

Now each link of the arm has a weight, too, and every joint carries everything that is
behind it. And when the arm moves, the links must be accelerated, which takes forces as
well. The method of Newton and Euler does all of this in two passes. The mass of a link is
described by three things:

```rust
{{#include ../../../bladeworks/src/linkage.rs:link}}
```

`momentum` is the map from velocity to momentum of Volume 2, Chapter 8. In the frame of the
body it only multiplies six numbers, and the motors lead into this frame and back.

```rust
{{#include ../../../bladeworks/src/linkage.rs:torques}}
```

**Outward.** The velocity of a link is that of the link before, plus its own axis times the
rate. For the acceleration we need the derivative of this. The rates change, and the axes
too, because they are carried along. A line that moves with the velocity $V$ changes by
$\dot{L} = L \times V$, the commutator product. In the same way the momentum of a link
changes for two reasons: the velocity changes, or the momentum is just carried around. This
derivative is the force that the link needs. A part of it is supplied by gravity, and the
joints have to supply the rest.

**Inward.** Begin at the tool. The sum of all forces on the way is what has to go through a
joint. The product with its axis is the share that the motor must deliver. The bearings take
the other five parts.

In a textbook with vectors, the outward pass has six to eight formulas, with cross products
of cross products. Each joint has a vector to its center of mass and another one to the next
joint. Here there are no such vectors. The lines know where they are. That is the promise
from Volume 2, Chapter 8, and it is kept.

Is it correct, with all signs? There is a test that does not repeat the calculation. The
power of all motors must be the change of the energy, kinetic and potential together:

```rust
{{#include ../../../bladeworks/src/linkage.rs:energy}}
```

The test takes an arm with random axes and links, and 20 random movements. The second part
does the same for a force on the tool.

A good way to judge a test is to break the program on purpose. Change the sign of the first
commutator product, the one with the axes, and the test fails. Now change the sign of the second
one, `momentum.commutator(velocity)`. The test passes, although the torques are wrong! The
reason is physics. This term is the force that turns the momentum around, as with a spinning
top. It is always perpendicular to the motion, $V \vee (P \times V) = 0$, and does no work. An
energy balance cannot see it.

So a second test is necessary, and it must look at each joint on its own. The equations of
Lagrange from Volume 2, Chapter 9 do that. They need only the energy, and give the torque of
each joint as the change of its momentum, minus the slope of the energy with its angle:

$$
\tau_i = \frac{d}{dt} \frac{\partial T}{\partial \dot\theta_i} - \frac{\partial T}{\partial \theta_i}
$$

The library calculates both derivatives from small differences and compares. This test fails
for both signs.

## At work: reach and payload

`ch09_payload` lets the arm reach forward, and prints the torques that hold it:

```rust
{{#include ../../code/examples/ch09_payload.rs:hold}}
```

```text
{{#include ../../code/output/ch09_payload.txt:1:4}}
```

Joint 2, the shoulder, has the hardest work, and most of it is for the arm itself. The first
joint has nothing to do. Its axis is vertical, all the weights are parallel to it, and the
product of parallel lines is zero.

The third row comes from a calculation without any force. If a joint turns by a small angle,
the potential energy of all weights changes, and the quotient is the torque. Both agree.

Then the arm swings to another pose in 0.8 seconds, without the part:

```rust
{{#include ../../code/examples/ch09_payload.rs:lift}}
```

```text
{{#include ../../code/output/ch09_payload.txt:5:7}}
```

At rest, the first joint needed nothing, and now it needs 104 N m, to start the arm and to
stop it. The shoulder needs 1.7 times as much as for holding. A designer chooses motors
by these numbers, not by the weight. The last line is the check once more: the work of all
joints during the movement is what the arm has gained in height, since it stands still
before and after.

A controller for a real robot runs this calculation a thousand times per second and gives
the result to the motors. A slower loop corrects only what the model got wrong. For such
purposes there are good libraries. Pinocchio, for example, is written in C++ and uses
*spatial vectors*, columns of six numbers. If you compare its formulas with ours, you will
recognize every line. The library gafro (Appendix A) does the same with geometric algebra.

## Common confusions

**"The Jacobian maps to the velocity of the tool."** To the velocity as a bivector, whose
moment is the velocity of the point at the origin. Many books use the velocity of the tool
point instead. Both are correct, and mixing them is a popular mistake.

**"The axes in the product have to be updated while the arm moves."** In the product of
exponentials they are the axes at home, always. The present axes are needed for velocities
and forces.

**"A singular position is a flaw of the calculation."** It belongs to the arm. Different
coordinates do not help. A seventh joint does.

**"With more joints than six there is no solution any more."** There are more solutions, a
whole curve of them. `reach` works for them without a change, and the damping chooses a
small step.

## Summary

- An arm is described by its axes at home and the pose of its tool. Its motion is a product
  of exponentials.
- The velocity of the tool is the sum of the present axes, times the rates. These lines are
  the columns of the Jacobian.
- The angles for a pose come from an iteration with linear equations, or for a wrist with
  three axes through a point, from a formula with eight solutions.
- If the lines depend on each other, the arm is in a singular position, and close to it the
  joints have to race.
- A force is a line. Its torque on a joint is the product $\vee$ with the axis.
- The method of Newton and Euler passes velocities outward and forces inward. The energy
  balance tests it, except for forces that do no work. The equations of Lagrange test the rest.

## Exercises

1. Describe an arm with two joints in a plane, with links of 1 m, as an `Arm<2>`. Compute the
   position of the tool with `pose` and compare it with sine and cosine. *Hint:* two parallel
   axes along $\mathbf{e}_3$.

2. For which angles is the arm of Exercise 1 singular? *Hint:* in the plane, the velocity of
   the tool has two components. When do both joints move it in the same direction?

3. Give the robot a rail: a joint that slides along $\mathbf{e}_2$, before the first axis.
   *Hint:* its axis is a `Line` with the direction zero and the moment $\mathbf{e}_2$. With
   seven joints, what does `reach` do?

4. Which of the eight solutions is the closest to the present angles? Write the function that
   finds it. *Hint:* the largest difference of an angle decides about the time. Think of
   angles that differ by a full turn.

5. Compute the torques for holding the empty arm from the product of lines alone, without
   `torques`. *Hint:* for each joint, sum up $-L_i' \vee W_j$ over all links $j \ge i$.

6. Let the arm fall: at rest in the pose `reaching`, with motors switched off, what are the
   accelerations of the joints? *Hint:* the torques depend linearly on the accelerations.
   Call `torques` once with zero, and six times with one acceleration equal to 1. Then
   solve six equations.
