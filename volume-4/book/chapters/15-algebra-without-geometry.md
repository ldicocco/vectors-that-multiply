# Chapter 15 · Algebra without Geometry

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Volume 1, Chapters 10 and
> 13; for one section, Chapter 14. *Library:* `blade`, new module `strings`. *Programs:*
> `ch15_stabilizer`, `ch15_spatter` (headless).

Chapter 10 of Volume 1 made a small discovery on the way to the engine: a basis blade is a
row of bits, and multiplying two of them is an exclusive or, with a sign from counting swaps.
Nothing in that sentence mentions length, angle or space.

The same machine turns up wherever things either commute or anticommute. Errors in a quantum
computer do. So do the operators that create and remove electrons. A branch of machine
learning binds symbols together with an exclusive or, without the sign. This chapter collects
three such places. In none of them is geometric algebra the standard language, and it does
not need to be. The point is that code you have already written and tested fits.

**In this chapter you will learn:**

- how the operators of quantum error correction are stored in bits;
- why circuits made of certain gates can be simulated quickly;
- how electrons are described with anticommuting operators;
- how long random blades can store simple facts.

## Pauli strings

A Pauli string assigns I, X, Y or Z to each qubit. Store it as two bit rows, $x$ and $z$. The
product of two strings is again an exclusive or, up to a power of $i$, and two strings
commute exactly when $x \cdot z' + z \cdot x'$ is even. Compare with blades: two blades of
grades $r$ and $s$ that share $c$ vectors commute exactly when $rs - c$ is even.

## Codes that catch errors

A stabilizer code is a set of commuting strings that leave the encoded state alone. An error
that anticommutes with one of them flips a measured sign, and the pattern of flips says what
to repair. Gates that map strings to strings can be simulated by updating bits: Scott
Aaronson and Daniel Gottesman, *Improved Simulation of Stabilizer Circuits* (2004). The
five-qubit code fits on a page.

## Electrons

Operators $\gamma_1, \dots, \gamma _{2n}$ with $\gamma_i^2 = 1$ that anticommute with each
other are basis vectors of $\mathcal{G}(2n,0,0)$. The Jordan–Wigner transformation writes them
as Pauli strings, $\gamma _{2j-1} = Z_1 \cdots Z _{j-1} X_j$ and
$\gamma _{2j} = Z_1 \cdots Z _{j-1} Y_j$. The row of Z's is the swap count of Volume 1.

## Facts in long vectors

Hyperdimensional computing represents concepts by random rows of thousands of bits. Binding
two of them is an exclusive or, bundling is a majority vote, and a noisy result is recognized
by comparing it with a list. With signs added, binding becomes the product of blades: Diederik
Aerts, Marek Czachor and Bart De Moor, *On Geometric Algebra Representation of Binary Spatter
Codes* (2006). Whether the sign helps in practice is an open question that the program can
illustrate, not settle.

## At work: repair and recall

`ch15_stabilizer` introduces every single error into the five-qubit code and repairs it.
`ch15_spatter` stores a small table of instruments and their properties in one long vector and
measures how often recall fails as the table grows.

## Open questions

- `Blade` has 32 bits. Long strings need a type with several words; is it generic over the
  length, or a separate type?
- Track the powers of $i$ in Pauli products carefully, with an exact test against small
  matrices.
