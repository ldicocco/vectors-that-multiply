# Chapter 4 · Torque and Angular Momentum

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 2 and 3; Volume 1,
> Chapters 3 and 7. *Library:* `space`, `mechanics`. *Programs:* `ch04_collision`,
> `ch04_skater` (headless).

Push a door near its hinge and little happens; push it at the handle and it swings. What
counts is not the force alone but the force together with the place where it acts, and the two
together span a parallelogram. Its area is the torque, its plane is the plane in which the
door begins to turn.

Textbooks teach us to replace this area by an arrow perpendicular to it, which for a door
points up along the hinge, where nothing moves. In this chapter torque and angular momentum
stay what they are: oriented areas.

**In this chapter you will learn:**

- why torque and angular momentum are bivectors, and what their planes mean;
- how the angular momentum of a system splits into two parts;
- why internal forces cannot change the total;
- what stays constant in a collision.

## Areas swept in time

For a particle with momentum $\mathbf{p} = m\dot{\mathbf{x}}$ define

$$
L = \mathbf{x} \wedge \mathbf{p}, \qquad \dot L = \mathbf{x} \wedge \mathbf{F} .
$$

The proof is one line, because $\dot{\mathbf{x}} \wedge m\dot{\mathbf{x}} = 0$. The bivector
$\frac12\mathbf{x}\wedge\dot{\mathbf{x}}$ is the area swept per second (Volume 1, Chapter 3), so a
force that points to the origin leaves it constant: Kepler's second law for any central force.

## Many particles

Internal forces come in pairs. If they act along the line that joins the two particles, their
torques cancel, because $(\mathbf{x}_1 - \mathbf{x}_2)\wedge\mathbf{F} = 0$. The total $L$ changes
only through torques from outside.

## The center of mass

With $\mathbf{X}$ the center of mass, $\mathbf{P}$ the total momentum and $\mathbf{r}_i$ the
positions relative to $\mathbf{X}$,

$$
L = \mathbf{X} \wedge \mathbf{P} + \sum_i \mathbf{r}_i \wedge m_i\dot{\mathbf{r}}_i .
$$

Orbital part plus internal rotation ("spin"). Draft the calculation in full: the mixed terms
vanish because $\sum m_i\mathbf{r}_i = 0$.

## What the arrow hides

A short, fair comparison with the cross product. In space the two descriptions carry the same
three numbers, and every calculation can be translated. The bivector is better when there is no
third dimension (the plane), when there are more than three, and when something is reflected:
the mirror image of a spinning wheel needs a special rule if angular momentum is an arrow, and
no rule if it is a plane. The arrow is better for nothing in particular, but it is what every
other book uses, and Volume 1, Appendix C translates.

## At work: collisions and a skater

`ch04_collision` lets two disks collide off center. Momentum and total angular momentum are
conserved, the kinetic energy need not be, and the program prints how much angular momentum
moved from orbit to spin. `ch04_skater` pulls in the arms: $L$ is constant, the moment of
inertia shrinks, and the energy *grows*. Where does it come from? The arms do work against
the centrifugal force of Chapter 2.

## Open questions

- Friction during the collision needs a model. The simplest is a coefficient of restitution for
  the normal direction and rolling contact at the end for the tangential one (check).
- Forces that are not central, for example between magnets, do not conserve mechanical angular
  momentum. One paragraph pointing to Volume 3, or leave it out?
