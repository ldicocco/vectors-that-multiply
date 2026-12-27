# Chapter 14 · Qubits

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Volume 1, Chapters 8, 9
> and 12; helpful: Volume 3, Chapters 13 and 14. *Library:* new module `qubit`.
> *Programs:* `ch14_bloch`, `ch14_teleport` (headless).

The state of a qubit is usually written as two complex numbers. Take away what cannot be
observed, and a point on a sphere is left. Gates turn the sphere. If that reminds you of
Chapter 8 of Volume 1, it should: a gate on one qubit is a rotor, and the famous fact that a
full turn changes the sign of the state is the sign of $-R$.

For one qubit, then, geometric algebra is a pleasant and concrete language. For several
qubits the picture fades. The number of coefficients doubles with every qubit whatever they
are called, there is no sphere to look at, and the usual state vector is the simpler tool.
The chapter goes as far as the pictures go and says where they end.

**In this chapter you will learn:**

- how a qubit's state and its gates become rotors;
- what a measurement is in this language;
- how several qubits are described, and why no notation makes them cheap;
- what quantum computing people use instead, and why.

## One qubit

Let the even elements of the algebra of space stand for states: $1$ for $|0\rangle$ and
$-\mathbf{e} _{31}$ for $|1\rangle$, up to convention (check). A normalized state is a rotor
$\psi$, and the point on the sphere is

$$
\mathbf{s} = \psi\thinspace  \mathbf{e}_3\thinspace  \widetilde{\psi} .
$$

The complex factor $e^{i\varphi}$ in front of a state becomes multiplication by a rotor of the
plane $\mathbf{e} _{12}$ *from the right*. It turns $\mathbf{e}_3$ into itself, which is why it
cannot be observed. The imaginary unit of the textbook has become a plane.

## Gates

A gate multiplies from the left. The phase gate is a turn in the plane $\mathbf{e} _{12}$; the
X gate is a half turn in $\mathbf{e} _{23}$; the Hadamard gate is a half turn about the
direction halfway between $\mathbf{e}_1$ and $\mathbf{e}_3$, all up to an unobservable factor.
A sequence of gates is a product of rotors. Turns by any
angle about just two different axes generate every turn, which is Volume 1's composition of
rotors put to work.

## Measuring

The probability of the result 0 is $\frac12(1 + \mathbf{s}\cdot\mathbf{e}_3)$. This rule is
physics, and the algebra does not explain it any better than the usual formulation.

## Several qubits

One copy of the algebra for each qubit, with all right-hand planes identified so that there
is a single imaginary unit. The state of $n$ qubits then has $2^n$ complex coefficients, or
$2^{n+1}$ real ones, exactly as before. Entangled states are those that are not products of
rotors. The section shows a Bell pair in both notations and lets the reader judge.

## At work: from a turn to teleportation

`ch14_bloch` follows a state through a sequence of gates in both descriptions and checks that
all probabilities agree. `ch14_teleport` runs quantum teleportation on a plain state vector,
the tool the chapter recommends for it.

## Open questions

- Fix the correspondence of states with a test against the Pauli matrices of Volume 1,
  Chapter 9, and use the same convention as Volume 3, Chapter 13.
- Is the multi-qubit construction worth its space, if the conclusion is not to use it? A
  page may do.
