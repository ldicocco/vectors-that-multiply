# Chapter 10 · Finding a Pose

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 6 and 8;
> Volume 1, Chapters 8 and 15. *Library:* new module `fit`. *Programs:*
> `ch10_star_tracker`, `ch10_hand_eye` (headless).

A satellite photographs the sky and recognizes a dozen stars. In its own frame it knows the
directions in which it saw them; from a catalog it knows the directions in which they really
are. Which rotation takes one set to the other? No rotation does so exactly, because every
measurement has an error, so the question is which one does it best.

The same problem appears when two laser scans are to be laid on top of each other, or when a
camera is bolted to a robot and nobody knows precisely how. Grace Wahba posed it for
satellites in 1965. It has a beautiful answer: the error is a quadratic function of the
rotor, so the best rotor is an eigenvector.

**In this chapter you will learn:**

- how to find the best rotation between two sets of directions;
- why four coefficients with a quadratic error are easier than nine with constraints;
- how to align two point clouds when nobody says which point belongs to which;
- how to average rotations, and calibrate a camera on a robot.

## The best rotor

Given pairs $\mathbf{x}_i \to \mathbf{y}_i$ with weights $w_i$, the squared error of a
rotor is

$$
\sum_i w_i \lVert \mathbf{y}_i - R\thinspace \mathbf{x}_i\widetilde{R} \rVert^2 = c - 2 \sum_i w_i \langle \mathbf{y}_i R\thinspace  \mathbf{x}_i \widetilde{R} \rangle ,
$$

where $c$ does not depend on $R$. The sum on the right is a quadratic form in the four
coefficients of $R$. Under the condition $R\widetilde{R} = 1$ it is largest for the
eigenvector of a symmetric 4×4 matrix that belongs to the largest eigenvalue. In attitude
control this is known as Davenport's q-method. The chapter builds the matrix by evaluating
the form on basis elements and finds the eigenvector by iteration.

## Adding the translation

Subtract the centers of the two sets, find the rotation, then the shift: the problem for
rigid motions splits. When are two directions enough, and what does the gap between the
largest eigenvalues say about the certainty of the answer?

## Unknown pairs

Iterative closest point: guess pairs by proximity, solve, repeat. Where it converges to a
wrong answer, and how trimming outliers helps.

## Averages

The mean of several rotors: an eigenvector again if one measures distances between the
coefficients, or an iteration with logarithms if one measures angles. For nearby rotations
the two barely differ.

## A camera on a robot

The hand moves by $A_i$, the camera sees the motion $B_i$, and the unknown mounting $X$
satisfies $A_i X = X B_i$. For motors this equation is linear in $X$, up to the sign of each
pair, and at least two motions with different axes are needed.

## At work: stars and brackets

`ch10_star_tracker` recovers an attitude from noisy synthetic star directions and compares
the error with its prediction. `ch10_hand_eye` recovers a camera mounting.

## Open questions

- Verify the title and year of Wahba's problem before citing it in the text.
- The eigenvalue iteration: plain power iteration converges slowly when two eigenvalues are
  close, and needs a shift. Jacobi's method on a 4×4 matrix is short and safe.
- How does the matrix method with a singular value decomposition compare in accuracy?
