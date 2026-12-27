# Chapter 9 · Least Action

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 1 and 3; Volume 1,
> Chapter 20. *Library:* `dual`, `mechanics`. *Programs:* `ch09_find_the_path`,
> `ch09_double_pendulum` (headless). *See also:* Appendix C.

Throw a ball to a friend, so that it arrives after one second. Of all the ways the ball could
make the trip, along a straight line, in a high arc, with a detour through the garden, it takes
one. Newton explains this moment by moment: at every point gravity bends the path a little.

There is another explanation that looks at the trip as a whole. Give every imaginable path a
score: at each moment, kinetic energy minus potential energy, added up over the time of the
trip. The path that the ball takes is the one whose score does not change, to first order, when
the path is deformed a little. The score is called the **action**, and the principle covers all
of classical mechanics, and more.

**In this chapter you will learn:**

- what the action of a path is, and how to compute it;
- how to find a motion by improving a path, without any equation of motion;
- how the Euler–Lagrange equation follows, and how to use it;
- why any coordinates will do, and what that is worth.

## The score of a path

$$
S = \int_{t_0}^{t_1} L\thinspace dt, \qquad L = T - V .
$$

Cut the time into $n$ intervals and the integral becomes a sum over a list of positions. That
is all a program needs. Compute it for the ball: straight line, arc, wrong arc.

## Letting the computer look

Keep the two ends fixed and move each inner point a little in the direction that lowers the
sum. After enough rounds a parabola appears, although no line of the program mentions falling.
Be careful with the word *least*: over short times the action is a minimum, over long times it
may be a saddle point, and then this naive search fails. "Stationary" is the correct word.

## From the sum to an equation

Moving one inner point $q_k$ changes only two terms of the sum. Setting that change to zero
gives a relation between three neighbors, the *discrete* Euler–Lagrange equation. For
$L = \frac12 m\dot q^2 - V(q)$ it reads

$$
m\thinspace \frac{q_{k+1} - 2q_k + q_{k-1}}{h^2} = -V'(q_k) ,
$$

which is the leapfrog method of Chapter 3. That is no accident, and Chapter 17 builds on it. As
$h$ shrinks the relation becomes

$$
\frac{d}{dt}\frac{\partial L}{\partial\dot q} = \frac{\partial L}{\partial q} .
$$

Appendix C derives the same equation with integrals, the way most books do.

## Any coordinates

The score of a path does not depend on how the path is described. So the equation has the same
form in every coordinate system. Example: polar coordinates for a planet; the centrifugal term
appears by itself.

State the limits here. A coordinate system may have singular points, and the number that a
coordinate stands for need not have a geometric meaning. The freedom is the strength of the
method for hinges and wheels, and it is why geometric algebra has little to add in such cases.

## Derivatives without paper

The partial derivatives of $L$ can be computed by dual numbers. A Lagrangian written as a
generic function over `Real` is then enough to simulate a system. What is missing is
$\ddot q$, which appears inside $\frac{d}{dt}\frac{\partial L}{\partial\dot q}$; for kinetic
energies quadratic in $\dot q$ this is a small linear system for the accelerations.

## At work: a path found, a machine derived

`ch09_find_the_path` prints the score and the greatest deviation from the exact parabola after
every hundred rounds. `ch09_double_pendulum` takes the Lagrangian of a double pendulum, two lines,
and simulates it without a formula for the accelerations; the constancy of the energy is the
test.

## Open questions

- Second derivatives are needed for the linear system. Nested dual numbers, differences, or a
  second dual type in the library?
- Gradient descent on the action converges slowly for many points. Use Newton's method on the
  tridiagonal system, or accept a small $n$?
