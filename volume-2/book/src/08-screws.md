# Screws

So far a rigid body turned about its center of mass, or its center of mass moved. The two
motions had separate equations in separate chapters. A drone with one broken motor does both
at once, and so does a door on two springs, a satellite whose thruster is slightly off
center, and every link of a robot arm.

In the projective algebra of Volume 1, Chapter 18, a translation and a rotation are the same
kind of element, and any combination of them is a screw motion. This chapter does mechanics
with screws: one velocity, one momentum, one force and one equation. It also shows what
happens when one takes this unity too literally.

**In this chapter you will learn:**

- how a single bivector describes the velocities of all points of a moving body;
- why a force is a line, and what the sum of two forces is;
- how the inertia of a body connects velocity and momentum;
- the equation of motion that contains Newton's and Euler's;
- when this unification pays, and when it only looks elegant.

## The velocity of a body

We work in $\mathcal{G}(3,0,1)$. A **motor** $M$, a product of a rotation and a translation,
carries the body from its reference place to its present one. A point $P_0$ of the body is
now at $P = M P_0\widetilde{M}$. As for rotors in Chapter 2, $M\widetilde{M} = 1$ means that
$\dot M\widetilde{M}$ is a bivector, and we write

$$
\dot M = -\tfrac12\,V\,M = -\tfrac12\,M\,V_B
$$

$V$ is the velocity as seen from space, and $V_B = \widetilde{M}\,V M$ is the same as seen
from the body. The velocity of any point follows as for vectors, with the commutator
product:

$$
\dot P = P \times V
$$

What is in $V$? A bivector of $\mathcal{G}(3,0,1)$ has six components. Three belong to the
planes $\mathbf{e}_{23}$, $\mathbf{e}_{31}$, $\mathbf{e}_{12}$ and describe turning. The
other three contain $\mathbf{e}_0$ and describe a shift:

$$
V = \Omega + \mathbf{e}_0 \wedge \mathbf{v}
$$

Here $\Omega$ is the rate of turning, and $\mathbf{v}$ is the velocity of that point of the
body that is just at the origin. Such a bivector is called a **screw**. (The library calls
it a velocity screw, and robotics calls it a *twist*.) If the motion is a pure rotation, $V$
is a line, the axis. In general it is a line and a shift along the line: at every moment,
every moving body is a screw.

```rust
{{#include ../../../bladeworks/src/screws.rs:screws}}
```

## Forces are lines

Chapter 4 mentioned that a force can be moved along its own direction without changing its
torque. What cannot be changed is the *line* in which it acts. In projective geometry a line
is an object. It joins the point of application $P$ and the direction $F$, which is a point
at infinity:

$$
W = P \vee F
$$

This bivector contains everything that a force does: the direction, the strength, the line,
and the torque with respect to every point. The functions above show how short it is in
code.

What is the sum of two forces? In school you learn the parallelogram: shift both forces
along their lines to the point where the lines meet, and add the arrows. This works in the
plane, if the forces are not parallel. With bivectors, the sum of the lines *is* the
resulting force:

![Two forces whose lines meet add up to a force through the same point, and two opposite parallel forces add up to a pure torque.](../images/ch08-force-lines.svg)

The right side of the picture shows the case that is a nuisance in school: two forces of the
same size, opposite, on parallel lines. Their arrows add up to zero, and yet the body begins
to turn. The sum of the two bivectors is not zero. It is a line at infinity, a **pure
torque**. The library has a function for it, and a test confirms that both are equal:

$$
P \vee F - Q \vee F = \text{the pure torque } (\mathbf{p} - \mathbf{q}) \wedge \mathbf{F}
$$

In space, two lines need not meet at all. The sum of two skew forces is then a screw, a
force together with a torque around its own direction. That is what your hand does with a
screwdriver. This general case is called a *wrench*.

There is an ancient puzzle in this. A line of motion and a line of force are both bivectors
with six components. A wrench is a sum of forces, a twist is a sum of rotations. Which two
of them belong together? The *power* gives the answer. It is the number

$$
V \vee W
$$

For a force $\mathbf{F}$ at a point with the velocity $\mathbf{u}$, this is
$\mathbf{F}\cdot\mathbf{u}$. For a torque it is torque times rate. It is zero if the axis of
a pure rotation meets the line of the force: whoever pushes against the hinge of a door does
no work.

## Momentum and inertia

Momentum is made of the same stuff as force. A small piece of the body with the mass $m$ at
the point $P$, moving with the velocity $\mathbf{u}$, has the momentum $P \vee m\mathbf{u}$:
a line through $P$ in the direction of the motion. The sum over all pieces is the momentum
of the body, a single bivector. It contains the ordinary momentum *and* the angular
momentum.

For a rigid body, all the velocities come from one $V$. So the momentum is a linear function
of $V$, and this function is the inertia. In a frame with the origin at the center of mass
and the axes along the principal axes, the function is as simple as possible. Six numbers
get multiplied by six constants: the components of $\Omega$ by the three moments, and those
of $\mathbf{v}$ by the mass, three times. Then the complement (Volume 1, Chapter 14)
exchanges the two groups:

```rust
{{#include ../../../bladeworks/src/screws.rs:body}}
```

> [!IMPORTANT]
> The exchange is not a matter of taste. A translation of the body belongs to the *directions*
> of the momentum lines, and a rotation around the origin to the lines at infinity. The
> component of $V$ with $\mathbf{e}_{01}$ becomes the component of $P$ with
> $\mathbf{e}_{23}$. Velocity and momentum are different kinds of screws, and the dual sits
> between them. With matrices, one writes both as columns of six numbers, and must remember
> which column is of which kind.

One of the tests in the library builds a body from six mass points, adds up their lines
$P \vee m\mathbf{u}$ and compares the sum with `momentum_of`.

## One equation

Forces change the momentum. In space, for lines as for vectors:

$$
\dot P = W
$$

This single equation contains $m\dot{\mathbf{v}} = \mathbf{F}$ in the components of the
direction, and $\dot L = N$ in the others. In the frame of the body, the momentum is
$P_B = \widetilde{M}PM$. The product rule is applied just as in Chapter 7, and the result
has the same form:

$$
\dot P_B = V_B \times P_B + W_B
$$

If you write it in components, you find Euler's equations, and beside them Newton's law in a
turning frame with a term $m\,\mathbf{v}_B \rfloor \Omega_B$ that looks like an apparent
force from Chapter 2. We do not have to write it in components.

In a program, the state consists of the motor and the momentum in space. Without forces, the
momentum does not change at all, and only the motor has to be advanced:

```rust
{{#include ../../../bladeworks/src/screws.rs:step}}
```

`kick` is Newton's law. `coast` follows the pattern of `RigidBody::free_step`. We return to
it in a moment, because it was not our first idea.

## At work: a thruster off center

A probe of 100 kg has a small engine at its rear. The engine should push exactly through the
center of mass. But it is mounted a centimeter off the axis:

```rust
{{#include ../../code/examples/ch08_thruster.rs:probe}}
```

With screws, the force is one line. It is fixed in the frame of the probe, and the pose
carries it into space:

```rust
{{#include ../../code/examples/ch08_thruster.rs:screw}}
```

```text
{{#include ../../code/output/ch08_thruster.txt:1:6}}
```

A centimeter is a lot. After 40 seconds, the engine already points backward. The probe
begins to turn, the thrust changes its direction, and the path becomes a spiral.

![A probe with a thruster off center turns faster and faster, and its path bends away.](../images/ch08-thruster.svg)

The classical way needs two equations: Newton's for the center of mass and Euler's for the
attitude.

```rust
{{#include ../../code/examples/ch08_thruster.rs:split}}
```

This is not longer. The torque is computed once, by hand, before the loop. In the first
version it was contained in the line.

### Too much unity

Now for the step of the free motion. If $V$ is one thing, then it is natural to treat it as
one, and to use the midpoint method for all six components:

```rust
{{#include ../../code/examples/ch08_thruster.rs:naive}}
```

This is how the library did it at first. All the tests passed: the momentum was constant,
the energy almost, and the results were of order 2. Then came this example:

```rust
{{#include ../../code/examples/ch08_thruster.rs:errors}}
```

```text
{{#include ../../code/output/ch08_thruster.txt:8:12}}
```

With 500 steps, the program with two equations is wrong by less than a millimeter, and the
elegant one by eleven *meters*. What went wrong? A probe that turns and flies has a screw
velocity. Following it for half a step leads along a small helix. But the center of mass
moves in a straight line, and so the midpoint is a millimeter off. That seems harmless. But
the momentum is a line in space, and the spin is what remains of it when the center of mass
is subtracted. With a momentum of a hundred kilogram meters per second, a millimeter to the
side is an error of 0.1 in the spin, a few percent of the total. This happens in every step.

The remedy is to respect that the energy is a sum of parts: one for the flight, and three
for turning in the principal planes. If only one part acts, the screw is constant, and the
motion is exact. `coast` chains these motions, and now both programs agree to the last digit
that is printed.

There is a moral in this. That the mathematics unites two things is a good reason to *think*
of them as one. It is no reason to *compute* them as one. Here the separation into center of
mass and rotation is a fact of physics, and the algorithm has to know it.

## When it pays

- **It pays for chains of bodies.** In a robot arm, each link moves relative to the one
  before, about an axis that lies somewhere in space. Velocities are passed outward from
  joint to joint, and forces inward. Each of these steps is a single sandwich product.
  Separate equations need the arm of each force and each velocity, at each joint, and this
  is where the errors in signs live. Volume 4, Chapter 9 does it.
- **It pays for contacts and constraints.** A force through a contact is a line, and a hinge
  is a line. Whether the hinge can carry the force is a question about $V \vee W$.
- **It does not pay for a free body in uniform gravity.** Center of mass and attitude do not
  know of each other, and the two equations of Chapters 3 and 7 are simpler and faster.

The idea is older than geometric algebra. Robert Ball published *A Treatise on the Theory of
Screws* in 1900. In robotics, the same calculations are done with *spatial vectors*, columns
of six numbers with matrices of six by six. These libraries are fast and well tested. If you
build a robot, use them. What the algebra adds is that the columns get a meaning: they are
lines.

## Common confusions

**"The $\mathbf{v}$ in the screw is the velocity of the center of mass."** It is the
velocity of the point of the body that is at the *origin*. In the frame of the body, where
the origin is the center of mass, both are the same. In space they are not.

**"A pure torque acts at the point where the motor is mounted."** A line at infinity has no
point. Two opposite forces turn a free body around its center of mass, wherever they act.

**"The letter $P$ is a point and a momentum."** Here the letters are scarce. The point
stands on the left of a join, and the momentum on the left of an equals sign. In the code
they have different names.

**"Everything can be written as one equation, so it must be deep."** Everything can be
written as one column of numbers as well. The unity is useful as far as it makes something
easier: here, the change of the reference frame and of the reference point.

## Summary

- The velocity of a moving body is a bivector of $\mathcal{G}(3,0,1)$,
  $V = \Omega + \mathbf{e}_0\wedge\mathbf{v}$, a line with a shift along it.
- A force is the line $P \vee F$. The sum of forces is the sum of the lines, and two
  opposite forces are a pure torque.
- Power is $V \vee W$. Energy is $\frac12\,V \vee P$.
- The inertia scales six components and takes the complement. Momentum and velocity are dual
  to each other.
- $\dot P = W$ in space, and $\dot P_B = V_B \times P_B + W_B$ in the body, contain Newton's
  and Euler's equations.
- A numerical method should still treat flight and rotation as separate parts.

## Exercises

1. A door is hinged in the $z$ axis. Write its velocity as a screw. What is its power under
   a force along a line that is parallel to the hinge?
   *Hint:* parallel lines meet at infinity.

2. Three forces act on a body that is at rest. Show that their lines lie in one plane and
   meet in one point, or are parallel.
   *Hint:* the sum of the three bivectors is zero, so the third is minus the sum of the
   other two, and it is a line.

3. Let the probe in `ch08_thruster` spin faster around its long axis, with a rate of 0.5
   instead of 0.05. What happens to the path? Why are some rockets made to spin?
   *Hint:* the direction of the torque turns with the probe, and its effect averages out.

4. Show that in space $\dot P = W$ becomes $\dot P_B = V_B \times P_B + W_B$ in the body's
   frame.
   *Hint:* use the calculation of Chapter 7 with $M$ for $R$.

5. Where is the axis of the screw $V = \Omega + \mathbf{e}_0\wedge\mathbf{v}$, if
   $\mathbf{v}$ lies in the plane $\Omega$? Which point of a rolling wheel lies on it?
   *Hint:* on the axis, the velocity $\mathbf{v} + \mathbf{x}\rfloor\Omega$ is zero.

6. Add a second, weaker engine to the probe that pushes sideways at the rear. Can you find a
   constant thrust that keeps the direction of the long axis fixed? What does the probe do
   then? *Hint:* the two torques must cancel. The sum of the two lines then passes through
   the center of mass.
