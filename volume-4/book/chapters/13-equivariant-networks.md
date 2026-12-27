# Chapter 13 · Networks That Respect Geometry

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 12;
> Volume 1, Chapters 12, 13 and 18. *Library:* new crate `equivariant`. *Programs:*
> `ch13_symmetry`, `ch13_inertia_net` (headless).

Turn a molecule, and its energy stays the same. Turn a crane, and the force on its hook turns
with it. A neural network that is to predict such quantities does not know this. It can
learn it, from many examples in many positions, and it will learn it only approximately.

The alternative is to build the network from operations that respect rotations in the first
place. Geometric algebra has a supply of them, because every one of its products has the
property. Several published architectures use this. It is one way among others: tensors and
spherical harmonics, or plain networks fed with distances and angles, solve the same problem,
and which is best depends on the task. The chapter builds a small network to show the idea,
not to win a benchmark.

**In this chapter you will learn:**

- what invariant and equivariant mean, and how to test for them;
- why the products of the algebra are safe building blocks;
- which linear layers are allowed, and why there are so few;
- how to train a tiny network without a framework.

## The property

A function $f$ is equivariant when moving the input moves the output:

$$
f(R X \widetilde{R}) = R\thinspace  f(X)\thinspace  \widetilde{R} .
$$

The geometric product has it, because the inner $\widetilde{R} R$ cancels. So have the outer
product, the contractions, the reverse and the parts of each grade. Any function put
together from them has it too. Multiplying a multivector coefficient by coefficient, or
applying a nonlinear function to each coefficient, does not.

## Layers

*Linear:* one weight per grade, $\sum_k w_k \langle X \rangle_k$. For space with rotations and
reflections that is everything there is; in `Pga3`, multiplying by $\mathbf{e}_0$ adds a few
more. *Bilinear:* the geometric product of two linear combinations. *Nonlinear:* scale a
multivector by a function of its invariant part. A whole network is a chain of these.

## What has been published

- Johannes Brandstetter, Rianne van den Berg, Max Welling and Jayesh K. Gupta, *Clifford
  Neural Layers for PDE Modeling* (2023);
- David Ruhe, Johannes Brandstetter and Patrick Forré, *Clifford Group Equivariant Neural
  Networks* (2023);
- Johann Brehmer, Pim de Haan, Sönke Behrends and Taco Cohen, *Geometric Algebra Transformer*
  (2023).

The section will say what each does and on which tasks it was compared, with the authors'
own results and without ranking them.

## The price

More computation per layer than an ordinary network of the same size, restricted
nonlinearities, and no benefit where the problem has a preferred direction, such as gravity,
unless that direction is given as an input. Data augmentation, showing a plain network many
turned copies, is the baseline to beat.

## At work: learning a moment of inertia

`ch13_symmetry` tests layers for the property on random rotors. `ch13_inertia_net` learns to
predict the angular momentum of a few point masses from positions and velocities, next to a
plain network of similar size, and reports both errors on turned inputs.

## Open questions

- The claim that the listed linear layers are complete holds for rotations *and* reflections;
  for rotations alone, products with the volume element are allowed as well (check, with the
  proof in Brehmer et al.).
- Training needs reverse-mode derivatives. Write a small tape, or use a framework?
- If the plain network wins on this task, the chapter reports that.
