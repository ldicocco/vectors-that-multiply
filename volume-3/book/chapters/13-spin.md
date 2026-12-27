# Chapter 13 · Spin

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Volume 1, Chapters 8 and 9. *Library:* new module
> `spinor`. *Programs:* `ch13_stern_gerlach`, `ch13_dictionary` (headless).

In 1922 Otto Stern and Walther Gerlach sent silver atoms through an uneven magnetic field
and found two spots where a continuous band was expected. Whatever direction the magnet had,
an atom answered "up" or "down" and nothing in between. The mathematics made for this uses
pairs of complex numbers and three matrices that Wolfgang Pauli wrote down in 1927.

Volume 1, Chapter 9 multiplied those matrices and found the table of $\mathbf{e}_1$,
$\mathbf{e}_2$, $\mathbf{e}_3$. If the matrices are vectors in disguise, what are the
columns they act on? This chapter gives the answer of David Hestenes: even multivectors,
rotors with a length. The translation is exact in both directions, and the program checks it
entry by entry. It is a change of language. The probabilities, and the questions about what
they mean, stay as they were.

**In this chapter you will learn:**

- what the experiment shows, and what a state has to describe;
- how a column of two complex numbers becomes an even element of the algebra of space;
- why the spin direction is a rotated vector, and why half angles appear;
- how to compute probabilities;
- what this reformulation claims, and what it does not.

## Two answers for every direction

The experiment, with magnets in series. After "up along $\mathbf{e}_3$" a second magnet
along $\mathbf{e}_3$ agrees, one along $\mathbf{e}_1$ is a coin toss, and one at the angle
$\theta$ says "up" with probability $\cos^2\frac{\theta}{2}$. Half an angle, once again.

## Columns and rotors

$$
\begin{pmatrix} a_0 + i a_3 \cr  -a_2 + i a_1 \end{pmatrix}
\quad\longleftrightarrow\quad
\psi = a_0 + a_1 I\mathbf{e}_1 + a_2 I\mathbf{e}_2 + a_3 I\mathbf{e}_3
$$

| On columns | On even elements |
|---|---|
| $\hat{\sigma}_k \lvert\psi\rangle$ | $\mathbf{e}_k\thinspace  \psi\thinspace  \mathbf{e}_3$ |
| $i\thinspace  \lvert\psi\rangle$ | $\psi\thinspace  I\mathbf{e}_3$ |
| $\langle\psi\vert\psi\rangle$ | $\psi\widetilde{\psi}$ |

The factor $\mathbf{e}_3$ on the right is where the usual choice of the $z$ axis went. It
keeps the product even. The unit imaginary is no longer a number from outside: it acts as
the bivector $\mathbf{e} _{12}$, from the right.

## Where the arrow points

$$
\mathbf{s} = \psi\thinspace  \mathbf{e}_3\thinspace  \widetilde{\psi}
$$

is the vector of the three expectation values $\langle\hat{\sigma}_k\rangle$. With
$\psi = \sqrt{\rho}\thinspace  R$ it is $\mathbf{e}_3$, turned and scaled. A turn by $2\pi$ gives
$-\psi$ and the same $\mathbf{s}$; experiments with neutrons that interfere with an unturned
partner do see the sign.

## Probabilities

For normalized states, the probability of finding the state $\psi$ "up along $\mathbf{n}$"
is $\frac12(1 + \mathbf{n}\cdot\mathbf{s})$. Vectors suffice for a single measurement; the
spinor is needed for amplitudes that interfere.

## What is claimed, and what is not

The two forms are equivalent for one particle of spin ½. The new one shows the rotation in
the state and needs no matrices. It does not explain why there are two answers, or how one
of them is chosen. For several particles the translation needs more care, and Chapter 14 and
Volume 4, Chapter 14 say why it loses some of its charm.

## At work: a chain of magnets

`ch13_dictionary` checks the table on random states against $2 \times 2$ matrices.
`ch13_stern_gerlach` simulates a chain of magnets with seeded randomness and compares counts
with $\cos^2$.

## Open questions

- Conventions differ in which column corresponds to $I\mathbf{e}_1$ and $I\mathbf{e}_2$.
  Ours is stated in Appendix A.
- How much of the measurement process should a book on algebra discuss? One honest
  paragraph.
