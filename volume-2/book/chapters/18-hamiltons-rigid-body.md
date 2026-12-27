# Chapter 18 · Hamilton's Rigid Body

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 7, 11, 16 and 17.
> *Library:* `mechanics` (`RigidBody::free_step`). *Programs:* `ch18_brackets`,
> `ch18_heavy_top` (headless); viewer: a heavy top.

A spinning body has three degrees of freedom, and so a phase space of six dimensions: attitude
and angular momentum. For a free body, however, the equation $\dot M = \Omega\times M$ mentions
only the momentum. Three numbers, an equation of motion, a conserved energy: it looks like a small
Hamiltonian system of its own.

It is one, but of a new kind. Three is odd, so there are no pairs of positions and momenta. What
survives is the bracket, and it turns out to be the simplest one we could write down for
bivectors. This is where the geometric product pays for itself in Hamiltonian mechanics.

**In this chapter you will learn:**

- how a bracket can exist without positions and momenta;
- why the size of the angular momentum is conserved whatever the energy is;
- how to split the motion of a body into plain rotations;
- how a top stays upright.

## A bracket for bivectors

Let $f$ depend on the angular momentum $M$ in the body's frame, and let $\nabla f$ be the bivector of
its slopes, measured with the positive product (`Bivector3::inner`). For the energy
$H = \frac12\thinspace M\cdot\mathcal{I}^{-1}(M)$ the slope is the rate, $\nabla H = \Omega$. Then
$\dot f = \nabla f\cdot(\Omega\times M)$, and moving the factors around gives $\dot f = \lbrace f, H\rbrace$ with

$$
\lbrace f, g\rbrace (M) = M\cdot(\nabla f\times\nabla g) = -\langle M\thinspace (\nabla f\times\nabla g)\rangle .
$$

This is the Lie–Poisson bracket. For the components it says $\lbrace M _{23}, M _{31}\rbrace = -M _{12}$ and
cyclically. In the frame of space the sign is the opposite one, $\lbrace L _{23}, L _{31}\rbrace = +L _{12}$, a
famous source of confusion with a simple cause: rotors act on space from the left and on the body
from the right (Chapter 12).

Every algebra of bivectors has such a bracket: the one for $\mathcal{G}(3,0,1)$ describes free
rigid motion, translation included.

## What no energy can change

For $C = \frac12M\cdot M$ the slope is $M$ itself, and
$\lbrace C, g\rbrace = M\cdot(M\times\nabla g) = 0$ for *every* $g$. Such a quantity is called a Casimir. The
momentum moves on a sphere, whatever the energy, and on the sphere there is area, a contour map and
Hamilton's flow as in Chapter 15. The figure of Chapter 7 is a phase portrait.

## Splitting the energy

$H$ is a sum of three terms, one for each principal plane. Under one term alone the body turns
steadily in that plane, and the solution is one rotor. Chain the five rotations of a symmetric
splitting, and the result is `RigidBody::free_step`. It conserves the size of $M$, and the angular
momentum in space, up to rounding, because it consists of rotations; the energy oscillates like
that of leapfrog, for the same reason.

## The heavy top

With a fixed tip and gravity, the direction $\mathbf{g}$ of "up" as seen from the body becomes part of
the state. If $\mathbf{a}$ is the unit vector from the tip to the center of mass, at distance $l$, then

$$
\dot M = \Omega\times M + m g l\enspace \mathbf{g}\wedge\mathbf{a}, \qquad
\dot{\mathbf{g}} = -\thinspace \mathbf{g}\rfloor\Omega .
$$

The energy is $\frac12M\cdot\Omega + mgl\thinspace \mathbf{g}\cdot\mathbf{a}$. The angular momentum about the
vertical, $M\cdot(I\mathbf{g})$, is conserved too, and is a Casimir of the larger bracket (check). One
more term in the splitting: a kick that changes $M$ and leaves $\mathbf{g}$ alone.

## At work: brackets and a top

`ch18_brackets` verifies the table of brackets and the vanishing of $\lbrace C, g\rbrace$ for random $g$.
`ch18_heavy_top` compares a splitting step with `rk4_step` for the same number of force
evaluations over a long run and prints the errors of energy and vertical momentum. In a trial of
the equations above with `rk4_step`, both quantities were constant to twelve digits.

## Open questions

- The size of the claim: the bracket exists in any language. The gain is that $\times$ is already
  part of the algebra and works in every dimension. Phrase it as that.
- The *space* and *body* signs must match Chapter 11 word for word.
