# Chapter 16 · Versors: One Formula for Every Motion

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 6, 8, 11 and 13.
> *Library:* new module `versor`. *Programs:* `ch16_exponentials`, `ch16_mirrors`
> (headless).

Chapter 6 found that two mirrors make a rotation. Chapter 8 repeated the discovery in space.
By now you may suspect that this was not about two or three dimensions at all, and you would
be right. In every geometric algebra, a vector is a mirror, and a product of vectors is a
sequence of mirrors, applied with the same sandwich. Such a product is called a **versor**, and
every motion in this course is one: rotations, translations, screws, scalings, and the changes
of speed of special relativity.

What makes one motion differ from another is only how its plane squares. The exponential of a
bivector with a negative square is a rotation. If the square is positive, the same series
gives a boost. If it is zero, the series stops after two terms, and what is left is a
translation. The next three chapters and all of Volume 3 live on these three cases.

**In this chapter you will learn:**

- how a versor acts on vectors, planes and whole multivectors with one formula;
- the theorem of Cartan and Dieudonné: mirrors are enough;
- the vocabulary of versors, unit versors and rotors, and of the groups they form;
- the exponential of a bivector, and its three faces;
- why the sandwich needs a sign, and how to never think about it again.

## One sandwich

For a product of $k$ invertible vectors $V = \mathbf{n}_k \cdots \mathbf{n}_1$ and any
multivector $M$,

$$
M' = V\thinspace \widehat{M}^{(k)}\thinspace V^{-1}
$$

where $\widehat{M}^{(k)}$ is $M$ with its odd grades negated when $k$ is odd. For one mirror
and a vector this is the familiar $-\mathbf{n}\thinspace \mathbf{x}\thinspace \mathbf{n}^{-1}$. The proof that it
is an outermorphism (Chapter 15) and respects every product takes three lines, because
$V^{-1} V = 1$ cancels in the middle. The function `versor::apply` hides the sign.

## Mirrors are enough

In a space of $n$ dimensions without vectors of square zero, every linear map that keeps
lengths is a product of at most $n$ reflections. The proof is an algorithm: find a mirror that
puts the first basis vector in place, then the next. `ch16_mirrors` runs it on random
orthogonal matrices and turns each into a versor. The statement for algebras with null vectors
is true under conditions that the text will state (check).

## Groups with names

Unit versors form the group **Pin**, those with an even number of factors the group **Spin**;
each rotation corresponds to two elements, $R$ and $-R$, as in Chapter 8. The names appear in
every paper; the section explains them in half a page and does not build on them.

## The exponential of a plane

For a bivector whose square is a number $B^2 = -\beta^2$, $0$ or $+\beta^2$:

$$
e^{B} = \cos\beta + \frac{\sin\beta}{\beta}\thinspace B, \qquad e^{B} = 1 + B, \qquad e^{B} = \cosh\beta + \frac{\sinh\beta}{\beta}\thinspace B
$$

All three are the same power series, and one function computes them. In spacetime,

$$
R = e^{\eta\thinspace  \mathbf{e}_1 \mathbf{e}_0 / 2}, \qquad R\thinspace \mathbf{e}_0\thinspace \widetilde{R} = \mathbf{e}_0 \cosh\eta + \mathbf{e}_1 \sinh\eta
$$

turns the time axis of an observer at rest into that of an observer moving along
$\mathbf{e}_1$ with speed $\tanh\eta$, in units of the speed of light. From four dimensions on,
a bivector may square to more than a number; then it splits into two commuting parts, as the
rotation and the translation of a screw will do in Chapter 18.

## At work: three motions, one function

`ch16_exponentials` calls the same `exp` in three algebras and prints a point that goes
around a circle, a point that moves along a line, and a clock that ticks slower. For
**computer science**, the chapter compares the cost of applying a versor to one point and to a
million, where converting it to a matrix first pays off.

## Open questions

- A numerically careful `exp` for all three cases near $B^2 = 0$: series below a threshold, as
  `Rotor3::exp` does, and a test at the threshold.
- A type `Versor<A>` with a private field, like `Rotor3`, or functions on `Multivector<A>`?
  The first documents the invariant; the second keeps the engine small.
- Whether Cartan–Dieudonné gets a proof or only the algorithm and its test.
