# Symmetry, Energy and Momentum

Sunlight warms your hand, so light carries energy. It also pushes, if only a little, so it
carries momentum. Where are they while the light is on its way? Two charges pull at each
other across empty space. Who hands over the momentum?

Emmy Noether's theorem of 1918 answers such questions. In Volume 2, a symmetry of the action
gave a number that stays constant. For a field, it gives more: a density and a flow, at
every place. What disappears here arrives next door. This chapter proves the theorem for
fields, finds the energy and the momentum of the electromagnetic field in one sandwich, and
then checks the books of a simulated flash of light.

**In this chapter you will learn:**

- Noether's theorem for fields: every symmetry gives a conserved flow;
- energy and momentum as a linear map from directions to flows;
- how the map of the electromagnetic field follows from a shift, in one sandwich;
- how to calculate a force without looking at the bodies;
- how angular momentum and spin enter;
- how charge conservation follows from a rotation inside the wave function.

## From numbers to flows

Suppose somebody claims that the amount of water in the world is constant. If a lake in
Bavaria disappears and at the same moment one appears in Peru, the claim is still true. But
this is not what we mean by conservation. Water has to *flow* from one place to the other.
And in Chapter 8 "at the same moment" lost its meaning for distant places. So in a theory
that respects relativity, only the local version makes sense.

We have it since Chapter 11: a vector $j$ in spacetime, whose time part is the density and
whose space part is the flow, with

$$
\nabla\cdot j = 0
$$

Integrate this over a region of space during some time. By Chapter 2, the integral is one
over the boundary of a box in spacetime:

![A box in spacetime. What is inside later came from below or through the walls.](../images/ch17-box.svg)

The bottom is what was in the region at the beginning, the top is what is there at the end,
and the walls are what has crossed the boundary in the meantime. All together is zero.

## Noether's theorem for fields

A small change of the field, $\delta u = \varepsilon k$, is a **symmetry** if it changes the
density only by a derivative, $\delta\mathcal{L} = \varepsilon\,\nabla\cdot K$. (By Chapter
16, this does not influence the equation of motion.) On the other hand, for *every* small
change we have

$$
\frac{\delta\mathcal{L}}{\varepsilon} = k\,\frac{\partial\mathcal{L}}{\partial u} + (\nabla k)\cdot\Pi, \qquad \Pi = \frac{\partial\mathcal{L}}{\partial(\nabla u)}
$$

For an actual motion, the Euler–Lagrange equation says
$\frac{\partial\mathcal{L}}{\partial u} = \nabla\cdot\Pi$. Then the right side is
$\nabla\cdot(k\,\Pi)$. The two expressions must be equal:

$$
\nabla\cdot(k\,\Pi - K) = 0
$$

> [!IMPORTANT]
> **Noether's theorem for fields.** If $\delta u = \varepsilon k$ changes the density by
> $\varepsilon\,\nabla\cdot K$, then the flow $j = k\,\Pi - K$ is conserved for every actual
> motion.

It is the same proof as in Volume 2, Chapter 12, with $\nabla\cdot$ in place of $d/dt$.

## Shifts

The laws are the same here and there, today and tomorrow. Shift the whole field by a small
vector $\varepsilon a$ of spacetime. The field changes by $k = a\cdot\nabla u$, and the
density by $a\cdot\nabla\mathcal{L} = \nabla\cdot(a\mathcal{L})$. The conserved flow is

$$
T(a) = (a\cdot\nabla u)\,\Pi - a\,\mathcal{L}
$$

It depends on $a$, and it does so linearly. So we have found a *linear map* that takes a
vector and gives a vector, in the sense of Volume 1, Chapter 15. The input $a$ asks a
question, and the output is a flow: $T(\gamma_0)$ is the flow of energy, and $T(\gamma_1)$
the flow of the momentum component that belongs to $\gamma_1$. Index notation calls this the
energy–momentum tensor and writes it with two indices, one for the question and one for the
answer.

For the string of Chapter 16, $\Pi = \nabla u$. The question about energy gives the density
$\dot u^2 - \frac12(\dot u^2 - u'^2) = \frac12(\dot u^2 + u'^2)$, kinetic plus potential
energy, and the flow $-\dot u\,u'$. If you hold one end of a rope and move it up while it
slopes downward, you push energy into it.

## The electromagnetic field

For the field $F = \nabla\wedge A$ without charges, there is a small obstacle. If one simply
shifts the potential, by $(a\cdot\nabla)A$, one gets a flow that is conserved, but it
depends on the choice of the potential. This cannot be the energy, since no experiment can
tell which potential we have chosen. Books repair the result afterward with an additional
term.

It is easier to repair the question. We are allowed to add a gradient to $A$ at any time,
since it changes nothing. So let us shift and add the gradient of $-a\cdot A$. By the rule
for the contraction of an outer product, this is

$$
(a\cdot\nabla)A - \nabla(a\cdot A) = a\cdot(\nabla\wedge A) = a\cdot F
$$

This is a remarkable form of a shift. The potential changes by the *field*. It does not
depend on the potential at all, and the change of $F$ is still $(a\cdot\nabla)F$, as it
should be. In Chapter 16, we dropped the boundary term when we varied the potential by $h$.
It was $\nabla\cdot(h\cdot F)$, so $h\cdot F$ is what $k\,\Pi$ is for a field of numbers.
With $h = a\cdot F$, Noether's theorem gives

$$
T(a) = (a\cdot F)\cdot F - \tfrac12\,a\,\langle F^2\rangle = \tfrac12\,F\,a\,\widetilde F
$$

The second step is algebra (Exercise 2). We know the result. In Chapter 11 we guessed it, by
comparing with the energy density and the flow of Chapter 5. Now we see where it comes from:
it is the answer to the question what is conserved if the laws do not change with place and
time.

The map has two properties that can be read off from the sandwich. It is symmetric,
$b\cdot T(a) = a\cdot T(b)$, because factors may be moved around in a circle inside
$\langle bFa\widetilde F\rangle$. So the density of momentum is the flow of energy. And
$T(a)$ has the square $\frac14 a^2\,\lvert F^2\rvert^2$, so for light, where $F^2 = 0$,
every flow is a light ray.

If there are charges, the flow is not conserved. From $\nabla F = J$ follows

$$
\nabla\cdot T(a) = -a\cdot(F\cdot J)
$$

$F\cdot J$ is the force per volume, by Chapter 12. What the field loses, the charges get. So
energy and momentum of both *together* are conserved.

## A force without bodies

What does the momentum flow look like in a field at rest? Take an electric field and a small
area with the unit normal $\mathbf{n}$. The momentum that crosses it per time is

$$
-\tfrac12\,\mathbf{E}\,\mathbf{n}\,\mathbf{E}
$$

which is $-T$ of the vector across the area, written in the algebra of space. This is a
sandwich of a vector between two others. It is $\mathbf{n}$, turned by 180° around the
direction of the field, times $-\frac12\mathbf{E}^2$. If $\mathbf{n}$ is *along* the field,
the turn does not change it, and the momentum is directed backward: the two sides pull at
each other. If $\mathbf{n}$ is *across* the field, it is reversed, and the two sides push.
So field lines behave like rubber bands. They pull lengthwise, and they push each other
apart sideways, with the same strength $\frac12\mathbf{E}^2$. Faraday thought in this
picture, long before there was a formula.

![Unlike charges are pulled together by the lines between them, and like charges are pushed apart.](../images/ch17-tension.svg)

It is more than a picture. All the momentum that the right charge receives has to go through
the plane in the middle. So we can calculate the force on the charge without looking at it,
only from the field on the plane. The program uses the map in spacetime:

```rust
{{#include ../../code/examples/ch17_force.rs:flow}}
```

It adds up what crosses the plane, and also what enters balls of different sizes:

```rust
{{#include ../../code/examples/ch17_force.rs:charges}}
```

```text
{{#include ../../code/output/ch17_force.txt}}
```

The first line is the law of Coulomb, $q_1q_2/4\pi r^2$. All surfaces around the charge give
the same, because no momentum gets lost in empty space. A ball around both charges receives
nothing, which is Newton's third law. And an empty ball receives nothing either, although
momentum is flowing through it all the time.

So this is the answer to the question at the beginning. The two charges do not pull at each
other across the distance. Each of them pulls at the field in its surroundings, and the
field passes it on from place to place. If one of them is moved, the other one learns it
later, at the speed of light. In the meantime, the momentum is in the field.

## Rotations

The laws are also the same in all directions. A small rotation in the plane $B$ is a shift
that depends on the place, $a = x\cdot B$. For a symmetric map, the flow $T(x\cdot B)$ is
conserved (Exercise 4). For every plane, there is one conserved flow: the angular momentum.
Since $B$ is a bivector of spacetime, there are six. Three belong to rotations of space, and
three to boosts, and the latter say that the center of energy moves in a straight line.

For the electron there is something new. If one rotates its field, one has to do two things:
carry the values to other places, *and* turn the values themselves,
$\psi \to e^{-\varepsilon B/2}\psi$. The first part gives $T(x\cdot B)$, as before. The
second part gives a term that does not contain $x$. In Exercise 5 you will find that its
size is $\frac12\hbar$, in the plane perpendicular to the vector $s$ of Chapter 15. This is
the **spin**. It is an angular momentum that is there at every place, without any motion
around a center. We can now say what the word means: spin is the part of the angular
momentum that comes from the turning of the values and not of the places.

And the electromagnetic field? Its values are turned, too, so it also has a spin. With our
choice for a shift, it is already contained in $T$. Circular light carries the angular
momentum $\hbar$ for each photon, forward or backward. In 1936 Richard Beth measured it with
a plate of quartz on a thin thread. The light turned it.

> [!NOTE]
> For the electron, the map from a shift is
> $T(a) = \langle(a\cdot\nabla\psi)\,I\gamma_3\widetilde\psi\rangle_1$. The term with
> $\mathcal{L}$ is missing, because the density is zero for a solution. This map is not
> symmetric in general. There it matters which slot is which: the input asks for a component
> of the momentum, and the output is the direction in which it flows. The antisymmetric rest
> is connected with the spin.

## A rotation that nobody sees

The density of the electron has another symmetry that has nothing to do with space and time.
Multiply $\psi$ from the *right* with a phase:

$$
\psi \to \psi\,e^{\alpha\,I\sigma_3}
$$

For a constant $\alpha$, none of the three terms in the density changes, because the phase
commutes with $I\gamma_3$ and with $\gamma_0$ and meets its reverse. All observable vectors
remain the same. The theorem gives the flow that belongs to it, with $k = \psi\,I\sigma_3$:

$$
j = \langle\psi\,I\sigma_3\,I\gamma_3\,\widetilde\psi\rangle_1 = -\,\psi\gamma_0\widetilde\psi
$$

Up to the sign, this is the flow of the probability of Chapter 15. Multiplied by the charge
$e$, it is the electric current. So the conservation of charge comes from a symmetry as
well, and the symmetry is a rotation in a plane that is not a plane of our space, or at
least not in an obvious way.

This raises a question. If the phase is unobservable, why should it have to be changed by
the *same* angle everywhere? Who tells the electron in Peru that somebody in Bavaria has
turned the phase? If we demand that $\alpha$ may be different from place to place, the
density is no longer symmetric. In Chapter 19 we repair it, and what we need for the repair
turns out to be the electromagnetic field.

## At work: the books of a flash

Conservation laws are the best test for a simulation. If a program loses energy, the reason
is an error in the program or in the method. So let us keep books.

A flash of light moves along a line and hits a sheet at $x = 0$. The sheet conducts. In it,
the field drives a current $\mathbf{J} = \sigma\mathbf{E}$, which takes energy from the
field ($\mathbf{E}\cdot\mathbf{J}$, it gets warm) and momentum
($\mathbf{J}\times\mathbf{B}$, it is pushed). The step is the leapfrog step of Chapter 7,
with an additional line for the current:

```rust
{{#include ../../code/examples/ch17_balance.rs:step}}
```

The energy and the momentum in the field are sums over the cells of $\frac12(E^2 + B^2)$ and
$EB$. The first sheet is a thin film:

```text
{{#include ../../code/output/ch17_balance.txt:1:8}}
```

The books are balanced. Half of the energy is in the film at the end. The momentum of the
field is zero, because equal parts of the light move to the left and to the right, and the
film has received everything. Note that nothing in the program *forces* the sums to be
constant. What the film gets is computed from the current, and what the field has from the
field.

Now three different sheets:

```text
{{#include ../../code/output/ch17_balance.txt:10:13}}
```

A mirror receives twice the momentum of the light, although it takes no energy at all. A
black sheet receives the momentum once, and all the energy. The last column is a simple
rule: what is absorbed gives its momentum once, and what is thrown back gives it twice. The
simulation agrees with it up to one or two units in the third digit, and this difference is
the error of the grid, on which light is slightly slower than it should be.

This pressure was measured first in 1901, by Pyotr Lebedev in Moscow and by Ernest Nichols
and Gordon Hull in the United States. In 2010 the Japanese probe IKAROS unfolded a sail of
14 by 14 meters and was pushed by sunlight, with about a millinewton. Closer to everyday
life, Arthur Ashkin discovered that a focused laser beam can hold a small ball of glass. The
glass bends the beam, so it changes the momentum of the light, and the light pushes back.
Biologists use such *tweezers* to pull at single molecules and to measure their forces, with
the balance that we have just checked.

## Common confusions

**"Energy is conserved, so the energy density at a place is constant."** The *sum* of
density and flow through the boundary is balanced. At a single place, the density changes
whenever something passes.

**"Is momentum flow the same as a force?"** Momentum that crosses a surface is a force of
one side on the other. A flow alone does nothing. In the empty ball, as much comes in as
goes out. A body is pushed only by the difference.

**"The energy of the field of a point charge."** If you add up $\frac12\mathbf{E}^2$ down to
the point, the sum is infinite. Forces between different charges are not affected, as the
table shows. But the theory of a point charge acting on itself has a problem, and quantum
field theory hides it more than it solves it.

**"Noether's theorem says that conservation laws are true."** It says that they follow *if*
the action has the symmetry. The expanding universe is not the same today as yesterday. The
light of distant galaxies loses energy on its way to us, and no place in the books of this
chapter shows where it goes.

## Summary

- For a field, a symmetry gives a flow $j$ with $\nabla\cdot j = 0$: what leaves one region
  arrives in the next.
- Shifts give a linear map $T(a)$. The input asks for a component of energy and momentum,
  and the output is its flow.
- For the electromagnetic field, a shift that is combined with a change of gauge is
  $a\cdot F$, and the map is $T(a) = \frac12Fa\widetilde F$.
- In a static field, $-\frac12\mathbf{E}\mathbf{n}\mathbf{E}$ is the momentum that crosses
  an area. Field lines pull lengthwise and push sideways.
- Rotations give the angular momentum. The part that comes from turning the values is the
  spin.
- The phase of the electron is a symmetry, and the conserved flow is the electric current.

## Exercises

1. Show for the string that $\frac12(\dot u^2 + u'^2)$ and $-\dot u\,u'$ satisfy the law of
   conservation. *Hint:* differentiate the density by $t$ and the flow by $x$, and use
   $\ddot u = u''$.

2. Show that $(a\cdot F)\cdot F - \frac12a\langle F^2\rangle$ is the vector part of
   $-\frac12FaF$, and that $FaF$ has no other part. *Hint:* write $Fa = aF - 2\,a\cdot F$
   and multiply by $F$ from the right. For the second question, look at the reverse of
   $FaF$.

3. Two like charges push each other apart through the plane in the middle. Calculate the
   force by hand. *Hint:* on the plane, the field points away from the axis with the size
   $2r/4\pi(1 + r^2)^{3/2}$, for charges 1 at the distance 2. It lies in the plane, so the
   pressure is $\frac12\mathbf{E}^2$. The integral is
   $\int_0^\infty r^3(1 + r^2)^{-3}dr = \frac14$.

4. Show that $\nabla\cdot T(x\cdot B) = 0$ if $\nabla\cdot T(a) = 0$ for constant $a$ and if
   $T$ is symmetric. *Hint:* what is left is the sum of
   $\gamma^\mu\cdot T(\gamma_\mu\cdot B)$ over all directions. Move $T$ to the other factor.
   The components of a symmetric map and of a bivector are multiplied and summed.

5. Find the spin part of the angular momentum of an electron at rest, with $\psi = 1$. *Hint:*
   the flow is $\langle k\,I\gamma_3\widetilde\psi\rangle_1$ with $k = -\frac12B\psi$.
   Insert $B = I\sigma_3 = \gamma_2\gamma_1$, and compare with $B = I\sigma_1$.

6. Which conductivity of the thin film absorbs the most energy? Try several values in
   `ch17_balance`. *Hint:* with $s = \sigma d$, the reflected amplitude is
   $-\frac{s/2}{1 + s/2}$ and the transmitted one $\frac{1}{1 + s/2}$. Can a thin film
   absorb more than half?
