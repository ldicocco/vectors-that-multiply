# Networks That Respect Geometry

Turn a molecule, and its energy stays the same. Turn a crane, and the force on its hook turns
with it. A neural network that is to predict such quantities does not know this. It can
learn it, from many examples in many positions, and it will learn it only approximately.

The alternative is to build the network from operations that respect rotations in the first
place. Geometric algebra has a supply of them, because every one of its products has this
property. Several published networks use this. It is one way among others, and which one is
the best depends on the task. In this chapter we build a small network to understand the idea,
not to win a benchmark.

**In this chapter you will learn:**

- what invariant and equivariant mean, and how to test for them;
- why the products of the algebra are safe building blocks;
- which linear layers are allowed, and why there are so few;
- how to compute thousands of slopes at once;
- how to train a small network without any framework, and what it gains from geometry.

## The property

Let $f$ be the network. Its input is a multivector $X$, or several of them, and its output is
another one. The network is **equivariant** if it makes no difference whether one turns the
input or the output:

$$
f(R X \widetilde{R}) = R\, f(X)\, \widetilde{R}
$$

![Two ways through the diagram, with the same result.](../images/ch13-square.svg)

If the output is a number, such as an energy, there is nothing to turn, and the property reads
$f(RX\widetilde{R}) = f(X)$. Then the function is called **invariant**.

Why are the products of the algebra equivariant? Because of a cancellation that you have seen
since Volume 1, Chapter 8:

$$
(RX\widetilde{R})(RY\widetilde{R}) = RX(\widetilde{R}R)Y\widetilde{R} = R(XY)\widetilde{R}
$$

The rotors in the middle disappear. A sandwich keeps the grades, so the outer product, the
contractions and the parts of each grade have the property as well. And if two functions have
it, then so has one after the other. **Everything that you put together from these operations
is equivariant**, whatever the weights are. It does not have to be learned, and it cannot be
unlearned.

It is easy to leave this circle. `ch13_symmetry` checks nine operations, with random elements,
rotations and mirrors:

```rust
{{#include ../../code/examples/ch13_symmetry.rs:test}}
```

```text
{{#include ../../code/output/ch13_symmetry.txt}}
```

The two rows with "each coefficient" are what an ordinary network does all the time. It
multiplies coordinates with different weights, and it bends each of them with a nonlinear
function. After this, the coordinates are no longer those of a vector. They are just numbers.

The row about the volume $I$ is interesting. A product with $I$ makes a vector out of a
bivector. Rotations do not mind, because they leave $I$ alone. But a mirror changes the sign
of $I$. If you describe a molecule that differs from its mirror image, you may want this
operation. If your problem has mirror symmetry, leave it out.

## Which layers are possible

A network consists of linear layers with weights, and of something nonlinear between them.

**Linear layers.** The table suggests one weight for each *grade*. For three-dimensional space
there are four weights:

$$
X \mapsto w_0\langle X\rangle_0 + w_1\langle X\rangle_1 + w_2\langle X\rangle_2 + w_3\langle X\rangle_3
$$

Is this all? For rotations and mirrors, yes. The four grades behave differently, so nothing
of one grade can flow into another one. And within a grade, each direction can be turned into
each other one, so no direction can have a weight of its own. For rotations alone, there are
four more weights, for the products with $I$. In a projective algebra, multiplication with
$\mathbf{e}_0$ adds further ones.

This is very little. An ordinary layer from 8 numbers to 8 numbers has 64 weights. You see
here what symmetry means for learning: most of the weights that one could adjust would be
wrong, and they are simply not there. In exchange, one uses several multivectors side by
side. Each output is a sum of all inputs, with separate weights.

**Products.** Take two different sums of the inputs, and multiply them. The geometric product
contains dot products, areas and rotations at the same time, and the network can choose by its
weights which one it needs.

**Nonlinear functions.** One may not bend the coefficients. But one may bend a *number that no
rotation changes*, such as the scalar part, and scale the entire multivector with it:

```rust
{{#include ../../code/src/net.rs:layers}}
```

The network of this chapter has two such layers. Every layer sees the input and the results of
all previous layers:

```rust
{{#include ../../code/src/net.rs:equivariant}}
```

The weights come from an iterator. Each part of the network takes as many as it needs. So
nobody has to calculate how many there are, and if one wants to know it, one passes an
iterator that counts.

## Many slopes at once

To train a network, one needs the slope of the error with respect to every weight. There are
hundreds of them here, and billions in a large network. With the dual numbers from Volume 1,
one would have to evaluate the network once for each weight.

There is a second way to do it, and it reverses the direction. While the program calculates,
it writes down each step: from which earlier numbers the result was made, and how strongly it
changes with them. This record is called a *tape*. For $z = xy + x$ with $x = 3$ and $y = 4$,
it looks like this:

![The record of a small calculation. The numbers at the arrows are the slopes of each step.](../images/ch13-tape.svg)

Now walk back from the result. The slope of $z$ for itself is 1. Each number hands its slope
on to those from which it was made, multiplied by the number at the arrow. If something has
been used several times, as $x$ here, the parts add up. At the end, you have the slopes for
*all* inputs, after a single walk.

```rust
{{#include ../../../bladeworks/src/tape.rs:slopes}}
```

This is known as *reverse mode*, or in the context of networks as *backpropagation*. All
frameworks for machine learning are built around it. In this course it is one more type of
numbers. `Tracked` implements the trait `Real`, and so our engine works with it, as it
worked with dual numbers and with polynomials:

```rust
{{#include ../../../bladeworks/src/tape.rs:product}}
```

The second line saves a lot of work. Most coefficients of a multivector are zero, and a zero
that is a constant need not be recorded. A *variable* that is zero at the moment is something
else, since its slope counts. For this reason, two tracked numbers are equal only if they also
have the same place on the tape. The test compares both ways to the slopes:

```rust
{{#include ../../../bladeworks/src/tape.rs:test}}
```

Which one is better? Forward, one walk gives the slopes of all *outputs* for one input.
Backward, one walk gives the slopes of one output for all *inputs*. The training of a network
has one output, the error, and many inputs, the weights. For a camera with six unknowns and
hundreds of pixels, forward was right.

## At work: a ball in the wind tunnel

A ball hangs in a wind tunnel, turns around, and a scale measures the force of the air. The
wind pushes the ball along. If the ball turns, there is also a force to the side, named after
Heinrich Gustav Magnus. We want a formula for the force, for any wind and any spin.

The tunnel has a peculiarity. **The wind always blows in the same direction.** You can change
its speed and the spin of the ball, and nothing else:

```rust
{{#include ../../code/examples/ch13_wind_tunnel.rs:truth}}
```

The networks do not know the function `force`. They see 100 measurements. The input is a
vector, the wind, and a bivector, the spin. The output is a vector. We compare three
networks.

The first one is ordinary. It gets six coordinates and returns three:

```rust
{{#include ../../code/src/net.rs:plain}}
```

The second one is ordinary, too, but somebody has thought before. It only sees three numbers
that no rotation changes: the squares of the wind and of the spin, and how much of the wind
blows along the axis. It returns how much of three given vectors is in the force:

```rust
{{#include ../../code/src/net.rs:invariant}}
```

This is equivariant as well. One only needs to know which numbers and which vectors are
important. The third network is the one with multivectors, and it finds them itself.

All of them are trained in the same way, with 600 steps downhill:

```rust
{{#include ../../code/src/net.rs:train}}
```

```rust
{{#include ../../code/examples/ch13_wind_tunnel.rs:runs}}
```

```text
{{#include ../../code/output/ch13_wind_tunnel.txt}}
```

The third column has the errors for new measurements in the tunnel, and the last one those
for measurements in any other direction.

- The network with coordinates learns what happens in the tunnel, with an error of 8%. If the
  wind blows from elsewhere, its answers are worthless. The error is larger than the force
  itself. It has never seen a wind along $\mathbf{e}_2$, and nobody has told it that this is
  the same thing.
- The usual remedy is to show it turned copies of the measurements, new ones in every step.
  Now it works in every direction. But it has to learn much more with the same number of
  weights and steps, and its error is 21%.
- The two others have the same error in both columns. They were trained in one direction, and
  they are right in all of them. Not almost, but to the last digit that is shown.

One should be suspicious of such tables, since they depend on many settings. With other random
numbers, the errors change by a factor of up to two, but the order nearly always stays the
same. With a network three times as large and seven times as many steps, the coordinates with
turned samples reach an error of about 7%. So with enough computing time, one *can* learn the
symmetry. The network with multivectors is at about 2% then.

The price is in the column `operations`. The multivectors need twice as many of them for each
force as the coordinates, although they have fewer weights. For modern graphics cards the
difference is even larger, because they are built for large matrices, and not for a product
with a table of signs.

And the second network deserves attention. It is the smallest and the fastest, and its error
is less than twice that of the one with multivectors. For *this* problem, with two inputs, it
was easy to say which numbers matter. This is the approach of many successful models for
molecules. They use distances and angles. With many vectors and planes, and with quantities
that have to be passed from atom to atom, the list gets long, and it becomes attractive to let
products find it.

## What has been published

These are the works that made the subject known, with the tasks on which their authors tested
them:

- Johannes Brandstetter, Rianne van den Berg, Max Welling and Jayesh K. Gupta, *Clifford
  Neural Layers for PDE Modeling* (2023). The layers treat a flow or an electromagnetic field
  as a field of multivectors. They were tested on fluids, weather and Maxwell's equations.
- David Ruhe, Johannes Brandstetter and Patrick Forré, *Clifford Group Equivariant Neural
  Networks* (2023). Networks for any dimension and any metric, made of the operations of this
  chapter. The tests are a system of charged particles, a problem of particle physics with the
  symmetry of *spacetime*, and a geometric problem in five dimensions.
- Johann Brehmer, Pim de Haan, Sönke Behrends and Taco Cohen, *Geometric Algebra Transformer*
  (2023). A transformer whose tokens are multivectors of the projective algebra. So it can
  handle points, planes and motions, and shifts as well as rotations. It was tested on
  attracting bodies, on the flow in arteries, and on the motion planning of robots.

The authors report good results on these tasks. There is a competing family of networks, which
uses *spherical harmonics*. These functions go beyond vectors and planes, to finer patterns
on a sphere, and in chemistry they are widespread. And there are recent large models that give
up symmetry, and rely on turned samples and a lot of data. The question is open, and it is a
question of experiments, not of principles.

## When symmetry is wrong

The fixed vector in the table was not allowed. But the world contains fixed vectors. Gravity
points *down*. A network that is equivariant cannot learn that things fall in one direction,
because it believes that all directions are equal.

The remedy is simple. Give gravity to the network as an *input*, one more vector. If one turns
everything, including gravity, the physics is the same again. So the rule is that everything
that distinguishes a direction must be mentioned: gravity, the camera, the grain of the wood.
What you forget, the network cannot find out. This makes errors in the model visible that an
ordinary network would silently learn.

## Common confusions

**"An equivariant network gives better results."** It needs less data to learn something that
has the symmetry. With endless data, the advantage gets small.

**"Invariant is better than equivariant."** An invariant network cannot say where a force
points. If the output has a direction, equivariance is what you need.

**"The network has learned the symmetry."** It has it before the first step of the training, with
random weights. This is how you should test it.

**"One could use the inverse of a multivector as a nonlinear function."** It has the property,
but it becomes infinite for elements such as $1 + \mathbf{e}_1$. Scaling is safer.

## Summary

- A function is equivariant if turning the input turns the output. The products of geometric
  algebra have this property, and so does everything that is made of them.
- Linear layers have one weight for each grade. Nonlinear functions may only bend numbers that
  no rotation changes.
- Reverse mode writes a tape of all steps and walks back. One walk gives the slopes for all
  weights.
- In the example, networks with built-in symmetry learned from one direction what is true in
  all. The ordinary network needed turned samples, more weights and more steps.
- Numbers such as lengths and angles are an alternative, if one knows which ones matter.
- What breaks the symmetry has to be an input.

## Exercises

1. Give the network with multivectors an additional weight for the product with $I$ in each
   sum. Does it become better or worse in the wind tunnel? *Hint:* the force on the ball has
   mirror symmetry.

2. Let gravity act on the ball, without telling the networks. What happens in both columns?
   Then add it as an input. *Hint:* in the test data, gravity must not be turned.

3. How do the errors change with 20 measurements, and with 1,000? *Hint:* change the number in
   the function `main`. Which network profits most from more data?

4. Write a network for the energy of three bodies, with their mutual distances as input.
   Compute the forces as the slopes of the energy for the *positions*. *Hint:* the positions
   go onto the tape. Why do these forces conserve energy?

5. The tape grows with every step of the calculation. How much memory does a network with a
   billion operations need? *Hint:* `size_of::<Step>()`. Which steps could one forget, and
   compute once more on the way back?

6. Show that for rotations *alone*, grades 1 and 2 may be mixed. *Hint:* the dual of a
   rotated bivector is the rotated dual.
