# Chapter 1 · The Question

> [!NOTE]
> **Sketch.** This chapter is planned, not written; most of its prose is a draft.
> *Builds on:* Volume 1, Chapters 5 and 8. *Library:* `mechanics`, `dual`.
> *Programs:* `ch01_three_pendulums` (headless).

Hang a weight on a light rod, pull it to one side and let go. A pendulum is about the
simplest machine there is, and there are three quite different ways to predict what it does.

The first way asks what *pushes*. Gravity pulls the weight down, the rod pulls it toward the
pivot, and the two together change its velocity. The second way asks nothing about pushes. It
considers every motion that leads from this position to that one in two seconds, assigns a
number to each, and picks the motion whose number does not change when the motion is varied a
little. The third way draws a map. Every state of the pendulum, position and momentum
together, is a point on it; the energy is the height of a landscape over the map; and the
pendulum follows the contour lines.

These are the methods of Newton, Lagrange and Hamilton. They always agree, and yet they are
not three spellings of one thing. They ask for different information, they fail in different
places, and they led to different discoveries.

**In this chapter you will learn:**

- how to solve the same pendulum with forces, with an action and with an energy;
- what each method needs to know, and what it gives in return;
- why it is not obvious that geometric algebra should help with the last two;
- the claims that this volume will test, and how a claim can fail.

## With forces: Newton

The position is $\mathbf{x}$, with $\lVert\mathbf{x}\rVert = l$. Two forces act: gravity
$m\mathbf{g}$, which we know, and the pull of the rod, which we do not. All we know about the
rod is what it *does*: it keeps the length constant. The outer product removes the unknown.
The rod pulls along $\mathbf{x}$, so its torque $\mathbf{x} \wedge \mathbf{F}$ is zero, and
what remains is

$$
\frac{d}{dt}(\mathbf{x} \wedge m\dot{\mathbf{x}}) = \mathbf{x} \wedge m\mathbf{g} .
$$

With the angle $\theta$ measured from the vertical this is the familiar
$\ddot\theta = -(g/l)\sin\theta$. Newton's method needed a drawing, a list of all forces, and
an idea for getting rid of one of them.

## With an action: Lagrange

Lagrange's method needs neither the drawing nor the pull of the rod. It wants a coordinate
that respects the rod, here the angle, and two energies written with it:

$$
L(\theta, \dot\theta) = \tfrac12 m l^2 \dot\theta^2 + m g l \cos\theta .
$$

The rest is a recipe, the same one for every system. The force in the rod never appears. That
is the benefit; the price is that you cannot ask how strong the rod must be without extra
work (Chapter 13).

## With an energy: Hamilton

Hamilton's method uses the angle and its momentum $p = m l^2 \dot\theta$, and the total
energy $H(\theta, p) = p^2/(2ml^2) - m g l\cos\theta$. The two equations of motion are the
two slopes of $H$, one of them with a minus sign. In the plane with
$\mathbf{x} = \theta\thinspace \mathbf{e}_1 + p\thinspace \mathbf{e}_2$ they are one:

$$
\dot{\mathbf{x}} = I\thinspace \nabla H .
$$

The gradient points uphill, multiplying by $I$ on the left turns it by a right angle,
clockwise, and so the state moves along the contour line. Conservation of energy is visible
before anything is computed. Chapter 15 starts here.

## What each method asks for

| | Newton | Lagrange | Hamilton |
|---|---|---|---|
| asks for | all forces | kinetic and potential energy | total energy |
| state | position, velocity | position, velocity | position, momentum |
| coordinates | vectors | any numbers | any pairs $(q, p)$ |
| constraints | forces to be found | choose better coordinates | as Lagrange |
| conserved quantities | found by insight | from symmetries | from symmetries |
| strong at | friction, contact | deriving equations | long times, theory |

## Why the answer is not obvious

Look at the row "coordinates". Newton's method works with vectors, and an algebra of vectors
can hardly fail to be useful there. Lagrange and Hamilton allow *any* numbers: an angle, a
distance along a wire, the charge on a capacitor. A space whose axes are an angle and a charge
has no lengths and no right angles. A geometric algebra is built on exactly those: it starts
from the square of a vector, and the square of "three radians plus two coulombs" means
nothing.

So there is a real objection, and it should be stated as strongly as possible: *analytical
mechanics replaced geometry by algebra on purpose, and bringing geometry back is a step
backward.* Against it stand two observations. First, many coordinates that matter **are**
geometric. The orientation of a body is the best example: described by three angles it is a
mess, with a singularity that no choice of angles avoids; described by a rotor it is a single
object. Second, phase space does have a geometry of its own, only not one of lengths. It is a
geometry of *areas*, and areas are what the outer product measures.

## The claims

We turn this into five claims, each precise enough to fail.

1. **Rotors are good coordinates.** The Lagrangian of a rigid body can be written and varied
   with a rotor as the coordinate, without angles, and the equations are shorter and free of
   singularities. *Fails if* the constraint $R\widetilde{R} = 1$ costs more than the angles
   did. Tested in Chapters 11 and 13.
2. **Conserved quantities come out as the right objects.** Noether's theorem delivers momentum
   as a vector and angular momentum as a bivector, in one calculation each, not component by
   component. Tested in Chapter 12.
3. **Phase space is best described by bivectors.** Hamilton's equations, Poisson brackets and
   the preservation of area follow from one bivector. *Fails if* the metric that a geometric
   algebra brings along leaves traces in the results. Tested in Chapters 15 and 16.
4. **The structure survives in programs.** Integrators built from rotors and shears conserve
   what the exact motion conserves, for long times, at no extra cost. Tested in Chapters 17,
   18 and 20.
5. **It helps in general.** For systems with arbitrary generalized coordinates, the algebra is
   still a better language than ordinary functions and matrices. Tested in Chapters 9, 13, 14
   and 19. You may suspect already that this claim will not do well.

For each claim we compare with a competent opponent: not with a bad version of the usual
method, but with the way an expert would write it.

## At work: one pendulum, three programs

The program `ch01_three_pendulums` solves the pendulum with all three methods. The forces go
into `rk4_step`. The action is a sum over 200 short intervals, and its path is found by moving
the points until the sum stops changing. The energy goes into `hamilton_flow`, which gets the
slopes from dual numbers. The output is a table with the angle from each method at the same
ten times, and the deviations. The number of lines that contain physics is the interesting
comparison: forces, one line for $L$, one line for $H$.

## Open questions

- The path that solves a boundary value problem is not unique for a pendulum. Choose times
  short enough, or start from Newton's solution and show that it is stationary.
- Should friction appear here? It breaks the symmetry between the methods, and an honest
  comparison should mention it early.
- Chapter 21 must take up the five claims with the same numbers and the same words.
