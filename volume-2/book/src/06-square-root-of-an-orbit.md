# The Square Root of an Orbit

A comet that almost hits the Sun is a nightmare for an integrator. The force grows without
limit, and the time step has to shrink accordingly. If the comet does hit the Sun, the
equation of motion stops making sense altogether.

There is a change of variables that removes the problem completely, and it is one of the
most surprising facts in mechanics. Take the square root of the orbit, and watch the passage
near the Sun in slow motion. In the new variables the comet is a weight on a spring: a
harmonic oscillator, the simplest system there is. Even a collision is nothing special. The
weight passes through its rest position.

**In this chapter you will learn:**

- how squaring turns an ellipse around its center into an ellipse around a focus;
- how to derive the equation of an oscillator from the inverse square law in four lines;
- how the same idea works in space, where complex numbers do not reach;
- where Kepler's equation comes from;
- how to compute near misses without tiny steps.

## Squaring an ellipse

There are two kinds of ellipses in mechanics. A weight on a spring moves on an ellipse with
the spring's rest position in the *center*. A planet moves on an ellipse with the Sun in a *focus*.
As curves, both are ellipses. As motions they seem to have nothing in common.

Take the first kind, and write its points as even elements of the plane, which are complex
numbers:

$$
U = a\cos s + b\,I\sin s
$$

Then square every point:

![Squaring every point of an ellipse around its center gives an ellipse around a focus. Dots at equal steps of the parameter s are crowded far from the focus and spread out close to it.](../images/ch06-square.svg)

The result is again an ellipse, and now the origin is a focus. You can prove it with the
double angle formulas (Exercise 1), or test it with the oldest definition of the ellipse:
the sum of the distances to the two foci is the same for all points.

```rust
{{#include ../../code/examples/ch06_levi_civita.rs:square}}
```

```text
{{#include ../../code/output/ch06_levi_civita.txt}}
```

Look at the first and the last line. While $U$ goes halfway around its ellipse, $U^2$ goes
all the way around, because $U$ and $-U$ have the same square.

So the shapes fit. Does the *motion* fit as well? A weight on a spring obeys
$\ddot U = -\omega^2 U$. If we square its motion, do we get a planet?

## Changing the clock

Not quite. The planet is fast near the Sun and slow far away, and the squared weight has a
different timing. But the clock is ours to choose. Let the new time $s$ run so that

$$
dt = r\,ds
$$

Far from the Sun, a unit of $s$ is a long time. Close to the Sun it is a short one. If a
program makes equal steps in $s$, it makes automatically small steps in $t$ where the comet
is close to the Sun. We write a prime for the derivative with respect to $s$. By the chain
rule, it is $r$ times the derivative with respect to $t$.

Now the square root. We write the position as

$$
\mathbf{x} = U\,\mathbf{e}_1\,\widetilde{U}
$$

with an even element $U$. You know this formula for rotors. Here $U$ may have any length,
and the length of $\mathbf{x}$ is

$$
r = U\widetilde{U}
$$

So $U$ rotates $\mathbf{e}_1$ and stretches it. In the plane,
$\mathbf{e}_1\widetilde{U} = U\mathbf{e}_1$, so $\mathbf{x} = U^2\mathbf{e}_1$, and $U$
really is a square root. We keep the first form, because it will also work in space.

How does $U$ have to change so that $\mathbf{x}$ moves with the velocity
$\mathbf{v} = \dot{\mathbf{x}}$? Try

$$
U' = \tfrac12\,\mathbf{v}\,U\,\mathbf{e}_1
$$

and check it with the product rule. The reverse of the right side is
$\frac12\,\mathbf{e}_1\widetilde{U}\mathbf{v}$, and $\mathbf{e}_1\mathbf{e}_1 = 1$:

$$
\mathbf{x}' = U'\,\mathbf{e}_1\,\widetilde{U} + U\,\mathbf{e}_1\,\widetilde{U}' = \tfrac12\,\mathbf{v}\,U\widetilde{U} + \tfrac12\,U\widetilde{U}\,\mathbf{v} = r\,\mathbf{v}
$$

This is what the chain rule requires.

## The equation of a spring

Differentiate once more. By the product rule,

$$
U'' = \tfrac12\,\mathbf{v}'\,U\,\mathbf{e}_1 + \tfrac12\,\mathbf{v}\,U'\,\mathbf{e}_1
$$

In the second term we insert $U'$. The two $\mathbf{e}_1$ cancel, and
$\mathbf{v}\mathbf{v} = v^2$ is a number:

$$
\tfrac12\,\mathbf{v}\,U'\,\mathbf{e}_1 = \tfrac14\,v^2\,U
$$

In the first term, $\mathbf{v}'$ is $r$ times the acceleration,
$\mathbf{v}' = -k\,\mathbf{x}/r^2$. We write $\mathbf{x}$ as
$U\,\mathbf{e}_1\,\widetilde{U}$, and once more almost everything cancels:

$$
\tfrac12\,\mathbf{v}'\,U\,\mathbf{e}_1 = -\frac{k}{2r^2}\,U\,\mathbf{e}_1\,\widetilde{U}U\,\mathbf{e}_1 = -\frac{k}{2r}\,U
$$

The sum of both is

$$
U'' = \tfrac12\Big(\tfrac12v^2 - \frac{k}{r}\Big)\,U = \frac{E}{2}\,U
$$

In the bracket stands the energy per mass, and it is constant. There is nothing left of the
inverse square law. For a bound orbit $E$ is negative, and this is an oscillator with the
frequency $\omega = \sqrt{-E/2}$. For $E = 0$, a parabola, $U$ moves in a straight line at
constant speed. For $E > 0$, a hyperbola, it follows hyperbolic functions.

Where is the strength $k$ of the star? It has disappeared from the equation, and is hidden
in the value of $E$ and in the starting values. Where is the singularity? It is gone.
Nothing is divided by $r$. At $r = 0$ the element $U$ passes through zero, with a finite
speed, just like a weight on a spring.

In the plane, this transformation was found by Tullio Levi-Civita at the beginning of the
20th century.

## Space

Read the derivation again, and look for the place where we used that the motion is in a
plane. There is none. The four lines hold in space, too, with

$$
U = \text{number} + \text{bivector}
$$

which now has four components instead of two.

Four numbers for a vector with three? One of them is redundant. If we first turn
$\mathbf{e}_1$ in the plane $\mathbf{e}_{23}$, nothing happens, since $\mathbf{e}_1$ is
perpendicular to it. So $U$ and $U\,e^{\alpha\mathbf{e}_{23}}$ describe the same position,
for every $\alpha$. A whole circle of roots belongs to each vector. While the comet moves,
the root could turn around in this circle in any way it likes. Our formula for $U'$ makes a
choice: the one that adds no unnecessary turning, and that leads to an equation without any
extra terms.

For decades it was believed that Levi-Civita's trick works only in the plane, because in
space there are no complex numbers. In 1965 Paul Kustaanheimo and Eduard Stiefel published
the solution with matrices. In their form, one takes four numbers $u_1, \ldots, u_4$ and

$$
\begin{pmatrix} x_1 \\ x_2 \\ x_3 \\ 0 \end{pmatrix} = \begin{pmatrix} u_1 & -u_2 & -u_3 & u_4 \\ u_2 & u_1 & -u_4 & -u_3 \\ u_3 & u_4 & u_1 & u_2 \\ u_4 & -u_3 & u_2 & -u_1 \end{pmatrix} \begin{pmatrix} u_1 \\ u_2 \\ u_3 \\ u_4 \end{pmatrix}
$$

It is taught to this day as the *KS transformation*. The matrix seems to fall from the sky,
and each of its properties has to be verified by multiplying out. Put it next to

$$
\mathbf{x} = U\,\mathbf{e}_1\,\widetilde{U}
$$

They are the same formula. (With
$U = u_1 - u_2\mathbf{e}_{12} + u_3\mathbf{e}_{31} - u_4\mathbf{e}_{23}$, component by
component. A test in the library checks it.) The second form says what it does: it turns and
stretches a vector. It is one of the best arguments for geometric algebra in this volume.
The calculation is not merely shorter. Somebody who knows rotors could have found it on the
way home.

Kustaanheimo found it, by the way, because he knew that quantum mechanics has quantities
whose "square" is a vector. Elements like $U$ are called **spinors**. A spinor is a rotor
with a length, and it describes an electron. Volume 3 will return to it.

## Kepler's equation, for free

We have $U$ as a function of $s$. To know *when* the comet is there, we have to translate
$s$ back into $t$. Since $dt = r\,ds$ and $r = U\widetilde{U}$, the time is an integral of
squares of sines and cosines, which can be done once and for all. For an ellipse, starting
at the closest point, $r = a\,(1 - e\cos 2\omega s)$, and

$$
t = \int r\,ds = a\,s - \frac{a\,e}{2\omega}\sin 2\omega s
$$

With $\varphi = 2\omega s$ this is $\varphi - e\sin\varphi = 2\omega t/a$, Kepler's
equation. Its mysterious angle is the phase of our oscillator, times two. And the equation
is needed only if somebody asks for the position at a given $t$. If we are content with
positions at equally spaced $s$, there is no equation to solve.

In the library, a `Root` contains the element, its derivative, the energy and the time:

```rust
{{#include ../../../bladeworks/src/orbit.rs:root}}
```

The way back to ordinary variables uses $\mathbf{v} = 2\,U'\,\mathbf{e}_1\,\widetilde{U}/r$,
which is the formula for $U'$ solved for $\mathbf{v}$. The function `advance` contains sines
and cosines for negative energy, and hyperbolic functions for positive energy, and it is
exact:

```rust
{{#include ../../../bladeworks/src/orbit.rs:advance}}
```

The two tests for small arguments are there because of rounding errors. Close to a parabola,
$\lambda$ is almost zero, and `(cos * sin - ds) / (2.0 * lambda)` would divide a tiny
difference by a tiny number. There, the first terms of the series are more accurate.

## Disturbed motion

A formula for the undisturbed orbit is nice, but we had one already. The reason why
engineers use this transformation is that it also helps when there is no formula. Add an
acceleration $\mathbf{f}$, for example from other planets or from the thin upper atmosphere.
In the derivation, only $\mathbf{v}'$ changes. It gets an additional $r\,\mathbf{f}$, and
the energy is no longer constant. It becomes a variable with its own equation, power times
$r$:

$$
U'' = \frac{E}{2}\,U + \frac{r}{2}\,\mathbf{f}\,U\,\mathbf{e}_1, \qquad E' = r\,\mathbf{v}\cdot\mathbf{f}, \qquad t' = r
$$

Nothing is divided by $r$, not even hidden in $\mathbf{v}$, since
$r\,\mathbf{v} = 2\,U'\,\mathbf{e}_1\,\widetilde{U}$ is finite. So every ordinary integrator
can solve these equations with steps of ordinary size:

```rust
{{#include ../../../bladeworks/src/orbit.rs:disturbed}}
```

`Root` can be added and multiplied by a number, and that is all that `rk4_step` asks for.

## At work: a near miss

A comet starts at the distance 2 and passes the center at a distance of 0.001. One
revolution takes $2\pi$ units of time, and then it should be back at its starting point.
First in ordinary variables, with the method of Runge and Kutta:

```rust
{{#include ../../code/examples/ch06_near_miss.rs:comet}}
```

```text
{{#include ../../code/output/ch06_near_miss.txt:1:5}}
```

Up to 100,000 steps the result is worthless. The comet gets a wrong push at the closest
point and is thrown out of the system, a hundred times farther than it has ever been. Even a
million steps give only one digit.

Now the same method, applied to the square root:

```rust
{{#include ../../code/examples/ch06_near_miss.rs:root}}
```

```text
{{#include ../../code/output/ch06_near_miss.txt:7:11}}
```

*Ten* steps are better than a million. And one call of the exact function is enough, with
the correct period as a by-product.

Is this a fair comparison? The undisturbed problem is linear in the new variables, which is
the best case. So let a constant wind blow. Then there is no formula, and we compare with a
very fine calculation:

```rust
{{#include ../../code/examples/ch06_near_miss.rs:wind}}
```

```text
{{#include ../../code/output/ch06_near_miss.txt:13:17}}
```

A hundred steps are still enough for eight digits. In ordinary variables, ten thousand times
as many steps do not suffice for one.

Finally, the case in which ordinary variables fail entirely. Something falls straight into
the center:

```rust
{{#include ../../code/examples/ch06_near_miss.rs:collision}}
```

```text
{{#include ../../code/output/ch06_near_miss.txt:19:26}}
```

$U$ swings through zero like a pendulum. The position falls, touches the center and returns
the same way. Physically this is nonsense, since a comet does not bounce off the Sun.
Mathematically it is the only sensible continuation: the limit of ever narrower ellipses,
which all come back. For a simulation this is important. In a cluster of a million stars,
there is always a pair that comes extremely close, and the program must not stop because of
it. Such programs regularize close pairs with exactly this transformation.

**For computer science:** the lesson goes beyond planets. When a numerical method has
trouble with a problem, one can improve the method, for example with steps of variable
length. One can also ask whether the difficulty belongs to the problem at all, or only to
its description. Here it was the description. A change of variables that costs ten lines
saved a factor of 100,000 in time.

## Common confusions

**"Regularization means that one ignores the singularity."** Nothing is ignored or cut off.
The equations for $U$ are equivalent to Newton's for every $r > 0$, and at $r = 0$ they
simply continue.

**"The other clock is the whole trick."** It is half of it. With $dt = r\,ds$ alone, the
equation for $\mathbf{x}$ still contains $1/r$. One can remove it with the eccentricity
vector of Chapter 5. Then $\mathbf{x}'' = 2E\,\mathbf{x} - k\,\mathbf{e}$, which is an
oscillator, too, with a shifted center. The square root needs no such vector, and it keeps
its simple form under disturbances.

**"The sign of the root matters."** $U$ and $-U$ describe the same position. During one
revolution, $U$ becomes $-U$, and only after two it is back at the start. Rotors have the
same property (Volume 1, Chapter 8). Nothing goes wrong as long as you do not compare roots,
only positions.

**"Now we can solve the problem of three bodies."** With two centers, two square roots at
the same time are not possible in this way. Close encounters of *two* bodies are cured. A
close encounter of three is a different thing, and it can be shown that it has no such cure.

## Summary

- The square of an ellipse around its center is an ellipse around a focus.
- With $\mathbf{x} = U\,\mathbf{e}_1\,\widetilde{U}$ and the clock $dt = r\,ds$, the inverse
  square law becomes $U'' = \frac12EU$, the equation of an oscillator.
- The derivation is the same in the plane and in space. In matrix form it is the
  transformation of Kustaanheimo and Stiefel.
- The time is an integral of $U\widetilde{U}$. That integral is Kepler's equation.
- With disturbances, the equations stay free of singularities, and ordinary steps suffice
  for near misses.

## Exercises

1. Show with $\cos^2 s = \frac12(1 + \cos 2s)$ and $2\sin s\cos s = \sin 2s$ that $U^2$
   describes an ellipse with the half axes $\frac12(a^2 + b^2)$ and $ab$, and that its
   center is $\frac12(a^2 - b^2)$. Why is the origin a focus?
   *Hint:* the distance from the center to a focus is $\sqrt{A^2 - B^2}$ for half axes $A$
   and $B$.

2. What is the eccentricity of the squared ellipse, in terms of $a$ and $b$? Which $a$ and
   $b$ belong to a circle, and which to a straight fall?
   *Hint:* distance of the foci divided by the length of the ellipse.

3. In `ch06_near_miss`, the fall from distance 1 takes the time 1.1107. Derive the exact
   value from Kepler's third law.
   *Hint:* it is half of the period of an ellipse with $a = \frac12$.

4. Show that $\lVert U'\rVert^2 = \frac{k}{2} + \frac{E}{2}\,\lVert U\rVert^2$. Which
   quantity of the oscillator is $k$?
   *Hint:* $\lVert U'\rVert^2 = \frac14v^2r$, from the definition of $U'$. Then use the
   energy.

5. Let the comet in `ch06_near_miss` pass even closer, at $10^{-6}$. How do the errors of
   both methods change?
   *Hint:* for the root, look at 100 steps.

6. Replace the wind by air drag, $\mathbf{f} = -\gamma\mathbf{v}$. This force needs
   $\mathbf{v}$, which is infinite at the center. Why is the product $r\,\mathbf{f}$
   harmless?
   *Hint:* express $r\,\mathbf{v}$ by $U$ and $U'$.
