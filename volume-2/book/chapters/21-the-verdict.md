# Chapter 21 · The Verdict

> [!NOTE]
> **Sketch.** This chapter is planned, not written. Its prose is a draft, based on the two
> written pilots (Chapters 11 and 15) and on trial calculations for the others. The verdict
> may change as chapters are written. *Builds on:* everything.

Chapter 1 made five claims and promised to keep score. This chapter does. It contains no new
mathematics. It is written for two kinds of readers: those who have worked through the volume and
want to know what to keep, and those who opened it at the end to find out whether to begin.

The short answer: geometric algebra is a very good language for the mechanics of *things in
space*, in all three formulations. It is a neutral one for the general theory of Lagrange and
Hamilton. And for the geometry of phase space it is a comfortable one, but not the one that fits
best.

**In this chapter you will learn:**

- which of the five claims held, with the evidence;
- where the algebra made no difference;
- where another tool is better, and which one;
- how to decide for a problem of your own.

## The scorecard

| Claim | Verdict | Evidence |
|---|---|---|
| 1. Rotors are good coordinates | supported | Chapters 11, 13 |
| 2. Conserved quantities are the right objects | supported | Chapter 12 |
| 3. Phase space is best described by bivectors | half supported | Chapters 15, 16 |
| 4. The structure survives in programs | supported, with a remark | Chapters 17, 18 |
| 5. It helps in general | refuted | Chapters 9, 13, 14, 19 |

## Rotors are good coordinates

The strongest result of the volume. A rotor has no singular attitudes, its velocity is a bivector
with a direct meaning, and varying it needs one rule, $\delta\Omega = \dot\eta + \eta\times\Omega$.
From there Euler's equations are one line. The comparison is not only with Euler's angles, which are
an easy target. Rotation matrices and quaternions avoid the singularities as well; quaternions *are*
rotors (Volume 1, Chapter 9). What remains as a gain over quaternions is that the same rule works in
the plane, in space, for rigid motions and for spacetime, and that the quantities have a meaning
that can be drawn.

Readers who know Lie groups will recognize the calculation: it is the Euler–Poincaré equation for the
rotation group. Geometric algebra did not discover it. It makes it accessible with the mathematics of
Volume 1.

## Conserved quantities

Angular momentum came out of Noether's theorem as a bivector in one step, and the two symmetries of a
body, from the left and from the right, stayed clearly apart. The square root of an orbit (Chapter 6)
deserves a place here: it is the example where the algebra explains something that otherwise looks
like a trick.

## Phase space

Here the verdict must be careful. The equation $\dot{\mathbf{x}} = I\thinspace \nabla H$ is beautiful and correct,
and it makes three theorems visible: energy, area, brackets. But the only product that carries physical
meaning is the outer one. The lengths and angles of the phase plane are ours, not nature's. Chapter 16
showed that they cancel from every result, and that the balanced algebra $\mathcal{G}(n,n)$ avoids the
arbitrary choice.

Something you must first add and then show to be harmless is not a sign of a perfect fit.
*Differential forms* never introduce it. If you go on to study symplectic geometry, learn forms; you
already know half of them, because $\wedge$ is the same operation. The exception is the rigid body:
on bivectors the bracket $M\cdot(\nabla f\times\nabla g)$ uses the commutator, which belongs to the
geometric product, and there the algebra is at home.

## Programs

Rotor steps conserve angular momentum to rounding, splitting methods keep the energy error bounded,
and the code is short. The remark: the good behavior comes from the *structure* of the steps, not from
the notation. A careful author achieves the same with matrices or quaternions. What the algebra offers
is that the careless version is harder to write.

## In general

For generalized coordinates that are just numbers, the angles of a double pendulum, a charge, the
length of a string, geometric algebra has nothing to say. $L$ is a function, its derivatives come from
dual numbers, and the equations are solved by linear algebra. Trying to force multivectors into such a
problem makes it worse. The same holds for normal modes, where matrices are the right tool, and for
most of the theory of chaos.

This is not a defect. Lagrange's method is valuable *because* it does not care what the coordinates
are. The algebra is valuable where you do care.

## A rule for your own problems

- The configuration contains **orientations or poses**: use rotors and motors, in any formulation.
- **Areas, planes, torques, spin**: use bivectors, and do not convert them into arrows.
- **Phase space**: think in areas; use $\wedge$, and be suspicious of every length.
- **Plain numbers as coordinates**: use plain numbers and automatic differentiation.
- **Many degrees of freedom**: never store a general multivector; its size doubles with every
  dimension.

## What comes next

Volume 3 asks the same question of fields. There the Lagrangian of electromagnetism is the square of
a bivector, and the algebra has its best chance of all, because spacetime does have a metric.

## Open questions

- The table must be filled in from the measurements of Chapter 20, not from memory.
- Ask a reader who prefers differential forms, and one who prefers quaternions, to argue against this
  chapter before it is published.
