# Chapter 21 · The Verdict

Chapter 1 made five claims about geometric algebra and mechanics, said for each of them how
it could fail, and promised to keep score. This chapter does. It contains no new mathematics
and no program. It is written for two kinds of readers: those who have worked through the
volume and want to know what to keep, and those who opened it at the end to find out whether
to begin.

The short answer: geometric algebra is a very good language for the mechanics of *things in
space*, in all three formulations. It is a neutral one for the general theory of Lagrange
and Hamilton. And for the geometry of phase space it is a comfortable one, but not the one
that fits best.

**In this chapter you will learn:**

- which of the five claims held, with the evidence;
- where the algebra made no difference;
- where another tool is better, and which one;
- what a skeptic can say against this volume;
- how to decide for a problem of your own.

## The scorecard

| Claim | Verdict | Evidence |
|---|---|---|
| 1. Rotors are good coordinates | supported | Chapters 11, 13, 18, 20 |
| 2. Conserved quantities come out as the right objects | supported | Chapters 6, 12 |
| 3. Phase space is best described by bivectors | half supported | Chapters 15, 16, 18 |
| 4. The structure survives in programs | supported, with two conditions | Chapters 8, 17, 18, 20 |
| 5. It helps in general | refuted | Chapters 9, 13, 14, 19 |

One word about the method. We did not ask whether geometric algebra *can* do something. It
can do all of it, and so can a list of real numbers. We asked whether it does it better than
what a competent person would use otherwise: quaternions or matrices for rotations, ordinary
functions and automatic differentiation for coordinates, differential forms for phase space.

## Claim 1: rotors are good coordinates

This is the strongest result of the volume. The claim would have failed if the condition
$R\widetilde{R} = 1$ had cost more than the angles do. In the derivation it costs nothing,
because the condition never has to be written down. (In a program with the method of Runge
and Kutta, it costs one normalization per step.) One varies a rotor by multiplying with a
small rotor, and the only rule to learn is

$$
\delta\Omega = \dot\eta + \eta\times\Omega
$$

From there, Euler's equation is one line (Chapter 11). If one insists on treating the
condition as a constraint with a multiplier, the same equation comes out, and the multiplier
drops out of it (Chapter 13).

The other side of the comparison was visible in the last two chapters with a rigid body. For
the sleeping top, the upright position is the place where Euler's angles divide by zero. For
a rotor it is a start value like any other (Chapter 18). And the satellite with three angles
was lost before its twentieth orbit, although nothing happened to the satellite (Chapter
20). Away from their poles, however, the angles were even more accurate there than the
rotors with the same integrator.

But angles are an easy opponent. Rotation matrices and quaternions avoid the poles as well,
and quaternions *are* rotors (Volume 1, Chapter 9). Someone who uses quaternions has all the
numerical advantages already. What is the gain over them? Three things, none of them
dramatic. The rate of turning is a bivector, a plane with a size that can be drawn, and not
a "pure quaternion". The rules do not depend on the dimension, so they also hold in the
plane, for rigid motions in Chapter 8, and for spacetime in Volume 3. And the sign
conventions follow from one picture instead of from a table.

Readers who know Lie groups will recognize the calculation: it is the Euler–Poincaré
equation for the group of rotations. Geometric algebra did not discover it. It makes it
accessible with the mathematics of Volume 1.

## Claim 2: conserved quantities come out as the right objects

The claim would have failed if we had been forced back to components. That did not happen.
Noether's theorem took a vector as the parameter of a shift and returned the momentum as a
vector. It took a bivector as the parameter of a rotation and returned the angular momentum
as a bivector, in one calculation (Chapter 12). For a rotor, the symmetries of space stand
on the left and those of the body on the right, so that they cannot be confused. The
flattened Earth broke the symmetry in all planes but one, and exactly the component in that
plane survived.

The nicest example is one we had not planned as an argument. In Chapter 6, an orbit became
the square of an oscillation, $\mathbf{x} = U\mathbf{e}_1\widetilde{U}$. Chapter 12 found in
this form the symmetry behind the eccentricity vector, which is hidden as long as one looks
at the orbit itself. In the usual presentation, the Kustaanheimo–Stiefel transformation is a
matrix of four by four with signs that fall from the sky. As a rotor with a length, it is
something that a reader of Volume 1 could have invented.

There is a limit. A quantity such as the budget of the satellite in Chapter 20 is a plain
number, and Lagrange's method found it with plain numbers as coordinates. The algebra makes
the *geometric* conserved quantities clearer. For the others there is nothing to make
clearer.

## Claim 3: phase space is best described by bivectors

Here the verdict must be careful. The equation $\dot{\mathbf{x}} = I\thinspace \nabla H$ is short and
correct, and it makes three theorems visible at a glance: the energy is constant because the
velocity is perpendicular to its slope, the area is constant, and the Poisson bracket is the
area between two gradients (Chapter 15). For more degrees of freedom, one bivector $J$ holds
everything together (Chapter 16).

The claim would have failed completely if the metric had left traces in the results. It left
none. Chapter 16 computed the same motion with two different metrics, and all digits agreed.
But only the outer product carries physical meaning in phase space. Lengths and angles there
are ours, and not nature's. Something that must first be added and then be shown to be
harmless is not a sign of a perfect fit.

*Differential forms* never introduce it. If you go on to study symplectic geometry, learn
forms. You already know half of them, because $\wedge$ is the same operation.

There is one exception, and it is a beautiful one. The angular momentum of a rigid body is a
bivector of ordinary space, where lengths and angles do have a meaning. Its phase space is a
sphere, and the bracket

$$
\lbrace f, g\rbrace(M) = M\cdot(\nabla f\times\nabla g)
$$

uses the commutator, which belongs to the geometric product (Chapter 18). There the algebra
is at home. This is half of the claim, and it is the half about things in space.

## Claim 4: the structure survives in programs

The claim would have failed if a standard method did as well with the same amount of work.
The numbers of this volume, always with equal numbers of forces (one per step for leapfrog):

- After a hundred thousand years of the outer solar system, the energy errors of the two
  structured methods are a thousand and several thousand times smaller than that of
  Runge–Kutta, which has moved Jupiter to another orbit (Chapter 17).
- After ten thousand units of time, the splitting method for the top still has the energy
  error of the first ten, and the exact angular momentum in the horizontal plane.
  Runge–Kutta has lost the top (Chapter 18).
- For the satellite, the drift of the splittings does not depend on the length of the run.
  That of the standard method is proportional to it (Chapter 20).

So the claim is supported. But two conditions belong to it, and we would not have found them
without the measurements.

*First, it depends on the kind of work.* If the force is cheap, computing time and the
number of forces are two different things. For the satellite, the standard method can take
seven times as many steps in the same time. Then it wins, for the quiet release even over
ten thousand orbits. So the words "at no extra cost" in our claim did not hold.

*Second, the structure is what counts, and not the notation.* A splitting method written
with matrices or quaternions has the same virtues. What the algebra offers is that a good
step is also the obvious one: a chain of rotors is a rotor, a shear is a shear, and there is
nothing to repair afterwards. It does not protect against mistakes. When we took the unity
of rotation and translation too literally, the most elegant line of the library was wrong by
eleven meters (Chapter 8).

## Claim 5: it helps in general

It does not. The claim was to fail if the multivectors in the programs did nothing, and in
many programs of this volume there are not even any. The double pendulum has two angles. Its
Lagrangian is an ordinary function, its derivatives come from dual numbers, and the
accelerations from a linear system (Chapter 9). Normal modes are a matter of symmetric
matrices (Chapter 14). In the chapter on constraints, the bivectors were on holiday. Chaos
is a property of functions and their iterations, and no algebra makes it more orderly
(Chapter 19).

Trying to force multivectors into such a problem makes it worse. The state of the Sun and
four planets, written as one vector of a phase space, would live in an algebra with more
than a billion components. Nobody should store that.

This is not a defect, neither of the algebra nor of mechanics. Lagrange's method is valuable *because*
it does not care what the coordinates are. The algebra is valuable where you do care.

## What a skeptic can say

A verdict that was written by the defense should let the other side speak. These are the
strongest objections we know.

**"You need a whole volume of mathematics before the first pendulum."** True, if mechanics
is all you want. The investment pays if you also need rotations, projective geometry or
spacetime. For a single course in mechanics, vectors, matrices and a chapter on quaternions
are enough.

**"All of this was known."** Also true. No equation in this volume is new. Ball had the
screws, Noether the symmetries, and Poincaré the equation that Chapter 11 derives. A
language does not make discoveries. It decides how many of them one person can hold at the
same time.

**"The rest of the world writes cross products."** This is the most practical objection.
Papers, libraries and colleagues use $\vec\omega$, $\vec L$ and matrices. You will have to
translate, and translations are the place where signs are lost. Appendix A exists for this
reason.

**"Specialized libraries are faster."** They are. The general type `Multivector` was made
for reading and for testing. The fast types of this library, `Rotor3` and `Bivector3`, are
quaternions and vectors as far as the processor is concerned.

What this volume did *not* test should be said as well. No program runs quaternions or
rotation matrices against rotors. What we say about them is an argument and not a
measurement. We have no measurements of how people learn with one language or the other, and
no comparison on large problems such as robots with fifty joints or bodies that bend.
Whoever claims a victory there needs other evidence than ours.

## At work: three decisions

**A flight simulator.** The state contains positions and attitudes, there are forces that
depend on the velocity, and a run lasts minutes. Use a rotor or a quaternion for the
attitude, and Runge–Kutta or a simple splitting for the step. The formulation is Newton's.
If the team knows quaternions, let it keep them, and take from this volume the habit of
asking in which *plane* something turns.

**A program for the design of linkages.** Users draw rods, joints and springs. The
coordinates change with every drawing, and nobody knows them in advance. Use Lagrange, plain
numbers and automatic differentiation. Use multipliers where the user wants to see the
forces. Geometric algebra may help to compute the positions of the parts. It has no place in
the equations of motion.

**A study of a tumbling asteroid over a million years.** This is the case for everything in
this volume at once: a rotor for the attitude, bivectors for the momentum and the torque,
Hamilton's formulation, and a symmetric splitting. Print the conserved quantities. If the
motion is chaotic, do not believe the calculated attitude after a while, and use only
averages and conserved quantities.

## A rule for your own problems

- The configuration contains **orientations or poses**: use rotors and motors, in any
  formulation.
- **Areas, planes, torques, spin**: use bivectors, and do not convert them into arrows.
- **Phase space**: think in areas. Use $\wedge$, and be suspicious of every length.
- **Plain numbers as coordinates**: use plain numbers and automatic differentiation.
- **Many degrees of freedom**: never store a general multivector. Its size doubles with
  every dimension.
- **Long runs**: choose the step by its structure first and by its order second. Then
  measure, and say what you counted.

## Summary

- Rotors as coordinates, and conserved quantities as geometric objects, are the clear
  successes.
- In phase space, the outer product is enough, and differential forms are leaner. The rigid
  body is the exception.
- Structured integrators keep their promises for long runs. The credit goes to the
  structure, which the algebra makes easy to see.
- For coordinates without geometric meaning, geometric algebra has nothing to add.
- All results were known before. What changes is how much must be remembered to find them
  again.

## Exercises

1. Take the claim whose verdict you trust least, and write the strongest argument against
   our verdict that you can find. Then look for a program that would decide the question.
   *Hint:* a good test can come out either way. Say in advance which result would convince
   you.

2. Choose a chapter from the first part and rewrite its main calculation with cross products
   and matrices. Count the places where you had to remember a convention, in both versions.
   *Hint:* Chapter 2 is a good candidate. Do not forget the conventions of the product order
   and of the signs of rotors.

3. A colleague shows you a new integrator and a table in which it beats Runge–Kutta by a
   factor of a hundred. Which five questions do you ask?
   *Hint:* Chapters 17 and 20. How long was the run, what was counted, how large was the
   step, which quantity was measured, and who chose the problem?

4. Describe the state of these systems, and decide for each part whether it is a number, a
   vector, a bivector or a rotor: a bicycle, a ship at anchor, a compass needle, an electric
   circuit with a coil and a capacitor.
   *Hint:* ask of each part whether its *direction* in space matters. If it does not, it is
   a number.

## What comes next

Volume 3 asks the same question of fields. There the Lagrangian of electromagnetism is the
square of a bivector, and the algebra has its best chance of all, because spacetime does
have a metric, and nature uses it. Volume 4 goes back to the computer, where most of the
work of this volume returns in robots, cameras and learning machines.
