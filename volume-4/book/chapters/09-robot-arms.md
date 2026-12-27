# Chapter 9 · Robot Arms

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 8;
> Volume 1, Chapter 18; helpful: Volume 2, Chapter 8. *Library:* new module `linkage`.
> *Programs:* `ch09_reach`, `ch09_payload` (headless); a viewer scene.

An industrial arm with six joints is a chain of six hinges. Each hinge is a line in space,
and turning the joint turns everything after it about that line. Robotics textbooks describe
the chain with a frame on every link and four parameters per joint, and beginners spend
their first week finding out which axis is which.

With motors the chain is a product. Write down the six lines, as they lie when the arm is in
its home position, and multiply six exponentials. This is known in robotics as the product of
exponentials, usually written with matrices, and it owes nothing to geometric algebra. What
the algebra adds is that the axes, the motions, the velocities and the forces are all of one
kind and can be read as lines.

**In this chapter you will learn:**

- how to describe an arm by its joint axes and nothing else;
- why the columns of the Jacobian are lines;
- how to solve for the joint angles that reach a pose;
- how to compute the torques that hold a payload.

## Forward: a product of motors

With axes $L_1, \dots, L_n$ (unit lines) in the home position and the tool at $M_0$,

$$
M(\theta) = e^{-\theta_1 L_1/2}\thinspace  e^{-\theta_2 L_2/2} \cdots e^{-\theta_n L_n/2}\thinspace  M_0 .
$$

Sliding joints use a line at infinity, and the formula does not change.

## The Jacobian as a list of lines

When joint $i$ turns, the tool turns about the *current* position of that axis,
$L_i' = P_i L_i \widetilde{P_i}$, where $P_i$ is the product of the first $i - 1$ motors. The
velocity of the tool is the bivector $\Omega = \sum_i \dot\theta_i L_i'$. Those lines are the
columns of the Jacobian. An arm is in a singular position when its lines are linearly
dependent, which one can often see: two axes that coincide, or three that lie in a plane and
meet in a point.

## Inverse: from pose to angles

The pose error is a logarithm, $\log(M _{\text{goal}} \widetilde{M})$. A step solves a small
linear system for the joint angles, with damping near singular positions. Then the closed
solution for the common case of three wrist axes that meet in a point.

## Forces and torques

A force acting along a line is that line, scaled. The torque it puts on a joint is a pairing
of the force line with the joint axis. The recursion of Newton and Euler runs outward for the
velocities and inward for the forces, with the rigid body of Volume 2, Chapter 8.

## At work: reach and payload

`ch09_reach` solves for poses across a workspace and reports where the solver fails.
`ch09_payload` computes the holding torques of a loaded arm and checks them against the
change of potential energy.

## Open questions

- A published arm geometry with an open license, or an invented one? An invented one avoids
  the question.
- The pairing of force and velocity needs the dual in `Pga3`. Fix the convention together
  with Volume 2, Chapter 8.
- The library *gafro* covers this ground in C++ (Appendix A): a candidate for comparison.
