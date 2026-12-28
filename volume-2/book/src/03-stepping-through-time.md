# Stepping Through Time

An equation of motion says how a state changes at this instant. A computer needs to know
what the state will be a hundredth of a second later. The gap between the two is bridged by
an *integrator*, and a surprising amount of what a simulation gets right or wrong is decided
there, not in the physics.

The obvious method multiplies the rate by the time step and adds the result. It turns the
orbit of a planet into a spiral. A better method follows the orbit to ten digits, but it
loses energy, so slowly that you notice only after a week of computing. A third one is less
accurate at every single step, and yet its planet is still in orbit after a billion of them.
This chapter builds all three.

**In this chapter you will learn:**

- how to turn an equation of motion into a program that works for any kind of state;
- what the order of a method is, and how to measure it;
- where rounding errors take over;
- why the energy is the best alarm signal of a simulation;
- how to step a rotor without leaving the rotors.

## Euler's method, and why it fails

Almost every equation of this volume has the form

$$
\dot y = f(y)
$$

The state $y$ may be a number, a vector, a pair of position and velocity, or a rotor
together with an angular momentum. The function $f$ gives its rate. If the rate stayed the
same during a short time $h$, the state would change by $h\,f(y)$. Leonhard Euler's method
pretends that this is so:

$$
y \to y + h\,f(y)
$$

In Rust the method should not care what a state is. It needs three abilities: a state can be
copied, two of them can be added, and one can be multiplied by a number. That is what the
bounds say:

```rust
{{#include ../../../bladeworks/src/mechanics.rs:euler}}
```

`Vector2`, `Vector3`, `Even3` and `f64` have these abilities already. For a particle we need
a position *and* a velocity, and the library has a small type for the pair:

```rust
{{#include ../../../bladeworks/src/mechanics.rs:motion}}
```

A pair of things that can be added can be added itself. So `Motion<Vector2>` is a state, and
`Motion<f64>` is one, too. The rate of a motion is again a pair: the change of the position
is the velocity, and the change of the velocity is the acceleration. For a planet, in units
in which the Sun's attraction has the strength 1:

```rust
{{#include ../../code/examples/ch03_order.rs:problem}}
```

Now the bad news. Take the simplest motion, a weight on a spring with the frequency 1. In
the plane of position and velocity its state turns on a circle,
$\dot{\mathbf{x}} = -\mathbf{x}I$, clockwise. Euler's method does not turn. It goes straight
on along the tangent, and every point of a tangent lies outside of the circle. By
Pythagoras, the distance from the center grows by the factor $\sqrt{1 + h^2}$ in every step.
This is a tiny amount, but it is always in the same direction. After $n$ steps the factor is
$(1 + h^2)^{n/2}$, and it grows without limit, however small $h$ is. The planet has the same
fate:

![With 150 steps per revolution, Euler's method sends a planet outward on a spiral, while the leapfrog method keeps it on its circle.](../images/ch03-spiral.svg)

This single calculation justifies the rest of the chapter. Chapter 15 will read it once
more, as a statement about areas.

## Looking ahead: midpoint and Runge–Kutta

Euler's error comes from using the rate at the *beginning* of the step for the whole step.
The rate in the middle would be fairer, since what is too small in the first half is too
large in the second. We do not know the state in the middle, but we can estimate it with
half a step of Euler's method:

```rust
{{#include ../../../bladeworks/src/mechanics.rs:midpoint}}
```

It costs two evaluations of the rate instead of one, and it is worth it. Around 1900, Carl
Runge and Wilhelm Kutta took the idea further. Their classical method evaluates the rate
four times, once at the start, twice in the middle and once at the end, and mixes the four
with the weights 1, 2, 2, 1:

```rust
{{#include ../../../bladeworks/src/mechanics.rs:rk4}}
```

Why these weights? If $f$ depends on the time only, the method becomes Simpson's rule for
integrals, which you may know from school: end points with the weight 1, the middle with 4.
That the same weights work when the rate depends on the state requires a longer calculation,
which we skip. We will measure it instead.

## The order of a method

Let a planet go around a circle once. Then it should be where it started, and the distance
from there is the error:

```rust
{{#include ../../code/examples/ch03_order.rs:error}}
```

```rust
{{#include ../../code/examples/ch03_order.rs:table}}
```

```text
{{#include ../../code/output/ch03_order.txt:1:5}}
```

The last column says what twice as many steps are good for. With Euler's method, half the
step gives half the error. For the midpoint method it is a quarter, and for Runge–Kutta a
sixteenth. The error is proportional to $h$, $h^2$ and $h^4$, and the exponent is called the **order**
of the method.

The order matters more than any trick to make a program faster. To gain three more digits,
Euler's method needs a thousand times as many steps, a method of order 2 about 32 times, and
one of order 4 about 6 times.

> [!TIP]
> Measure the order of every integrator that you write or use. If a method of order 4 gives
> you a ratio of 2, then there is a mistake, and usually it is a force that is evaluated at
> the wrong time. No other test is so cheap and finds so much.

### Where it ends

Can one make the step smaller and smaller?

```text
{{#include ../../code/output/ch03_order.txt:7:11}}
```

No. From 10,000 steps on, the error stays at $3 \cdot 10^{-14}$. An `f64` has about 16
digits, every addition loses a little in the last one, and these *rounding errors* add up.
More steps mean more of them. Two errors work against each other: the error of the method
becomes smaller with smaller steps, and the rounding error grows. For Runge–Kutta and an
orbit, about ten thousand steps per revolution are as good as it gets.

A related trap is the clock. A program that adds `dt` to a variable `t` in every step
collects rounding errors in the time:

```rust
{{#include ../../code/examples/ch03_order.rs:time}}
```

```text
{{#include ../../code/output/ch03_order.txt:13:14}}
```

The number 0.1 has no exact representation in binary, and ten million small errors are
visible in the fourth decimal. Count the steps with an integer, and calculate
`t = f64::from(step) * dt` when you need it. All examples of this book do.

## Kick, drift, kick

For forces that depend only on the position, there is a completely different idea. Do not
change position and velocity at the same time. Alternate:

- a **kick** changes the velocity, while the position stands still;
- a **drift** changes the position, while the velocity stays as it is.

Half a kick, a drift and half a kick are one step of the **leapfrog** method:

```rust
{{#include ../../../bladeworks/src/mechanics.rs:kick}}
```

In the table above it has the ratio 4, so its order is 2, like the midpoint method. The
second half kick of a step happens at the same place as the first half kick of the next one.
So a careful program computes the force only once per step. (Ours computes it twice, because
that is easier to read.)

The method is old. Astronomers used it in the 19th century, and in molecular simulations it
is known as the method of Verlet. Its order is nothing to boast about. Its virtue shows in
the long run.

## A thousand years

How do you notice that a simulation goes wrong if you do not know the correct result? You
look at something that must not change. For a planet this is the energy:

```rust
{{#include ../../code/examples/ch03_long_run.rs:energy}}
```

The next example follows a planet on a slightly elongated orbit for a thousand years. To be
fair, each method may calculate the force 400 times per year. Runge–Kutta uses four
evaluations for one step, so it has to be content with 100 steps:

```rust
{{#include ../../code/examples/ch03_long_run.rs:run}}
```

```text
{{#include ../../code/output/ch03_long_run.txt}}
```

Read the table line by line. Euler's method has lost the planet before the tenth year. The
midpoint method is good for a few years. Runge–Kutta begins with an error that is a hundred
times smaller than that of leapfrog. But it grows steadily: ten times as many years, ten
times the error. This is a **drift**. After about a hundred years, the leapfrog method has
caught up, and after a thousand it is ahead by a factor of ten.

And the last line does not grow at all. The energy of the leapfrog planet oscillates a
little during each orbit, and after each orbit it is back where it was. There is no term in
the program that takes care of this. We only alternated kicks and drifts.

That is a mystery, and it will accompany us for a while. Chapter 15 finds the property that
is behind it, and Chapter 17 explains why it helps. For now, take the measurement as a fact,
together with its conditions: the force depends on the position only, and all steps have the
same length.

> [!WARNING]
> A constant energy does not prove that the *positions* are right. The leapfrog planet runs
> on an orbit of nearly the correct shape, but a little too fast or too slowly, and after a
> thousand years it may be on the other side of the Sun. The energy is an alarm signal: if
> it changes, something is wrong. If it does not, you know less than you would like.

## Stepping rotors

The equation $\dot R = -\frac12 R\,\Omega_B$ from Chapter 2 has the form $\dot y = f(y)$ as
well, and `Even3` can be added and scaled. So `rk4_step` accepts it. But the sum of a rotor
and a small change is not a rotor. Its length is no longer 1, and then
$R\,\mathbf{x}\,\widetilde{R}$ rotates *and* stretches. There are two ways out.

**Add and normalize.** Treat the rotor as four numbers, and divide by the length from time
to time. This works, and many programs do it.

**Turn.** If the rate were constant, the exact solution would be a product. So make each
step a product:

$$
R \to R\,e^{-\Omega_B h/2}
$$

with the rate in the middle of the step. The product of two rotors is a rotor, whatever $h$
is. The method cannot leave the rotors even if you try. The example compares both for a rate
that changes its plane:

```rust
{{#include ../../code/examples/ch03_order.rs:rotors}}
```

```text
{{#include ../../code/output/ch03_order.txt:16:19}}
```

In the first version, the length grows by 17% with 50 steps. This is Euler's spiral again,
in four dimensions. Even after normalizing, the error is 40 times as large as with the
second version, for the same number of evaluations of the rate.

The second version is our first **geometric integrator**: a method that is built in such a
way that the result has a property of the exact solution, for every step size. The leapfrog
method is another one. There the property is less obvious.

## Choosing a method

| Situation | Method |
|---|---|
| a short run, high accuracy, any forces | Runge–Kutta 4 |
| a long run, forces from a potential | leapfrog, or its relatives in Chapter 17 |
| friction, driving forces | Runge–Kutta, with smaller steps where needed |
| an attitude | products of rotors |

Appendix B has a longer list, with the properties of each method and a test case that can be
solved by hand.

There are methods that choose the size of each step themselves. They take small steps where
the force changes quickly and large ones elsewhere, and for a comet this saves a lot of
work. They are the standard for accurate short runs. For long runs there is a price, because
leapfrog with changing steps loses its virtue. Chapter 17 comes back to this, and Chapter 6
offers a better way for comets.

## At work: a simulation that can be trusted

**Physics.** Before you believe a simulation, run through this list. It takes ten minutes,
and it has saved many a publication.

1. Halve the step. Does the result change by as much as the order promises?
2. Print the conserved quantities: energy, momentum, angular momentum. Do they drift?
3. Simulate a case that you can solve by hand, for example a circular orbit.
4. Run the simulation backward from the final state with $-h$. Leapfrog returns to its
   starting point almost exactly. Euler's method does not.

**Computer science.** Two runs of the same program should give the same numbers, to the last
digit. Rust helps: an addition of two `f64` gives the same result on every processor, and
the compiler does not reorder additions behind your back. The basic operations and `sqrt`
are exactly rounded. The functions `sin`, `cos` and `exp` are not, and may differ in the
last digit from one system to another. That is why our examples print few digits, and why
their results can be compared automatically with stored ones. A result that depends on the
order in which threads finish cannot be tested in this way.

## Common confusions

**"Higher order is always better."** Only if the step is small enough. For large steps, a
method of high order can be worse than a simple one, and if the force has jumps, for example
at a wall, the order is lost altogether.

**"With tiny steps, Euler's method is good enough."** Look at the table: for an error of
$10^{-6}$ it would need hundreds of millions of steps per revolution. Runge–Kutta needs
about 130.

**"I normalize the rotor in every step, so my attitude is right."** Normalizing repairs the
length and nothing else. An error in the direction of the turn remains, and the length can
no longer warn you.

**"The energy is constant, so leapfrog conserves the energy."** It does not. The error stays *bounded*.
If the step is too large, the bound is useless, and beyond a certain size the method
explodes.

## Summary

- An integrator advances $\dot y = f(y)$ by small steps. Written with trait bounds, it works
  for every state that can be added and scaled.
- The error of a method of order $n$ falls like $h^n$, until rounding errors take over.
  Measure the order.
- Euler's method has order 1 and adds energy. The midpoint method has order 2, and
  Runge–Kutta 4 has order 4 and a slow drift.
- Leapfrog alternates kicks and drifts. It has order 2, and its error in the energy stays
  bounded.
- Rotors are advanced by multiplying with rotors. Their length then stays 1 by itself.
- Conserved quantities are the alarm signal of a simulation.

## Exercises

1. Do two steps of Euler's method for $\dot y = y$, $y(0) = 1$, with $h = 0.5$. Then do one
   step of the midpoint method with $h = 1$, which needs the same number of evaluations.
   Compare both with $e = 2.718$.
   *Hint:* $1.5^2$, and $1 + 1.5$.

2. Show that one Runge–Kutta step for $\dot y = y$ gives
   $1 + h + \frac{h^2}{2} + \frac{h^3}{6} + \frac{h^4}{24}$. Why does this suggest that the
   order is 4?
   *Hint:* what is the series of $e^h$?

3. Run leapfrog in `ch03_long_run` with only 20 steps per year, and then with 10. What
   happens to the energy?
   *Hint:* the limit for an oscillator is $h\omega = 2$, about three steps per period. Near
   the Sun, the planet needs more.

4. Take the final state of a leapfrog run over ten years, and run it with `-dt` for ten
   years. How close do you come to the start? Repeat it with Runge–Kutta.
   *Hint:* exchange the order of the operations in a leapfrog step in your mind, and reverse
   the time.

5. Kepler's second law says that $\mathbf{x} \wedge \mathbf{v}$ is constant. Show by hand
   that every kick and every drift keeps it exactly constant if the force points to the
   center.
   *Hint:* a kick adds a multiple of $\mathbf{x}$ to $\mathbf{v}$.

6. Write `Many<Vector2, 2>` as the state of two planets that attract each other, and use it
   in `Motion`. Which law tells you whether your force is right?
   *Hint:* look for `Many` in `mechanics.rs`. The sum of the momenta must not change.
