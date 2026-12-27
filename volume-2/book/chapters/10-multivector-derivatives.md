# Chapter 10 · Derivatives by Multivectors

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 9; Volume 1,
> Chapters 13 and 20. *Library:* `multivector`, `space`. *Programs:* `ch10_rules` (headless).

The Euler–Lagrange equation asks for $\partial L/\partial\dot q$, the slope of $L$ when one
coordinate changes. If the state of a body is a rotor, we would like to write
$\partial L/\partial\dot R$ and mean it: the slope with respect to a whole multivector, not with
respect to its four components one after the other.

Such a derivative exists, it is easy to define, and four or five rules cover everything this
volume needs. This chapter is the toolbox, and a short one. If you want to see first what the
tools are for, read Chapter 11 and come back.

**In this chapter you will learn:**

- what it means to differentiate a number by a multivector;
- the rules for the products that occur in Lagrangians;
- how to test such a rule numerically, in any algebra;
- why signs change between two common definitions.

## A slope for every direction

Let $f(X)$ be a number that depends on a multivector $X$. Change $X$ by a small $dX$. The change
of $f$ depends linearly on $dX$, and every linear, number-valued function of $dX$ can be written
as a scalar product with a fixed multivector. That multivector is the derivative:

$$
df = \langle\thinspace  dX\enspace \partial_X f\thinspace \rangle .
$$

If $X$ is known to be a vector, or a bivector, or even, so is the derivative: only the grades
that $dX$ can have are determined.

## The rules

With $A$ and $B$ constant:

| $f(X)$ | $\partial_X f$ |
|---|---|
| $\langle X A\rangle$ | $A$ |
| $\langle\widetilde{X} A\rangle$ | $\widetilde{A}$ |
| $\langle X\widetilde{X}\rangle$ | $2\widetilde{X}$ |
| $\langle X A\widetilde{X} B\rangle$ | $A\widetilde{X}B + \widetilde{A}\widetilde{X}\widetilde{B}$ |

All of them follow from three facts: the scalar part is linear, it does not change when factors
are rotated cyclically, $\langle ABC\rangle = \langle CAB\rangle$, and it does not change under
reversal. Prove the last rule in full as the example.

> [!WARNING]
> For a bivector $\Omega$, this definition gives $\partial _\Omega\langle\Omega^2\rangle = 2\Omega$,
> while the *positive* product of bivectors is $\Omega\cdot\Omega = -\langle\Omega^2\rangle$. The
> angular momentum is $M = \mathcal{I}(\Omega)$ if slopes are measured with the positive product,
> and $-M$ with the definition above. Chapter 11 uses the positive product for bivectors, and
> says so.

## The derivative with respect to a rotor's velocity

The most important example. With $\Omega_B = -2\widetilde{R}\dot R$ and the kinetic energy
$L = \frac12\thinspace \Omega_B\cdot\mathcal{I}(\Omega_B)$, the rules give

$$
\frac{\partial L}{\partial\dot R} = 2\thinspace M\widetilde{R}, \qquad
\frac{\partial L}{\partial R} = -2\thinspace M\thinspace \widetilde{\dot R} .
$$

The momentum that belongs to a rotor is the angular momentum, wrapped in the rotor.

## Checking a rule

Differences in a random direction: compare $(f(X + \varepsilon D) - f(X - \varepsilon D))/2\varepsilon$
with $\langle D\thinspace \partial_X f\rangle$. Ten lines, valid for every rule and every algebra; with
dual numbers as the scalar type the check is exact up to rounding. All formulas of this chapter
passed it.

## The derivative by a vector is ∇

If $X$ is a position, $\partial_X$ is the vector derivative of Volume 1, Chapter 21, and
$\nabla\mathbf{x}^2 = 2\mathbf{x}$. For computer science: matrix calculus as used in machine
learning is the same idea with the trace in the place of the scalar part, and the same
confusion about transposes occurs there.

## At work: a table of rules, tested

`ch10_rules` checks each row of the table in $\mathcal{G}(3,0,0)$ and $\mathcal{G}(3,0,1)$ and
prints the deviations. In the degenerate algebra some components of the derivative are not
determined, because the scalar product cannot see them; the program shows which.

## Open questions

- In $\mathcal{G}(3,0,1)$ the definition needs a dual basis and not the scalar product. Explain
  here, or avoid the case until Chapter 13?
- Is a general `gradient` for functions of multivectors worth adding to the library?
