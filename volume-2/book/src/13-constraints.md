# Constraints

A bead slides on a wire. A door turns on its hinges. The links of a chain keep their length.
In each case something restricts the motion, and there is a force that enforces the
restriction, as strong as necessary and otherwise unknown.

Lagrange offers two ways to deal with this. Either choose coordinates that cannot violate
the restriction, or keep the coordinates and add the restriction to the Lagrangian with an
unknown factor, a *multiplier*. The first way hides the force, the second one computes it.
This is also the chapter where geometric algebra has to admit a draw.

**In this chapter you will learn:**

- how a multiplier turns a constraint into a force, and what its value means;
- why the condition $R\widetilde{R} = 1$ of a rotor is a constraint like any other;
- how to simulate constraints without drifting away from them;
- how to compute the forces in a chain of fifty links in linear time;
- when to use angles, and forget the algebra.

## The multiplier

Take a pendulum with a rod of the length $l$. In Chapter 9 we would describe it by an angle,
and the rod would never appear. Now we describe the weight by its position $\mathbf{x}$ in
the plane, two numbers, and add the condition

$$
\mathbf{x}^2 - l^2 = 0
$$

to the Lagrangian, with an unknown factor $\lambda(t)$ in front:

$$
L = \tfrac12\,m\,\dot{\mathbf{x}}^2 + m\,\mathbf{g}\cdot\mathbf{x} + \lambda\,(\mathbf{x}^2 - l^2)
$$

Why is this allowed? As long as the condition holds, we have added zero, and the action has
not changed. And if we now demand that the action is stationary for *all* changes of
$\mathbf{x}$ and of $\lambda$, we get two equations. The one for $\lambda$ is the condition
itself. The one for $\mathbf{x}$ is

$$
m\,\ddot{\mathbf{x}} = m\,\mathbf{g} + 2\lambda\,\mathbf{x}
$$

A new force has appeared, $2\lambda\mathbf{x}$. It points along the rod, as it should, since
the slope of the condition $\mathbf{x}^2 - l^2$ points in this direction. In general, a
constraint pushes at right angles to the surface that it prescribes. How strong it is, we
find by differentiating the condition twice by the time. The first derivative is
$\mathbf{x}\cdot\dot{\mathbf{x}} = 0$, the velocity is perpendicular to the rod, and the
second one is

$$
\dot{\mathbf{x}}^2 + \mathbf{x}\cdot\ddot{\mathbf{x}} = 0
$$

We insert the equation of motion and solve for the unknown factor:

$$
2\lambda = -\frac{m}{l^2}\left(\dot{\mathbf{x}}^2 + \mathbf{g}\cdot\mathbf{x}\right)
$$

The multiplier is no mathematical trick. It is the answer to the question of the engineer in
Chapter 1: how strong must the rod be?

```rust
{{#include ../../code/examples/ch13_rod.rs:force}}
```

We let the weight go with the rod horizontal, and print the force on the way down:

```text
{{#include ../../code/output/ch13_rod.txt:1:5}}
```

![The force of the rod grows from zero in the horizontal position to three times the weight at the lowest point.](../images/ch13-rod.svg)

At the lowest point, the rod carries three times the weight. One part holds the weight, and
two parts bend its path. This holds for every length of the rod, and it is why nobody should
let go of a swing at the bottom.

## The rotor as a constrained coordinate

Chapter 11 varied a rotor in such a way that it stayed a rotor. Now we do it in the other
way. We treat the four components of $R$ as free, and add the condition with a multiplier:

$$
L = \tfrac12\,\Omega\cdot\mathcal{I}(\Omega) + \lambda\,(R\widetilde{R} - 1)
$$

The derivatives are ready. From Chapter 10 we know
$\partial L/\partial\dot R = 2M\widetilde{R}$, and from the kinetic energy and the condition
together

$$
\frac{\partial L}{\partial R} = -2\,M\,\widetilde{\dot R} + 2\lambda\widetilde{R}
$$

The Euler–Lagrange equation sets the time derivative of the first equal to the second. We
carry out the derivative, collect the terms with $M\widetilde{\dot R}$, and multiply by
$\frac12R$ from the right. With $\widetilde{\dot R}R = \frac12\,\Omega$ this gives

$$
\dot M + M\,\Omega = \lambda
$$

One equation between multivectors, and it splits by grades. The product $M\Omega$ has a
bivector part, $M\times\Omega$, and a scalar part. The bivector part of the equation is

$$
\dot M = \Omega\times M
$$

This is Euler's equation, once more. The scalar part is $\lambda = \langle M\Omega\rangle$,
which is minus twice the kinetic energy. It is the "force" that holds the four numbers on
their sphere.

So we have two derivations with one result. The one in Chapter 11 is shorter, but it needs
an idea: how to vary a rotor. This one needs no idea, only the rules. Both are typical, and
it is good to have both.

## Drifting away

In exact arithmetic with infinitely small steps, the computed force keeps the length of the
rod. In a program, it does so only approximately. The errors are not corrected, because the
program only knows that the *second derivative* of the length is zero. A small error in the
length grows, first slowly and then without limit.

There are two remedies. The first one is brutal and simple. After each step, move the weight
back to the circle, and remove the part of the velocity that points along the rod:

```rust
{{#include ../../code/examples/ch13_rod.rs:project}}
```

The second one determines the multiplier differently. Do not ask for the force that keeps
the second derivative at zero *now*. Ask for the force that gives the rod the right length *at
the end of the step*. For leapfrog, written with positions as in Chapter 9, this means

$$
\mathbf{x}_{n+1} = 2\mathbf{x}_n - \mathbf{x}_{n-1} + h^2\,\mathbf{g} + s\,\mathbf{x}_n, \qquad \lVert\mathbf{x}_{n+1}\rVert = l
$$

with an unknown number $s$. The condition is a quadratic equation:

```rust
{{#include ../../code/examples/ch13_rod.rs:shake}}
```

In simulations of molecules, this method is known as SHAKE. It was published in 1977 by
Ryckaert, Ciccotti and Berendsen, and it is in use to this day, in order to hold the lengths
of chemical bonds. Here are all three over almost three hours of swinging, with 50 steps per
second. The weight started at the height of the pivot at rest, so the energy should be zero:

```text
{{#include ../../code/output/ch13_rod.txt:7:13}}
```

Without a correction, the length is off by 6% after 100 seconds, and some time later the
program divides by zero. With projection the length is right, but the energy decreases
steadily, as it did with Runge–Kutta in Chapter 3. With the multiplier for the end of the
step, the energy only fluctuates.

This is no accident. The third method follows from an action, the sum of Chapter 9 with the
condition added at every point. It is a relative of leapfrog and shares its memory.

## At work: a hanging chain

A chain has many constraints that influence each other. If you pull at one link, all others
react. We take 49 weights between 50 links of 10 cm, with both ends fixed, 3 meters apart.
In each step there are 50 unknown forces.

Fortunately, each link touches only its two neighbors. In the system of linear equations for
the forces, each row contains only three unknowns. Such a system is called *tridiagonal*,
and it can be solved in a single pass down and a single pass up:

```rust
{{#include ../../code/examples/ch13_chain.rs:solve}}
```

The step itself is the one for the single rod, with friction added so that the chain comes
to rest. The conditions are quadratic, so the linear system is solved a few times, by
Newton's method:

```rust
{{#include ../../code/examples/ch13_chain.rs:step}}
```

What is the curve at rest? A chain with infinitely many small links hangs in a **catenary**,
$y = a\cosh(x/a)$, where $a$ depends on the length and the distance of the ends:

```text
{{#include ../../code/output/ch13_chain.txt}}
```

From a zigzag, the chain falls down, swings, and finds the curve by itself, up to half a
millimeter. With shorter links, the difference would be smaller still.

**For computer science:** a program that treats the 50 links one after the other, correcting
each length and disturbing its neighbors, can need thousands of rounds for the same
accuracy. In computer graphics this is often done nevertheless, because it is simple and
looks good. Whenever many conditions are coupled, look at the *pattern* of the coupling. A
chain gives a tridiagonal system, and a tree of links can be solved in linear time as well.
A closed loop cannot be handled in quite this way. The robot arms of Volume 4, Chapter 9 are
open chains.

## Where the algebra does not help

Look back at this chapter. The conditions were lengths, the forces were vectors along links,
and `Vector2` was all that we needed from the library. The bivectors were on holiday.

It is often even better to avoid constraints altogether. Take a crank, a connecting rod and
a piston. One angle describes everything. The Lagrangian is a function of one number, and
there is nothing for an algebra of vectors to do, except to compute the positions once. The
same is true for the double pendulum with its two angles, for a bead on a wire and for an
electric circuit.

As a rule:

- If a configuration is a *rotation* or a *motion* in space, or several of them, use rotors
  and motors.
- If it is a list of numbers, use a list of numbers.
- If the forces in the joints matter, or if the joints form closed loops, use positions and
  multipliers.

## A trap: rolling

A coin rolls on a table without slipping. The point of contact has the velocity zero. This
is a condition on the *velocity*, and it cannot be rewritten as a condition on positions.
You can see this with a coin in your hand: roll it along a closed curve back to its starting
point, and it arrives there with another orientation of the head. With a suitable curve, *every*
orientation can be reached. Although the motion is restricted at each moment, no position is
forbidden.

Such constraints are called *nonholonomic*. It is tempting to add them to the Lagrangian
with a multiplier, as above. The result looks convincing, and it is wrong. The right way
goes back to d'Alembert: the forces of the constraint do no work for any small displacement
that the constraint allows *at this moment*. The multiplier belongs in the equation of
motion, not in the action:

$$
\frac{d}{dt}\frac{\partial L}{\partial\dot q} - \frac{\partial L}{\partial q} = \lambda\,\mathbf{a}(q), \qquad \mathbf{a}(q)\cdot\dot q = 0
$$

For conditions on positions, both ways agree. For rolling they do not, and experiments
decide in favor of d'Alembert. We leave it at this statement. Geometric algebra changes
nothing about this trap.

## Common confusions

**"The multiplier is a constant."** It is a function of the time. At each moment it has the
value that is just needed.

**"The force of a constraint does no work."** If the wire or the rod is at rest, this is
true, because the force is perpendicular to the velocity. If the support itself moves, the
force does work. That is how one gets a swing going.

**"I can add the condition squared, with a large factor."** This replaces the rod by a stiff
spring. It is allowed, and often used. But a stiff spring swings fast, and the integrator
needs tiny steps to follow it.

**"Fewer coordinates are always better."** Fewer coordinates mean fewer equations, but they
may be complicated. In positions, the equations are simple, and there are many. For long
chains, the second way is often faster.

## Summary

- A constraint is added to the Lagrangian with a multiplier. The multiplier becomes the
  strength of the force that enforces it.
- With $\lambda(R\widetilde{R} - 1)$, the free variation of a rotor gives Euler's equation
  in the bivector part.
- Computed forces alone let the constraint drift. Better are forces that satisfy the
  constraint at the end of each step.
- The constraints of a chain lead to a tridiagonal system that is solved in linear time.
- Lists of angles do not need geometric algebra. Rolling needs d'Alembert's principle.

## Exercises

1. A bead slides on a frictionless circular wire with the radius 1. At which angle does a
   bead that starts at the top with almost no speed press neither inward nor outward?
   *Hint:* the multiplier is zero. Energy gives the speed.

2. Show that the force in the rod is $3mg\cos\varphi$ for a pendulum that starts
   horizontally at rest, where $\varphi$ is the angle from the vertical.
   *Hint:* $\dot{\mathbf{x}}^2 = 2gl\cos\varphi$.

3. For a ball with $\mathcal{I}(\Omega) = I\,\Omega$, the kinetic energy can also be written
   as $T = 2I\,\dot R\widetilde{\dot R}$, without $R$. Derive the equation of motion with a
   multiplier again. Now $\lambda = -T$ and not $-2T$. Why can both be right?
   *Hint:* differentiate $R\widetilde{R} = 1$ twice. The two formulas for $T$ agree for
   rotors, and differ for even elements of another length.

4. Let the last weight of the chain in `ch13_chain` hang free. What has to be changed? What
   is the force in the first link when it has come to rest?
   *Hint:* `mobility`.

5. Replace the rod in `ch13_rod` by a spring with the stiffness $k$ and the rest length 1.
   Which $k$ keeps the length to one percent? How small must the steps be?
   *Hint:* the spring has the frequency $\sqrt{k/m}$, and leapfrog needs $h\omega < 2$.

6. A skate moves only in the direction of its blade. Is this a condition on positions? Which
   positions and directions can a skater reach?
   *Hint:* think of parking a car.
