# Chapter 13 · Constraints

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 9 to 11.
> *Library:* `mechanics`. *Programs:* `ch13_rod`, `ch13_chain` (headless).

A bead slides on a wire. A door turns on its hinges. The links of a chain keep their length. In
each case something restricts the motion, and in each case there is a force that enforces the
restriction, as strong as necessary and otherwise unknown.

Lagrange offers two ways to deal with this. Either choose coordinates that cannot violate the
restriction, or keep the coordinates and add the restriction to the Lagrangian with an unknown
factor, a *multiplier*. The first way hides the force, the second computes it. This is also the
chapter where geometric algebra has to admit a draw.

**In this chapter you will learn:**

- how a multiplier turns a constraint into a force, and what its value means;
- why the condition $R\widetilde{R} = 1$ of a rotor is a constraint like any other;
- how to simulate constraints without drifting away from them;
- when to use angles, and forget the algebra.

## The multiplier

For a pendulum with rod length $l$, add the constraint to the Lagrangian:

$$
L = \tfrac12 m\dot{\mathbf{x}}^2 + m\thinspace \mathbf{g}\cdot\mathbf{x} + \lambda\thinspace (\mathbf{x}^2 - l^2) .
$$

The equation of motion gets the extra force $2\lambda\mathbf{x}$, along the rod. Differentiating the
constraint twice determines it: $2\lambda l^2 = -m(\dot{\mathbf{x}}^2 + \mathbf{g}\cdot\mathbf{x})$. The
multiplier answers the engineer's question of Chapter 1: how strong must the rod be?

## The rotor as a constrained coordinate

Chapter 11 varies a rotor so that it stays a rotor. Now do it the other way: treat the four
components of $R$ as free and add $\lambda(R\widetilde{R} - 1)$. With the derivatives of Chapter 10
the Euler–Lagrange equation becomes

$$
\dot M + M\thinspace \Omega_B = \lambda .
$$

It splits by grade. The bivector part is $\dot M = \Omega_B \times M$, Euler's equation again; the
scalar part gives $\lambda = \langle M\thinspace \Omega_B\rangle$, minus twice the kinetic energy. Two
derivations, one result: the first is shorter, the second needs no idea.

## Drift, and how to stop it

Integrating the equation with the computed force keeps the constraint only approximately, and the
error grows. Remedies: project back after each step; or determine the multiplier in each step so
that the constraint holds at its *end*. The second is known as SHAKE in molecular simulation, and
it keeps the good long-term behavior of leapfrog.

## Where the algebra does not help

Take a crank, a connecting rod and a piston. One angle describes everything. The Lagrangian is a
function of one number, and there is nothing for an algebra of vectors to do except to compute the
positions, once. The same is true of the double pendulum's two angles, of a bead on a wire, and
of an electric circuit.

Draft the general rule: *if the space of configurations is a group of motions or a product of
such groups, use rotors and motors. If it is just a list of numbers, use a list of numbers.*

Rolling without slipping is a case of its own. The constraint is on velocities and cannot be
integrated to one on positions; adding it with a multiplier to the Lagrangian gives wrong
equations. The correct treatment (d'Alembert's principle) is stated, with a rolling disk as the
example. Geometric algebra changes nothing about this trap.

## At work: a rod and a chain

`ch13_rod` prints the force in a pendulum's rod and the drift of its length for three methods.
`ch13_chain` hangs a chain of 50 links and lets it settle into its curve; the constraints form a
tridiagonal system, solved in linear time.

## Open questions

- SHAKE with rotors for chains of rigid bodies: worth a section, or leave it to Volume 4,
  Chapter 9?
- The rolling disk is a good example but needs contact kinematics. Keep to the statement?
