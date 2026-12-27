# Chapter 12 · Symmetry and Conservation

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 9 to 11.
> *Library:* `mechanics`, `space`. *Programs:* `ch12_noether`, `ch12_broken` (headless).

Energy, momentum and angular momentum are conserved. In Newton's mechanics these are three
separate discoveries, each with its own proof. In 1918 Emmy Noether showed that they are one.
Whenever the action does not change under a continuous family of transformations, something is
conserved, and there is a recipe for finding out what.

The laws of physics are the same here as over there: momentum. The same in every direction:
angular momentum. The same today as tomorrow: energy. This chapter gives the recipe and uses it
with vectors and bivectors as the parameters, so that a whole conserved vector or a whole
conserved plane comes out of a single calculation.

**In this chapter you will learn:**

- Noether's theorem for mechanics, with its proof;
- why translations give a vector and rotations a bivector;
- the two different symmetries of a spinning body;
- how much of a conservation law survives in a simulation.

## The theorem

Suppose the change $\delta\mathbf{x} = \varepsilon\thinspace \mathbf{k}(\mathbf{x})$ leaves $L$ unchanged to
first order. Then along every actual motion the number

$$
\frac{\partial L}{\partial\dot{\mathbf{x}}}\cdot\mathbf{k}(\mathbf{x})
$$

is constant. The proof is one line: its time derivative is $\delta L/\varepsilon$, by the
Euler–Lagrange equation.

## Translations

For $\mathbf{k} = \mathbf{a}$, any constant vector, $\mathbf{p}\cdot\mathbf{a}$ is constant. If this
holds for every $\mathbf{a}$, the vector $\mathbf{p}$ is constant.

## Rotations

Turn space in the plane $B$. To first order $\mathbf{x}$ changes by $\mathbf{x}\rfloor B$, and

$$
\mathbf{p}\cdot(\mathbf{x}\rfloor B) = B\cdot(\mathbf{x}\wedge\mathbf{p}) .
$$

(The dot between bivectors is the positive product, `Bivector3::inner`.) If this is constant for
every plane $B$, the bivector $L = \mathbf{x}\wedge\mathbf{p}$ is constant. If the system is
symmetric only about the vertical, only the horizontal part of $L$ is. The parameter of the
symmetry and the conserved quantity are objects of the same kind: that is the second claim of
Chapter 1.

## Time

If $L$ does not mention the time, $\mathbf{p}\cdot\dot{\mathbf{x}} - L$ is constant. It is the
energy, and Chapter 15 will call it $H$.

## A body has two symmetries

A rotor can be multiplied from two sides. From the left, $R \mapsto e^{-\varepsilon B/2}R$ turns
space; a free body has this symmetry, and the angular momentum in space, $R\thinspace M\thinspace \widetilde{R}$, is
conserved. From the right, $R \mapsto R\thinspace e^{-\varepsilon B/2}$ turns the body in its own frame. This
is a symmetry only if the body does not change: for a body with two equal moments of inertia, the
part of $M$ in the plane of symmetry is conserved. With angles the two are hard to tell apart.

## The hidden symmetry of an orbit

The eccentricity vector of Chapter 5 is conserved as well. It belongs to no visible symmetry of
space. In the variables of Chapter 6, where the orbit is an oscillator in four dimensions, it
does: the oscillator can be rotated in all of its planes. Draft carefully, without group theory.

## Symmetry in a program

A leapfrog step for a central force conserves $\mathbf{x}\wedge\mathbf{p}$ up to rounding,
because kicks and drifts are both parallel to something that cancels in the outer product. The
general statement: if the discrete action of Chapter 9 has the symmetry, its motions have the
conservation law. Runge–Kutta methods do not come with this guarantee.

## At work: symmetric, and slightly broken

`ch12_noether` prints momentum, angular momentum and energy for three bodies attracting each
other, with `rk4_step` and leapfrog. `ch12_broken` tilts the symmetry a little, a slightly flat
planet, and prints which part of $L$ still holds and how fast the rest moves.

## Open questions

- Symmetries that change $L$ by a total derivative (Galilean boosts) need an extension of the
  theorem. Include it for the center of mass?
- How far can the hidden symmetry go at this level? The minimum is a numerical demonstration.
