# Least Action

Throw a ball to a friend, so that it arrives after one second. Of all the ways in which the
ball could make the trip, along a straight line, in a high arc, with a detour through the
garden, it takes one. Newton explains this moment by moment: at every point, gravity bends
the path a little.

There is another explanation that looks at the trip as a whole. Give every imaginable path a
score: at each moment, kinetic energy minus potential energy, added up over the time of the
trip. The path that the ball takes is the one whose score does not change, to first order,
when the path is deformed a little. The score is called the **action**, and the principle
covers all of classical mechanics, and more.

Chapter 1 used this for a pendulum and did not explain much. Now we do it properly, first
with a computer that improves paths, and then with an equation.

**In this chapter you will learn:**

- what the action of a path is, and how to compute it;
- how to find a motion by improving a path, without any equation of motion;
- why the word *least* is wrong;
- how the Euler–Lagrange equation follows from the action;
- why any coordinates will do, and what that is worth;
- how to simulate a machine from two lines that describe its energies.

## The score of a path

A system is described by one or more coordinates $q$, such as a height or an angle. Its **Lagrangian**
is the difference of the kinetic and the potential energy, as a function of the coordinates
and their rates:

$$
L(q, \dot q) = T - V
$$

The action of a path $q(t)$ between two moments is

$$
S = \int_{t_0}^{t_1} L\,dt
$$

For a program, a path is a list of points. We divide the time into short intervals of the
length $h$. In each of them, the rate is the difference of two neighbors divided by $h$, and
the integral becomes a sum:

$$
S = \sum_k L\Big(q_k, \frac{q_{k+1} - q_k}{h}\Big)\,h
$$

In the library, a system is a type that knows its Lagrangian, a function of any numbers that
can be added, multiplied and so on:

```rust
{{#include ../../../bladeworks/src/lagrange.rs:lagrangian}}
```

Being generic over `Real` has a purpose, as in Volume 1, Chapter 20. The function can be
called with ordinary numbers and with dual numbers, and the latter give us all derivatives
for free. Here are two systems with one coordinate:

```rust
{{#include ../../code/examples/ch09_find_the_path.rs:systems}}
```

And here is the score of a path whose two ends are fixed:

```rust
{{#include ../../code/examples/ch09_find_the_path.rs:action}}
```

## Letting the computer look

Throw the ball straight up so that it is back in your hand after one second. We know when
and where the path begins and ends. In between, we know nothing, and start with the simplest
assumption: the ball stays in the hand for the whole second. This path has the action zero.

Now we improve it. `partials` gives the slope of the action for each of the inner points:
how much would the sum change if this point were a little higher? Then every point moves a
little in the direction that lowers the sum:

```rust
{{#include ../../code/examples/ch09_find_the_path.rs:search}}
```

```text
{{#include ../../code/output/ch09_find_the_path.txt:1:6}}
```

![After more and more rounds of improvement, the path of the ball rises from a flat line to a parabola.](../images/ch09-paths.svg)

The flat line rises and becomes a parabola, the same parabola that Newton's law gives. No
line of the program says anything about falling, about forces or accelerations. There is
only a score, and a computer that tries to lower it.

Why does the ball go up at all? The score is kinetic *minus* potential energy. High up, the
potential energy is large, and this lowers the score. But to get there and back in one
second, the ball has to be fast, and this raises it. The parabola is the best compromise.

> [!NOTE]
> How does the ball *know* the best path in advance? It does not. The principle and Newton's
> law are two descriptions of the same motion, and we are about to derive one from the
> other. If the action cannot be improved for the whole path, it cannot be improved for any
> short piece of it either, and for very short pieces this is a statement about the forces
> at one place.

## Least?

The same program should find the motion of a weight on a spring. It shall go from 0 to 1,
once in two units of time and once in four:

```text
{{#include ../../code/output/ch09_find_the_path.txt:8:13}}
```

For the short time everything is fine. For the long one, the sum falls and falls, without
any limit. There is no path with the least action.

It is easy to see why. Let the path make a large detour, with the size $A$. The potential
energy that lowers the score grows with $A^2$, and so does the kinetic energy that raises
it. For a short trip, a large detour needs a high speed, and the kinetic energy wins. For a
long trip there is time enough, and the potential energy wins. The boundary is half a
period, here $\pi$ units of time.

But the weight on the spring does move, for four units of time and longer. What is special
about its true path? The action has no slope there. The path is like a mountain pass: in one
direction the ground rises, in the other it falls, and at the pass itself it is level. Such
a path is **stationary**, and that is what the principle demands. "Least action" is an old
name, and it is wrong.

To find a pass, one does not walk downhill. One looks for the place where all slopes are
zero. This is a task for Newton's method, with second derivatives:

```rust
{{#include ../../code/examples/ch09_find_the_path.rs:newton}}
```

```text
{{#include ../../code/output/ch09_find_the_path.txt:15:16}}
```

One step suffices, since the slopes of this action are linear functions of the points. The
rest of 0.009 comes from the division into 20 intervals. The second derivatives come from
dual numbers whose components are again dual numbers:

```rust
{{#include ../../../bladeworks/src/dual.rs:second}}
```

## From the sum to an equation

When does one inner point $q_k$ have no slope? It appears in only two terms of the sum, in
the interval before it and in the one after it. Let us write $p$ for the slope of $L$ with
respect to the rate. This is called the **momentum** that belongs to $q$:

$$
p = \frac{\partial L}{\partial\dot q}
$$

For $L = \frac12m\dot q^2 - V(q)$ it is the ordinary momentum, $m\dot q$. If we raise $q_k$
a little, the rate in the interval before it grows, the rate in the interval after it
shrinks, and the Lagrangian itself changes with the position. Together, the slope of the sum
is

$$
p_{k-1} - p_k + h\,\frac{\partial L}{\partial q}(q_k)
$$

It must be zero:

$$
\frac{p_k - p_{k-1}}{h} = \frac{\partial L}{\partial q}(q_k)
$$

This is a rule for the next step. From two neighbors it gives the third. For
$L = \frac12m\dot q^2 - V(q)$ it reads

$$
m\,\frac{q_{k+1} - 2q_k + q_{k-1}}{h^2} = -V'(q_k)
$$

and this is the leapfrog method of Chapter 3, written with positions only. So the method
with the strange long memory was not invented by a clever programmer. It is what remains of
the principle of stationary action when time comes in steps. Chapter 17 builds on this.

Now let $h$ shrink. The difference quotient becomes a derivative, and we get the **Euler–Lagrange
equation**:

$$
\frac{d}{dt}\frac{\partial L}{\partial\dot q} = \frac{\partial L}{\partial q}
$$

If there are several coordinates, there is one such equation for each. For a particle with
the potential energy $V$, the left side is $m\ddot q$, the right side is the force, and we
are back at Newton's law. Appendix C derives the equation with integrals, the way most books
do it.

## Any coordinates

So far we have gained nothing but a detour. The gain comes from a property of the action
that is easily overlooked. The score of a path is a number, and it does not depend on how we *describe*
the path. If one path is stationary, it is stationary in every description. So the equation
has the same form in all coordinates. Newton's law does not have this property.

Take a planet, with the distance $r$ and the angle $\varphi$. A small step has the length
$dr$ outward and $r\,d\varphi$ across, so

$$
L = \tfrac12\left(\dot r^2 + r^2\dot\varphi^2\right) + \frac{k}{r}
$$

The two equations are written down in a minute:

$$
\ddot r = r\,\dot\varphi^2 - \frac{k}{r^2}, \qquad \frac{d}{dt}\left(r^2\dot\varphi\right) = 0
$$

In the first one stands the centrifugal term of Chapter 2, although we have not thought of
any turning frame. The second one is Kepler's second law. The angle itself does not occur in
$L$, and so its momentum is constant. Chapter 12 makes a theorem out of this observation.

What is this freedom worth? For machines with joints, wheels and rails it is worth
everything. One takes the angle of each joint as a coordinate, and the forces *in* the
joints, which nobody asked for, do not even appear. That is why engineers and physicists
have used this method for more than 200 years.

It has its price. Coordinates can fail at some places, such as $\varphi$ at $r = 0$, or
longitude at the poles. And nothing forces a coordinate to have a geometric meaning. A list
of angles does not know that they turn in planes.

> [!NOTE]
> This is a chapter without geometric algebra, and that is on purpose. For systems whose
> state is a list of numbers, the algebra has nothing to add, and we do not pretend
> otherwise. It returns in Chapter 11, for a system whose state is *not* a list of numbers:
> a body that can turn freely.

## Derivatives without paper

To simulate a system, we need the accelerations. They are hidden in the left side of the
Euler–Lagrange equation. By the chain rule, the momentum changes because the rates change,
and because the coordinates do:

$$
\frac{d}{dt}\frac{\partial L}{\partial\dot q_i} = \sum_j \frac{\partial^2L}{\partial\dot q_i\,\partial\dot q_j}\,\ddot q_j + \sum_j \frac{\partial^2L}{\partial\dot q_i\,\partial q_j}\,\dot q_j
$$

The first sum contains a matrix that multiplies the accelerations. It plays the role of the
mass. So we have to solve a system of linear equations: matrix times accelerations is a
known right side. A computer can do all of it, the derivatives and the solution:

```rust
{{#include ../../../bladeworks/src/lagrange.rs:accelerations}}
```

The momenta and the energy come from first derivatives. The energy is
$\sum p_i\dot q_i - L$. For $T - V$ with an ordinary kinetic energy, this is $T + V$:

```rust
{{#include ../../../bladeworks/src/lagrange.rs:momenta}}
```

## At work: a machine from two lines

Two rods hang from each other, each with a weight at its end. This is the **double
pendulum**, a famous test for textbooks, since Newton's method requires the forces in both
rods. The positions of the weights follow from the two angles, and so do their speeds and
heights. The Lagrangian needs a few lines:

```rust
{{#include ../../code/examples/ch09_double_pendulum.rs:pendulum}}
```

And that is all the physics. The simulation works for any system:

```rust
{{#include ../../code/examples/ch09_double_pendulum.rs:follow}}
```

```text
{{#include ../../code/output/ch09_double_pendulum.txt:1:7}}
```

The motion looks irregular, and it is (Chapter 19). The energy is constant to six decimals,
and this is a strong test. A single wrong sign in the accelerations would destroy it.

The planet in polar coordinates runs through the same functions. Its radial acceleration
contains the centrifugal term, which nobody typed in:

```rust
{{#include ../../code/examples/ch09_double_pendulum.rs:polar}}
```

```text
{{#include ../../code/output/ch09_double_pendulum.txt:9:11}}
```

**For computer science:** what we have is a small interpreter. The input is a description of
a system, and the output is its behavior. The description is short and can be checked by
reading it. The rest, where mistakes would be easy to make, is generated by the types. The
price is speed: for each step, the Lagrangian is evaluated with nested dual numbers for
every pair of coordinates. For two coordinates this does not matter. For a robot with thirty
joints, one uses methods that exploit the structure of the chain (Volume 4, Chapter 9).

## Common confusions

**"Nature is economical."** People have read deep meaning into the word "least" since the
18th century. The spring has shown that the action of a true motion need not be the least.
It is stationary, nothing more.

**"The Lagrangian is the energy."** $L = T - V$, and the energy is $T + V$. The energy is
constant during the motion, and $L$ is not.

**"The coordinate and its rate are not independent. How can one differentiate by one and
hold the other fixed?"** $L$ is a function of two arguments, like any function in a program.
Only when a path is inserted, the second argument becomes the derivative of the first.

**"What about friction?"** The principle in this form covers forces that come from a
potential. Friction does not. One can add it by hand on the right side of the Euler–Lagrange
equation, and then it is no longer a principle of stationary action.

## Summary

- The action is the integral of $L = T - V$ along a path. In a program it is a sum over a
  list of points.
- The true motion between two fixed ends has a stationary action. For short times it is the
  least, for long times in general not.
- Setting the slope for one inner point to zero gives a relation between three neighbors. It
  is the leapfrog method, and in the limit the Euler–Lagrange equation.
- The equation has the same form in all coordinates. Forces in joints and rails do not
  appear.
- With dual numbers, a Lagrangian that is written as a generic function is enough to
  simulate a system.

## Exercises

1. Write the Lagrangian of a weight on a spring, and derive the equation of motion with the
   Euler–Lagrange equation.
   *Hint:* $V = \frac12kq^2$.

2. A bead slides without friction on a wire with the shape $y = f(x)$ under gravity. Write
   the Lagrangian with $x$ as the only coordinate, and derive the equation of motion. What
   is the "mass" of the coordinate?
   *Hint:* $\dot y = f'(x)\,\dot x$.

3. Calculate the action of the ball for the parabola of height $A$, $q = 4At(1 - t)$, during
   one second. Show that it is smallest for the true height.
   *Hint:* it is a quadratic function of $A$.

4. Let `ch09_find_the_path` start from a random path instead of a straight line. Does the
   result for the ball change? How about the spring in four units of time, with Newton's
   method?
   *Hint:* how many stationary paths are there?

5. Connect the lower weight of the double pendulum with a spring to the point from which
   everything hangs. How many lines of the program change?
   *Hint:* the square of the distance is $2 + 2\cos(a - b)$. The rest length may be zero.

6. Show that adding a term $\dot q\,g(q)$ to $L$ does not change the equation of motion.
   *Hint:* it is the derivative of a function of $q$, and its integral depends only on the
   ends.
