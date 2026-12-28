# Algebra without Geometry

Chapter 10 of Volume 1 made a small discovery on the way to the engine. A basis blade is a row
of bits, and the product of two blades is an exclusive or, with a sign that comes from
counting swaps. Nothing in that sentence mentions length, angle or space.

The same machine turns up wherever things either commute or anticommute. The errors in a
quantum computer do. So do the operations that add and remove electrons. And a branch of
machine learning binds concepts together with an exclusive or, without the sign. This chapter
visits these three places. In none of them is geometric algebra the standard language, and it
does not need to be. The point is that you already know how the machine works.

**In this chapter you will learn:**

- how the operations on many qubits are stored in two rows of bits;
- how a code finds an error without looking at the data;
- why some circuits with a hundred qubits can be simulated on any computer;
- how electrons on a chain of atoms become a rotor in many dimensions, and when they do not;
- how a table of facts fits into one long row of bits, and what this is worth.

## Strings of letters

In the last chapter, X, Y and Z were half turns about the three axes. As elements of the
algebra, take the axes themselves. X is $\mathbf{e}_1$, Y is $\mathbf{e}_2$ and Z is
$\mathbf{e}_3$. They square to 1, and different ones anticommute. For the product of all
three, the books write $XYZ = i$. This is our $I$, the unit volume.

For several qubits, write one letter for each of them, and I for a qubit to which nothing
happens. (Here, the letter I is the number 1, and not the unit volume. Both names are too old
to change.) XZZXI is an operation on five qubits. It is called a *Pauli string*.

How do we store such a string? Y is $i$ times XZ. So X and Z are enough, and each letter needs
two bits: is there an X, and is there a Z?

```rust
{{#include ../../../bladeworks/src/strings.rs:string}}
```

Compare this with the product of blades. The letters are combined by exclusive or, since
$X^2 = Z^2 = 1$. The sign comes from the Z's of the left factor that have to pass an X of the
right one. It is the same idea with a different count. Letters on different qubits always
commute, and so only the pairs on the *same* qubit matter.

Two strings either commute or anticommute. There is nothing in between. Look at each qubit.
If the letters are equal, or if one of them is I, they commute. If they are different, there is
a factor $-1$. An even number of such places makes the strings commute, and an odd number
makes them anticommute. For blades of the grades $r$ and $s$ with $c$ vectors in common, the
rule was that $rs - c$ is even. You found it in an exercise of Volume 1, Chapter 10.

This yes-or-no is all we need for the next section.

## A code that catches errors

Qubits are delicate. A bit of heat, or a pulse that is slightly wrong, and the state is
damaged. An ordinary computer would store each bit three times and take the majority. With
qubits, this is not possible. One cannot copy an unknown state, as we have seen with
teleportation, and looking at it destroys it.

The way out is to ask questions that say nothing about the data. Take these four strings:

```rust
{{#include ../../code/examples/ch15_stabilizer.rs:code}}
```

They commute with each other. So there are states that *all* four leave as they are. Five
qubits have $2^5 = 32$ dimensions, and each of the four conditions halves them. Two
dimensions remain. Two dimensions are the space of one qubit. We store our one qubit there,
spread over all five.

Now an error happens, for instance Y on the third qubit. What do the four strings say about the
damaged state? Let $S$ be one of them, and $E$ the error. If they commute, then
$S E \psi = E S \psi = E\psi$, and the string still has the value 1. If they anticommute, then
$S E \psi = -E\psi$, and the value has changed to $-1$. So the four values show which strings
anticommute with the error:

![The error Y on the third qubit meets a different letter in three of the four strings. These three change their answer.](../images/ch15-answers.svg)

The answers depend on the error only, and not on the state $\psi$. We learn what has happened
to the qubit, and nothing about what it contains. That is why the question does no damage.

Does each error have its own pattern? The program goes through all of them:

```rust
{{#include ../../code/examples/ch15_stabilizer.rs:table}}
```

```text
{{#include ../../code/output/ch15_stabilizer.txt:1:17}}
```

Four answers have 16 possible patterns. There are 15 errors on a single qubit, and one case
without any error. It fits exactly. No code with fewer than five qubits can repair every error
on one qubit. This one was found in 1996.

One question remains. Real errors are not letters. A pulse that is a bit too strong turns a
qubit by a small angle, and the small angle may have any value. But we know what a turn is: a
rotor $s + B$, a number and a bivector. The number is no error at all, and the bivector is a
sum of X, Y and Z. **Every error on a qubit is a sum of the four letters.** Asking the
questions forces the state to decide for one of them. Then the error is a letter, and can be
repaired as one.

## At work: does it help?

The code repairs one error among five qubits. But five qubits also have more errors than one.
With two of them, the pattern points to a wrong repair. So is it better to have five qubits
with this protection, or one without?

```rust
{{#include ../../code/examples/ch15_stabilizer.rs:noise}}
```

```text
{{#include ../../code/output/ch15_stabilizer.txt:19:23}}
```

It depends on the quality of the qubits. If each is hit with a probability of 20%, the code
makes everything worse. At 1%, the error is more than ten times rarer than without it. You can
check the last line by hand. There are 10 pairs of qubits with 9 combinations of letters. Each
of these 90 errors has the probability $(p/3)^2$, and all of them are repaired wrongly. This
makes $10p^2$, or 0.1% for $p = 0.01$. The square is the important part. **Qubits that are
ten times better make the protected qubit a hundred times better.**

The program is too optimistic in one respect. It asks the four questions without any mistake.
In a machine, the questions themselves consist of gates with errors. This moves the limit from
which a code helps to much smaller values. Real machines therefore use other codes, with many
more qubits, in which each question involves only a few neighbors. But they work with strings
and patterns in the same way.

## A hundred qubits in a few kilobytes

We have never written down the state of the five qubits. The strings that leave it alone were
enough. This works for many states. Three examples: the qubit 0 is the state that Z leaves
alone. The state that H makes from it is left alone by X. And for the entangled pair of the
last chapter, it is XX and ZZ. For $n$ qubits, $n$ such strings determine the state.

What does a gate do to the strings? If $S$ leaves $\psi$ alone and the gate is $G$, then
$G S G^{-1}$ leaves $G\psi$ alone. It is the sandwich again, and here it acts on strings:

```rust
{{#include ../../../bladeworks/src/strings.rs:gates}}
```

A gate changes a few bits in each string. To measure, one compares strings:

```rust
{{#include ../../../bladeworks/src/strings.rs:stabilizer}}
```

With this, a hundred entangled qubits are no problem:

```rust
{{#include ../../code/examples/ch15_stabilizer.rs:hundred}}
```

```text
{{#include ../../code/output/ch15_stabilizer.txt:25:28}}
```

The first answer is random, and all the others agree with it. A list of amplitudes would have
needed $2^{100}$ of them. No computer will ever store this.

The last chapter said that no notation removes the $2^n$ amplitudes. How does this fit
together? The answer is in the picture of the arrows. H exchanges the axes $\mathbf{e}_1$ and
$\mathbf{e}_3$. S takes $\mathbf{e}_1$ to $\mathbf{e}_2$. These gates map axes to axes. For one
qubit, they generate exactly the 24 rotations of a cube. So a letter becomes a letter, and a
string becomes *one* string. But T turns by 45°, and $\mathbf{e}_1$ lands in the middle between
two axes. X becomes a sum of X and Y, and the string becomes a sum of two strings. Every
further T can double their number, and soon there are too many again.

The gates that map strings to strings are called *Clifford gates*, after the same William
Clifford. They can be simulated quickly, however entangled the state is. This is known as the
theorem of Gottesman and Knill. So entanglement alone does not make a quantum computer
powerful. One needs at least one gate that is not in the cube.

For real work, there is a better way to measure than ours. If the answer is already certain,
our program has to combine strings until it finds it. Scott Aaronson and Daniel Gottesman keep
a second list of strings that makes this step unnecessary. Their paper *Improved Simulation of
Stabilizer Circuits* (2004) is well written, and after this section you can read it.

## Electrons

Strings and blades are similar. Are they the same? Let us count. For $n$ qubits there are
$4^n$ strings, if one ignores the factor in front. An algebra with $2n$ basis vectors has
$2^{2n}$ blades. That is the same number.

And there is a translation. We need $2n$ strings that square to 1 and all anticommute with each
other. Pascual Jordan and Eugene Wigner found them in 1928. For each qubit, there are two:

$$
\gamma_{2j-1} = Z_1 \cdots Z_{j-1}\, X_j \qquad\qquad \gamma_{2j} = Z_1 \cdots Z_{j-1}\, Y_j
$$

X and Y on the same qubit anticommute. For different qubits, the row of Z's makes sure that
there is exactly one place with different letters.

```rust
{{#include ../../../bladeworks/src/strings.rs:electrons}}
```

Every blade becomes a string, and the products agree, with all signs. The test compares a
thousand random pairs with the engine of Volume 1:

```rust
{{#include ../../../bladeworks/src/strings.rs:test}}
```

Why did Jordan and Wigner need this? They thought of electrons, and not of computers. In
Volume 1, Chapter 10, we put electrons into numbered slots. Each slot is empty or full, like a
bit. To put an electron into a slot, one has to pass the electrons in the slots before it, and
each of them changes the sign. The row of Z's does this. Z is $-1$ for a full slot and 1 for an
empty one. So their product is the swap count of the blades, translated into qubits.

## An electron on a chain

Now let the electrons move. Take a chain of $n$ atoms, and each atom has one slot. (We leave
out that electrons have a spin.) Now and then, an electron hops to a neighboring atom. In
physics, one describes this by an operator for each pair of neighbors, which removes an electron
from one atom and adds it to the other. Write it with the $2n$ vectors $\gamma$, and it is a sum
of two *bivectors*. One is the plane of $\gamma_{2j-1}$ and $\gamma_{2j+2}$, and the other the
plane of $\gamma_{2j+1}$ and $\gamma_{2j}$.

You know what comes next. The state changes by $e^{-tB/2}$, and $B$ is a sum of bivectors. **The
motion of the electrons is a rotor in $2n$ dimensions.** A rotor turns vectors into vectors, and
"an electron at the atom $j$" is a vector. So we can follow it by turning one vector with $2n$
components:

```rust
{{#include ../../code/examples/ch15_electrons.rs:rotor}}
```

The planes of neighboring pairs do not commute. So the program takes small steps and turns in
one plane after the other. To check it, we do the same with all $2^n$ amplitudes. Here each
plane is a string:

```rust
{{#include ../../code/examples/ch15_electrons.rs:amplitudes}}
```

```text
{{#include ../../code/output/ch15_electrons.txt:1:7}}
```

With eight atoms, the vector has 16 components and the list 256 amplitudes, and the results are
the same. With a thousand atoms, the vector has 2000 components, and the list is impossible.

```text
{{#include ../../code/output/ch15_electrons.txt:9:13}}
```

In twice the time, the electron gets twice as far. A person who takes a random step now and
then, forward or backward, would need four times as long for this. The electron spreads as a
wave, and the most likely places are near the two fronts:

![Where the electron is found on a chain of 81 atoms.](../images/ch15-chain.svg)

This should not be oversold. For a single electron, any physicist would write down one complex
number for each atom, and these are just our $2n$ real numbers. Nobody would think of
$2^n$ amplitudes. The $2n$ vectors become useful if there are many electrons, and above all if
their number can change. In a superconductor, electrons appear and disappear in pairs. Then
there is no list with one number for each atom, but there still is a rotor. In the books it is
called a Bogoliubov transformation.

And there is a wall. Electrons repel each other. If two of them are on neighboring atoms, this
costs energy, and the operator for it contains *four* vectors: two for each atom. It has
grade 4, and $e^{-tB/2}$ with a $B$ of grade 4 is not a rotor. It turns a vector into a sum of
vectors, trivectors and more. The shortcut is gone, and one is back at $2^n$ amplitudes. This
is one reason why electrons that repel each other are so much harder to calculate than electrons
that do not. The grade shows you on which side of the wall you are.

## Facts in a long row

The third place is far from physics. Suppose we choose a random row of 10,000 bits for the
word "range", and another one for "accuracy". How much do they differ? In about half of the
bits, of course. And the deviation from one half is tiny, about half a percent. In so many
dimensions, any two random rows are practically equally far from each other. So each concept
can have its own row, without any planning.

From this one can build a memory. It is called *hyperdimensional computing*, and the version
with bits is due to Pentti Kanerva. There are two operations:

```rust
{{#include ../../code/examples/ch15_spatter.rs:row}}
```

*Binding* is the exclusive or. The result resembles neither of its parts, but binding with one
part again gives back the other. It is the product of blades without the sign. It cancels for
the same reason, since every basis vector squares to 1.

The *majority* is the counterpart of the sum. Its result resembles each of the rows from which
it was made. So here is a caliper, with three properties, in a single row:

```rust
{{#include ../../code/examples/ch15_spatter.rs:instrument}}
```

```text
{{#include ../../code/output/ch15_spatter.txt:1:7}}
```

To ask for the range, bind the whole table with "range". The pair with the range falls apart,
and its value remains. The two other pairs become noise. The result differs from "150 mm" in only
a quarter of the bits, and from everything else in half of them. A quarter is right. With three
rows, the majority differs from the first one only if the two others agree against it.

## At work: how much fits in?

The noise grows with the number of facts. At some point, the wrong value will be the nearest.
The program fills tables with random pairs from a list of 200 concepts, and asks for
everything:

```rust
{{#include ../../code/examples/ch15_spatter.rs:recall}}
```

```text
{{#include ../../code/output/ch15_spatter.txt:9:13}}
```

With 1024 bits, 15 pairs are no problem, and with 61 more than a quarter of the answers are
wrong. With 4096 bits, all of them are right again.

Is that good? Compare it with an ordinary table. There are 100 properties and 100 values, so a
pair needs 14 bits. For 61 pairs these are 854 bits, and no answer is ever wrong. **As a memory,
the long row is wasteful.** What it offers is something else. No bit is more important than
another, and so a few defective ones do no harm. Two whole tables can be compared by counting
the bits in which they differ. And the operations are so simple that one can build them directly
into cheap hardware. If you need none of this, use a table.

And what about the sign? Diederik Aerts, Marek Czachor and Bart De Moor proposed to use real
blades: the product for binding and an ordinary sum instead of the majority. Their paper is
called *On Geometric Algebra Representation of Binary Spatter Codes* (2006). It is an elegant
idea, since everything then has a meaning in the algebra. But think of what a computer has to
store. A sum of 61 different blades has 61 terms, each with its own row of bits. It is a list of
the pairs. The majority throws information away, and this is what makes the row short. Whether
the sign helps in any practical task is an open question.

## What the three have in common

In all three examples, the objects are rows of bits, and the product is an exclusive or. What
differs is the sign. For blades, it counts swaps. For strings, it counts Z's that pass an X. For
the long rows, there is none.

A sum of such objects can be anything, and it gets longer with every product. **Everything was
easy as long as there was a single row, or a single grade.** One string stays one string under
the gates of the cube. A vector stays a vector under a rotor. When this ends, with the gate T or
with grade 4, the effort explodes. It is the same reason for which geometric computations are
fast: a point, a line or a motion uses only a few grades of a large algebra. It is worth looking
for such closed islands, in any field.

## Common confusions

**"The four questions tell us the state."** They tell us the error. On the undamaged code, all
four answers are always the same, whatever the qubit contains.

**"Entanglement makes simulation impossible."** Each of the hundred qubits is entangled with the
others, and they fit into 4800 bytes. It gets hard with gates that do not map strings to
strings.

**"The $2n$ dimensions are directions of space."** They are places for electrons, two for each
atom. The chain itself has one dimension, and the algebra does not know it.

**"In 10,000 dimensions, nearly parallel rows are frequent."** It is the opposite. Two random
rows are nearly always almost perpendicular. This is what makes the memory work.

## Summary

- A Pauli string is two rows of bits. Its product is an exclusive or with a sign, and two
  strings either commute or anticommute.
- An error changes the answers of those strings that anticommute with it. Five qubits are enough
  to identify every error on one of them.
- States that are given by strings can be simulated quickly, as long as the gates map strings to
  strings. The gate T does not.
- The transformation of Jordan and Wigner translates $2n$ basis vectors into strings on $n$
  qubits. Free electrons then move by a rotor, and electrons that repel each other do not.
- Long random rows can be bound and combined. As a memory they are wasteful, but robust.

## Exercises

1. Which of the strings XXI, ZZI, IYY and YIY commute with each other? *Hint:* count the
   places with two different letters.

2. In the five-qubit code, what do XXXXX and ZZZZZ do? *Hint:* do they commute with the four
   strings, and with each other? Compare with X and Z for one qubit.

3. Write the gate S for `PauliString`. *Hint:* X becomes Y, and Y becomes $-X$. Test it with
   amplitudes, as the library does for H.

4. Let several electrons start on the chain. *Hint:* without repulsion, the probabilities for
   each atom add up. Compare with `by_amplitudes`, beginning with several ones in the row.

5. Let the electrons of the chain appear and disappear in pairs. *Hint:* use other angles in
   the two planes for a pair of neighbors. Is the sum of all probabilities still 1? What does
   the vector mean now?

6. Flip a part of the bits in a table with 15 pairs. How many can you flip before the recall
   fails? *Hint:* begin with 10% of 4096 bits.

7. For a table with $K$ pairs, by how much is the right value nearer than a random row?
   *Hint:* the majority is decided by a single row only if the others are split evenly. How
   likely is this for $K = 3$, and for $K = 61$? Then explain why twice the pairs need twice
   the bits.
