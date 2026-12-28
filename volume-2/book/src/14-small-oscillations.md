# Small Oscillations

A bridge in the wind, a carbon dioxide molecule in infrared light, a building in an
earthquake: each is a complicated system near a position of rest, disturbed a little. Near
rest, every smooth potential looks like a parabola, and all these systems obey the same
equations.

Their motion is a superposition of a few simple patterns, the *normal modes*, in which all
parts swing with one frequency. Finding them is a problem of linear algebra. Geometric
algebra plays a supporting role here, and the chapter is in this volume because mechanics is
not complete without it.

**In this chapter you will learn:**

- how to approximate a system near a position of rest;
- what normal modes are, and why they are independent of each other;
- how to find them by turning in coordinate planes;
- how energy wanders between coupled systems;
- how to compute the frequencies with which a molecule vibrates.

## Near a position of rest

A system with the coordinates $q_1, \ldots, q_n$ is at rest where the potential energy $V$
has no slope. We count the coordinates from there. The first terms of the series of $V$ that
matter are the quadratic ones:

$$
V \approx \tfrac12\sum_{i,j} K_{ij}\,q_i\,q_j, \qquad K_{ij} = \frac{\partial^2V}{\partial q_i\,\partial q_j}
$$

The numbers $K_{ij}$ form a symmetric matrix, the **stiffness**. The diagonal says how
strongly each coordinate is pulled back to its place, and the other entries say how the
coordinates are coupled. If the kinetic energy is $\frac12\sum m_i\dot q_i^2$, the
Euler–Lagrange equation gives

$$
m_i\,\ddot q_i = -\sum_j K_{ij}\,q_j
$$

This is a system of linear equations. The approximation is good for small deviations, and it
says nothing about large ones.

## Modes

We look for a motion in which all coordinates swing in step, with the same frequency:

$$
q_i(t) = u_i\cos\omega t
$$

Inserted into the equation, the cosine cancels, and a condition for the numbers $u_i$ is
left: $\sum K_{ij}u_j = \omega^2m_iu_i$. If all masses were equal, this would say that the
stiffness, as a linear map, stretches the direction $u$ by the factor $m\omega^2$. This is
the question of the principal axes from Volume 1, Chapter 15.

Different masses are no obstacle. We measure each coordinate in its own unit,
$x_i = \sqrt{m_i}\,q_i$. Then the kinetic energy is $\frac12\sum\dot x_i^2$, half of the
squared length of a velocity in a space with $n$ dimensions, and the stiffness becomes

$$
S_{ij} = \frac{K_{ij}}{\sqrt{m_i\,m_j}}
$$

A symmetric map has $n$ perpendicular axes on which it only stretches. Each axis is a **mode**,
and the factor of the stretch is $\omega^2$. In these directions the system falls apart into
$n$ oscillators that know nothing of each other. *Every* small motion of the system is a sum
of modes, each with its own amplitude and phase.

The geometry is the whole point here. The state of a molecule with a hundred atoms is one
vector in a space with 300 dimensions. The potential is a parabolic valley in this space.
Rotate the axes until they coincide with the axes of the valley, and the problem is solved.

## Finding modes by turning

How does one find the axes? In Volume 1, Chapter 15 we used the method that Jacobi published
in 1846. An entry $S_{pq}$ couples the coordinates $p$ and $q$. We rotate the axes in the
plane of these two coordinates, by the angle that makes the entry zero. This disturbs other
entries, but altogether the couplings get smaller. Do this for all pairs, again and again,
until nothing is left:

```rust
{{#include ../../../bladeworks/src/modes.rs:turn}}
```

Each step is a rotation in one coordinate plane of a space with many dimensions. With
rotors, we would write $R = R_kR_{k-1}\cdots R_1$, and the product of all of them would
carry the coordinate axes to the modes. This is a good picture. But for a program, it would
be a bad idea. The algebra of a space with $n$ dimensions has $2^n$ components, and the
rotation of a hundred atoms does not fit into any computer in this form. The matrix has
$n^2$ entries.

The function for a mechanical system takes the potential as a function of the coordinates
and leaves the second derivatives to nested dual numbers:

```rust
{{#include ../../../bladeworks/src/modes.rs:modes}}
```

If a `square` is *negative*, the position is no position of rest that lasts. The solution is
then an exponential instead of a cosine, and the system falls away from it, like a pencil on
its tip.

## Two pendulums and a spring

Two equal pendulums hang side by side, joined by a weak spring:

```rust
{{#include ../../code/examples/ch14_coupled.rs:potential}}
```

There are two modes, and one can guess them. Either both swing together, and the spring is
never stretched. Or they swing against each other, and the spring helps to pull them back,
so that the frequency is a little higher:

```text
{{#include ../../code/output/ch14_coupled.txt:1:2}}
```

Now pull only the first pendulum aside, and let go. This start is neither of the two modes.
It is half the sum of both. In the beginning, the two modes add up for the first pendulum
and cancel for the second. But their frequencies differ, and after some time it is the other
way round. The first pendulum stands still, and the second one swings:

![The first pendulum passes its swing to the second one and gets it back, again and again.](../images/ch14-beats.svg)

```text
{{#include ../../code/output/ch14_coupled.txt:4:11}}
```

Such **beats** occur wherever two systems with nearly equal frequencies are weakly coupled:
in two strings of a piano, in two electric circuits, in two molecules that exchange energy.
The weaker the coupling, the longer an exchange takes. But it is always complete, if the two
systems are equal.

## Motions with the frequency zero

A free molecule can move through space without any force that pulls it back. It can turn as
well. Neither changes the potential energy, so these motions belong to $\omega^2 = 0$.

For a body in space, there are six of them: three translations and three rotations. In the
language of Chapter 8, they are the six components of a screw. A molecule whose atoms lie on
a line has only five, since turning around the line moves nothing. All others are
vibrations. A molecule with $N$ atoms has $3N$ coordinates, and therefore $3N - 6$
vibrations, or $3N - 5$ if it is straight.

For a program, this is a welcome test. Count the zeros. If one of them is missing, the
potential depends on the position in space or on the direction, and there is a mistake in
it.

## At work: molecules in infrared light

Molecules vibrate, and light of the same frequency can make them vibrate more. That is how
greenhouse gases absorb the infrared light of the Earth. The frequencies are measured with
high precision, in the unit of *waves per centimeter*: how many wavelengths of the light fit
into a centimeter.

**Carbon dioxide** is straight, O–C–O. We consider only motions along the line, three
coordinates. The model consists of two equal springs:

```rust
{{#include ../../code/examples/ch14_molecule.rs:dioxide}}
```

The stiffness is unknown. One measured frequency is needed to find it, and then the other
one is a prediction:

```rust
{{#include ../../code/examples/ch14_molecule.rs:line}}
```

```text
{{#include ../../code/output/ch14_molecule.txt:1:4}}
```

The first line is the translation. In the second line, both oxygen atoms move outward while
the carbon atom stands still. This is the frequency that we put in. In the third line, the
carbon atom moves against both oxygen atoms. The prediction is 2552, and the measured value
is 2349, so the model is 9% off. (The measured values here are from the tables of
Shimanouchi, 1972.)

Infrared light does not excite the vibration in the second line, because the charges move
symmetrically. Its frequency is measured with scattered light. Carbon dioxide absorbs with
the third pattern, and with a bending that our model on a line leaves out.

For two springs this is not bad, and still it is an error that no better calculation will
remove, because it lies in the model. When one bond gets longer, the electrons rearrange,
and the other bond becomes a little stiffer or softer. The two springs know of each other. A
third term in the potential, proportional to the product of both stretches, repairs it.

**Water** is bent, with an angle of 104.5 degrees. We describe the three atoms in their
plane by six coordinates. There are two equal springs for the bonds, and one more for the
angle:

```rust
{{#include ../../code/examples/ch14_molecule.rs:water}}
```

With 776 and 69 newtons per meter, two values from the textbooks of spectroscopy, the
program finds:

```text
{{#include ../../code/output/ch14_molecule.txt:6:12}}
```

Three zeros, as expected in a plane: two translations and one rotation. (Rounding leaves no
exact zeros, and any mixture of the three is as good as any other. So the program does not
print their shapes.) And three vibrations. The measured frequencies are 1595, 3657 and 3756.
Two numbers in the model reproduce three measured ones up to about one percent.

![The three vibrations of the water molecule: bending, symmetric stretching and asymmetric stretching.](../images/ch14-water.svg)

The arrows in the figure are the numbers of the table, with those of the oxygen atom
enlarged. In the first pattern, the angle opens and closes. In the second one, both bonds
stretch at the same time, and in the third one, they take turns.

**For computer science:** the same few lines are behind the design of buildings that must
survive earthquakes, behind the vibrations of phone cases, and behind *principal component
analysis*, where the symmetric matrix describes the scatter of data. There the "stiffest"
directions are the ones in which the data vary most. For large matrices, one does not use
Jacobi's method. It needs on the order of $n^3$ operations per sweep, and there are faster
ways. For small ones it is hard to beat, because it is short and very accurate.

## Common confusions

**"In a mode, all parts have the same amplitude."** They have the same *frequency*. The
amplitudes are given by the shape, and some parts may stand still.

**"A system swings with one of its frequencies."** Only if it is started in one of its
modes. In general it swings with all of them at once, and the motion need not even be
periodic.

**"Beats need two different pendulums."** The two pendulums are the same. The two *modes*
have different frequencies.

**"Small oscillations are only an approximation, so the frequencies are wrong."** They
become exact when the amplitude goes to zero. For real amplitudes, the frequency changes a
little. Musicians know this: a plucked string is slightly sharp at first.

## Summary

- Near rest, a system is described by its masses and by the stiffness, the second
  derivatives of the potential energy.
- In coordinates that are scaled with the roots of the masses, the modes are the
  perpendicular axes of a symmetric map, and the factors are $\omega^2$.
- Jacobi's method finds them by rotations in coordinate planes.
- Two modes with nearly equal frequencies give beats.
- Motions of the system as a whole have the frequency zero. Counting them tests a model.

## Exercises

1. Derive the two frequencies of the coupled pendulums by hand.
   *Hint:* for small angles $K = \begin{pmatrix} g + k & -k \\ -k & g + k \end{pmatrix}$,
   with length and mass 1. Try $(1, 1)$ and $(1, -1)$.

2. For the model of carbon dioxide, show that $\omega_1^2 = k/m$ and
   $\omega_2^2 = \frac km\left(1 + \frac{2m}{M}\right)$ with the masses $m$ of oxygen and
   $M$ of carbon.
   *Hint:* use the shapes from the program. The center of mass must stand still.

3. How does the time for one exchange of energy between the pendulums change if the spring
   is four times as weak?
   *Hint:* $\pi$ divided by the difference of the frequencies.

4. Replace hydrogen by deuterium, with the mass 2.014, in the water molecule. Which
   frequencies do you predict? The measured ones are 1178, 2671 and 2788.
   *Hint:* the stiffnesses belong to the electrons and do not change.

5. Find the modes of the double pendulum of Chapter 9 near its lowest position. The kinetic
   energy is not of the form $\frac12\sum m_i\dot q_i^2$. What helps?
   *Hint:* use the positions of the lower ends as coordinates. For small angles, $x_1 = a$
   and $x_2 = a + b$.

6. Use `principal_directions` on the matrix of a book's spread of mass (Chapter 7). Compare
   with `Inertia::of_points`.
   *Hint:* eight points at the corners are enough for a first try.
