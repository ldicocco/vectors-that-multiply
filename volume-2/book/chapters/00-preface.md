# Preface

Volume 1 built an algebra in which vectors can be multiplied, and a library that computes
with it. Rotations became products, planes became numbers of a new kind, and formulas that
usually need a coordinate system stopped needing one. All of that was geometry.

This volume is about motion. It follows the three great formulations of classical mechanics
in their historical order. **Newton** asks which forces act on a body, and steps through
time. **Lagrange** asks which whole path makes a single number, the action, stationary.
**Hamilton** puts position and momentum on an equal footing and lets one function, the
energy, generate the motion.

## The question

It is easy to see why a geometric algebra should help with torque, spinning tops and
orbits. It is much less clear that it should help Lagrange and Hamilton. Their methods were
invented to get *away* from geometry: any numbers that describe the state of a system will
do as coordinates, and the same equations hold for all of them. What can an algebra of
lengths, angles and planes add to a theory that is proud of not needing any?

That is the question of this volume. The first chapter turns it into claims that can be
tested, the last one keeps score. Do not expect advertising. In some places the algebra
turns a page of calculation into a line; in others it changes nothing; and in a few it is
the wrong tool, and the text says which one is better.

## Who this volume is for

You should know the material of Volume 1, Parts I to III: the geometric product, rotors in
the plane and in space, and the general multivectors of the library. Chapter 8 also needs
the rigid motions of Volume 1, Chapter 18, and several chapters compute derivatives with
the dual numbers of Volume 1, Chapter 20, which the text introduces again in a few lines.

From physics you need what high school teaches about forces, energy and momentum. You do
**not** need any previous contact with Lagrangian or Hamiltonian mechanics: Chapters 9 and
15 start from zero. Derivatives of functions of one variable are assumed; partial
derivatives are explained where they first appear.

## How the volume is organized

**Part I, Newton** (Chapters 1 to 8), covers turning frames, numerical integration, angular
momentum, orbits, rigid bodies and screws.

**Part II, Lagrange** (Chapters 9 to 14), develops the principle of least action, derivatives
with respect to multivectors, Lagrangians whose coordinate is a rotor, conservation laws,
constraints and small oscillations.

**Part III, Hamilton** (Chapters 15 to 19), covers phase space, Poisson brackets, integrators
that respect the structure of phase space, the rigid body once more, and chaos.

**Part IV** (Chapters 20 and 21) puts the three methods to work on one satellite and answers
the question.

## What is written, and what is not

The volume is being written in the open. Two chapters came first, because the project
depended on them: Chapter 11, *Lagrangians with Rotors*, and Chapter 15, *Phase Space Is a
Plane*. If geometric algebra had failed there, this volume would have been a different one.
Appendix A collects their formulas.

> [!NOTE]
> The programs of both chapters are complete and in `code/examples/`. The text of the two
> chapters and of Appendix A is being written and is not in this edition yet.

The other chapters are **sketches**, and each says so in a box at its top. A sketch has a
draft of its opening, the order of its sections, the formulas it will prove and a list of
open questions. The formulas were checked with small programs before they were written
down; the ones still to be checked are marked "(check)".

Chapter 15 needs only the plane, from Volume 1, Part I.
Chapter 11 needs rotors in space, and the sketches of Chapters 7 and 9 as an introduction.
