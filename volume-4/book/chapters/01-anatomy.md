# Chapter 1 · Anatomy of a Geometric Algebra Library

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Volume 1, Chapters 10 to
> 13 and 22; Appendix B. *Library:* `multivector`. *Programs:* `ch01_baseline` (headless).

The engine of Volume 1 fits on a page. For every pair of nonzero coefficients it finds the
resulting blade with an exclusive or, counts swaps to get the sign, and adds the product in
the right place. That is all a geometric product is, and nobody would ship it. The product
of two motors, which a robot controller computes thousands of times per second, visits
sixteen by sixteen slots to find the few that matter.

Every geometric algebra library is an answer to the question of what to do about that. Some
precompute the signs, some store only the coefficients that can be nonzero, some generate
code, some translate everything into matrices. The answers differ in speed, but also in
compile time, in the errors that the compiler can catch, and in how much of the algebra a
user can still reach. This chapter lays the designs side by side and measures the starting
point, so that the rest of the part can say what each step gained.

**In this chapter you will learn:**

- the four usual ways to represent a multivector: dense, sparse, typed and as a matrix;
- where the time goes in a product, and which part of it is avoidable;
- how to compare two libraries without fooling yourself;
- the baseline of `bladeworks`, which the next three chapters try to beat.

## Counting before measuring

A dense product in an algebra with $n$ basis vectors has $4^n$ pairs of blades: 64 for space,
256 for `Pga3`, 1024 for `Cga3`. In `Pga3` a quarter of them vanish, because both blades
contain $\mathbf{e}_0$ and $\mathbf{e}_0^2 = 0$, which leaves 192. Counting multiplications
is a first estimate, not a prediction: memory, branches and the compiler matter as much.

## Four representations

- *Dense:* an array of $2^n$ numbers, as in Volume 1. Simple, and mostly zeros in practice.
- *Sparse:* a list of (blade, coefficient) pairs. Good for high dimensions and symbolic work,
  bad for small ones, since every product allocates or sorts.
- *Typed:* one type for each useful combination of grades. No stored zeros; many product
  implementations. Chapters 2 and 3.
- *Matrices:* a representation of the algebra, like the Pauli matrices of Volume 1,
  Chapter 9. Reuses fast linear algebra, but hides the grades and stores redundant numbers.

A table will compare them by memory for a motor, products per pair and what the compiler can
check.

## Where the time goes

Take the engine apart: iterating over blades, testing for zero, counting swaps, looking up
squares, adding. Replace the sign computation by a constant table indexed by two bit
patterns, and then make the loop bounds visible to the compiler. Each change is measured on
its own.

## A fair comparison

The same input, the same result to rounding, the same number type; the time for a whole task
(transform a thousand points) instead of a single product; the compile time and the size of
the program reported next to the speed. Appendix B has the method, Appendix A the libraries.

## At work: a baseline

`ch01_baseline` runs four tasks with the engine as Volume 1 left it: composing motors,
transforming points, intersecting planes and one conformal task. The same tasks return at
the end of Chapters 2, 3 and 4.

## Open questions

- The program prints timings, so its output cannot be compared with a snapshot. Print
  operation counts in the checked output and keep timings in a separate table with the
  machine named?
- Which outside library, if any, joins the comparison? It must be maintained and easy to
  build (Appendix A).
- Volume 1, Chapter 22 has already replaced the swap counting by a constant table (module
  `table`) and measured the gain. Start from there, with its numbers as the baseline.
