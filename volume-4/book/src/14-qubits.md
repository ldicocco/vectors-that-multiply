# Qubits

The state of a qubit is usually written as two complex numbers. Take away what cannot be
observed, and a point on a sphere is left. Gates turn the sphere. If that reminds you of
Chapter 8 of Volume 1, it should. A gate on one qubit is a rotor, and the famous fact that a
full turn changes the sign of the state is the sign of $-R$.

For one qubit, geometric algebra is a pleasant and concrete language. For several qubits the
picture fades. The number of coefficients doubles with every qubit, whatever they are called,
and there is no sphere to look at. In this chapter we go as far as the pictures go, and then
see what remains.

**In this chapter you will learn:**

- how a qubit's state and its gates become rotors;
- how any row of gates becomes two pulses of a machine;
- how to store several qubits, and how to measure one of them;
- how two qubits look in one algebra, and what it costs;
- how the state of a qubit is transported with two ordinary bits.

You do not need Volume 3 for this chapter. Two results from its Chapter 13 are repeated here.
If you want to know where they come from, and what spins and magnets have to do with it, look
there.

## One qubit

An ordinary bit is 0 or 1. The state of a qubit consists of two complex numbers $\alpha$ and
$\beta$, the *amplitudes* of 0 and 1. If one asks the qubit, it answers 0 with the
probability $\lvert\alpha\rvert^2$ and 1 with the probability $\lvert\beta\rvert^2$, and the
sum of both is 1.

Two complex numbers are four real ones. So is a rotor, $s + B$ with a bivector $B$. The
translation between the two is a matter of sorting:

```rust
{{#include ../../../bladeworks/src/spinor.rs:column}}
```

The element $\psi$ that belongs to the state is a rotor. And it does what rotors do. It takes
the direction $\mathbf{e}_3$, and turns it:

$$
\mathbf{s} = \psi\, \mathbf{e}_3\, \widetilde{\psi}
$$

This unit vector is the *arrow* of the qubit. If it points up, along $\mathbf{e}_3$, the
answer is 0 with certainty. If it points down, it is 1. In general, the probability of 0 is

$$
\tfrac12(1 + \mathbf{s} \cdot \mathbf{e}_3)
$$

In the books, the sphere of all arrows is called the *Bloch sphere*. This rule for the
probability is physics. The algebra does not explain it any better than complex numbers do.

A rotor contains more than the arrow. If one turns about $\mathbf{e}_3$ first, before
$\psi$, the arrow does not change. In the books, this is a factor $e^{i\varphi}$ for both
amplitudes, and a sentence says that it cannot be observed. Here it stands on the *right* of
$\psi$. The imaginary unit of the textbook has become the plane $\mathbf{e}_{12}$.

## Gates are turns

A gate changes the state. It must keep the sum of the probabilities, and be linear. For one
qubit, only one kind of operation does this: a rotor from the left, and a phase from the
right.

```rust
{{#include ../../../bladeworks/src/qubit.rs:gate}}
```

So the gates with the many letters, which every book introduces with matrices, are a short
list of turns. X, Z and H are half turns, and S and T are parts of a turn about
$\mathbf{e}_3$. The phases are there so that the matrices come out exactly as in the books. The
test compares them:

```rust
{{#include ../../../bladeworks/src/qubit.rs:test}}
```

`ch14_bloch` sends a qubit through five gates:

```text
{{#include ../../code/output/ch14_bloch.txt:1:7}}
```

![The way of the arrow through the gates H, T, S and H.](../images/ch14-walk.svg)

Follow the way on the sphere. The gate H is a half turn about the axis in the middle between
$\mathbf{e}_1$ and $\mathbf{e}_3$, and so it exchanges the two. T and S move the arrow along
the equator, where the chance of 1 does not change. And yet they are not useless. The second H
turns their effect into something that can be measured. This is the pattern of nearly all
quantum programs. They hide information in directions along the equator, and at the end they
turn it up or down.

From the picture you can read identities for which one would otherwise multiply matrices. H
twice is a full turn, and nothing remains but a sign. S is T twice. And what is H, then Z,
then H? A half turn about $\mathbf{e}_3$, seen from a frame in which $\mathbf{e}_3$ and
$\mathbf{e}_1$ are exchanged: it is X.

## At work: from gates to pulses

In a machine, a gate on a qubit is a pulse of microwaves or of laser light. Each pulse takes
time and makes a small error. So a compiler for quantum computers wants as few of them as
possible.

A row of gates on the same qubit is a product of rotors, and this is one rotor. A hundred
gates are *one* turn. That is the first half of the work, and it is one multiplication for
each gate.

The second half is to make this one turn with what the machine can do. In many machines, a turn
about $\mathbf{e}_3$ costs nothing. One does not touch the qubit at all, and shifts the phase
of the wave in all pulses that follow. What takes time are turns about axes on the equator, and
only the quarter turn about $\mathbf{e}_1$ is adjusted with great care. This is enough. **Every
turn consists of two such quarter turns, and three free turns about $\mathbf{e}_3$:**

$$
Z(c)\;\; X_{90}\;\; Z(b)\;\; X_{90}\;\; Z(a)
$$

The three angles can be read off the rotor. The angle in the middle decides where the north
pole goes, and the other two adjust what is left:

```rust
{{#include ../../../bladeworks/src/qubit.rs:angles}}
```

```rust
{{#include ../../code/examples/ch14_bloch.rs:merge}}
```

```text
{{#include ../../code/output/ch14_bloch.txt:9:10}}
```

Real compilers work like this. They usually carry matrices of 2×2 complex numbers instead of
rotors. A product of two such matrices needs 32 real multiplications, and a product of
rotors 16. But it is not a fair advantage: if you use that the second row follows from the
first, the matrices need no more than the rotors. They *are* the rotors.

And what if a pulse is too strong? The rotor makes it easy to try. A half turn that is too long
by 5% misses the south pole. In the 1970s, people who worked with magnetic resonance found a
trick against it. Replace the half turn by three parts: a quarter turn about $\mathbf{e}_1$,
a half turn about $\mathbf{e}_2$, and another quarter turn about $\mathbf{e}_1$. *All* of
them are too long by 5%:

```text
{{#include ../../code/output/ch14_bloch.txt:12:16}}
```

The errors cancel nearly completely. After the first quarter turn, the arrow is a bit too low.
The half turn in the middle lays it on the other side, where it is too *high* by the same
amount, and the last part has just the right error to make up for it. Without the sphere, one
would hardly find such a thing. With it, one can see it.

## Several qubits

Now to two qubits. If one asks both, there are four possible answers: 00, 01, 10 and 11. The
state contains an amplitude for each of them. For $n$ qubits, there are $2^n$ complex
amplitudes. This is a fact of physics, and no notation changes it. For 30 qubits, the
amplitudes fill 16 gigabytes. With each additional qubit, it doubles.

A gate acts on a single qubit. What do the others do meanwhile? For each setting of the
others, there are two amplitudes, one for 0 and one for 1. These two are the state of a
single qubit, and on this the gate acts as before:

```rust
{{#include ../../../bladeworks/src/qubit.rs:register}}
```

The parameter `controls` makes the gates for two qubits. If the gate X acts only where another
qubit is 1, this is the *controlled* X. Here the phase of a gate becomes important. It is the
same for all rows in which the control is 1, but the others do not get it.

Take two qubits that are 0. Turn the first one by H, and then apply X to the second one,
controlled by the first. The result is

$$
\tfrac{1}{\sqrt2}\bigl(\lvert 00\rangle + \lvert 11\rangle\bigr)
$$

If you ask the first qubit, it answers 0 or 1 at random. If you then ask the second one, it
always says the same. This is called an *entangled* state.

What is the arrow of the first qubit now? Every row of the others has its own arrow, with the
length of its probability, and these arrows add up. For the row in which the second qubit is 0,
the arrow points up, and for the other one it points down. The sum is zero. **The arrow of an
entangled qubit is shorter than 1, and here it has vanished.** So the arrow shows whether a
qubit can be described alone:

```rust
{{#include ../../../bladeworks/src/qubit.rs:arrow}}
```

## Two qubits in one algebra

Can the algebra describe such a state, without the list of amplitudes? Volume 3 left
this question to this chapter.

Each qubit gets its own copy of space. So we need an algebra with six basis vectors, three for
the first qubit and three for the second:

```rust
{{#include ../../code/examples/ch14_two_qubits.rs:algebra}}
```

The even elements of the two copies commute, because they have no vector in common. This is
what we need, since a gate on one qubit must not disturb the other. A state in which each qubit
has its own arrow is the product $\psi_1\psi_2$ of the two rotors. An entangled state is a
*sum* of such products.

There is one problem. The phase belongs to the state as a whole, but now there are two planes
for it, $\mathbf{a}_{12}$ and $\mathbf{b}_{12}$. Multiplying by one or by the other should be
the same. One achieves this with a factor on the right:

$$
E = \tfrac12\,(1 - \mathbf{a}_{12}\mathbf{b}_{12})
$$

It is a *projector*, since $E^2 = E$. And $\mathbf{a}_{12}E = \mathbf{b}_{12}E$, as you can
check in one line. After this factor, the two planes are indistinguishable.

```rust
{{#include ../../code/examples/ch14_two_qubits.rs:state}}
```

What do we gain from it? For one qubit, the sandwich $\psi\mathbf{e}_3\widetilde\psi$ was the
arrow. For two, look at $\psi\widetilde\psi$. The program does this for a random entangled
state, and compares the result with a calculation that uses only amplitudes and probabilities:

```text
{{#include ../../code/output/ch14_two_qubits.txt:1:4}}
```

The product has ten coefficients: a number, and nine for the products of a plane of the first
copy with a plane of the second. And these nine are exactly the *correlations*. They say how
often the two answers agree if one asks the first qubit along $\mathbf{a}_i$ and the second
along $\mathbf{b}_j$. That is beautiful. One product contains all nine experiments.

But look at the bill as well. The state has 8 real numbers. In the algebra, it occupies 16
coefficients, and the type has 64. For $n$ qubits, the algebra has $2^{3n}$ coefficients
instead of $2^{n+1}$ numbers. For ten qubits, this is a billion instead of two thousand. One
can do without the empty ones. But then one has a list of amplitudes, under another name.

This language is used in some papers about the foundations of quantum mechanics, where one or
two particles are enough. There are also proposals to simulate quantum computers with geometric
algebra. They do not avoid the $2^n$ amplitudes, and the usual simulators do not use them.

## How much can two answers agree?

The two qubits of our pair always agree if one asks both along $\mathbf{e}_3$, or both along
$\mathbf{e}_1$. Is this strange? Two gloves in two boxes do the same. If the left one is in the
first box, you know what is in the second. John Bell found out in 1964 how to distinguish
qubits from gloves. The version that is used today comes from John Clauser, Michael Horne,
Abner Shimony and Richard Holt.

One asks the first qubit along one of two directions, $\mathbf{a}$ or $\mathbf{a}'$, and the
second along $\mathbf{b}$ or $\mathbf{b}'$. Count the answers as $1$ and $-1$, and let
$C(\mathbf{a}, \mathbf{b})$ be the mean of their product. If all answers were fixed in
advance, as with the gloves, this sum could never be larger than 2:

$$
S = C(\mathbf{a}, \mathbf{b}) + C(\mathbf{a}, \mathbf{b}') + C(\mathbf{a}', \mathbf{b}) - C(\mathbf{a}', \mathbf{b}')
$$

The program entangles two qubits more and more, and looks for the best directions:

```text
{{#include ../../code/output/ch14_two_qubits.txt:6:10}}
```

While the arrows get shorter, the sum grows beyond 2, up to $2\sqrt2$. Experiments have found
such values since the 1970s, and since 2015 without any known loophole. The information that
is missing in the arrows is in the correlations.

## At work: teleportation

The sender has a qubit in a state that nobody knows. The receiver, far away, is to have a
qubit in the same state. The sender cannot measure the state, because one measurement gives
a single bit and destroys the rest. They can only send ordinary bits. Is it possible?

Yes, if they have shared an entangled pair beforehand:

![The three qubits of the experiment. After the two questions, two ordinary bits travel to the receiver.](../images/ch14-teleport.svg)

```rust
{{#include ../../code/examples/ch14_teleport.rs:teleport}}
```

```text
{{#include ../../code/output/ch14_teleport.txt}}
```

The four answers are equally frequent, whatever the state was. So they reveal nothing about
it. With them, the receiver makes a half turn about $\mathbf{e}_1$, or about
$\mathbf{e}_3$, or both, or none, and has the right arrow every time.

Without the two bits, nothing has arrived. The received arrow is turned by one of three half
turns, or not at all, and on average it has the length zero. For this reason, one cannot send
messages faster than light with it. One has to wait for the bits. And the original is gone. Its
qubit has been measured, so this is not a copy.

For such simulations, we used the list of amplitudes and gates that act on pairs. This is
also what we recommend. The part of geometric algebra is in the pairs. Everything that happens to a
*single* qubit is a turn that one can imagine. What happens *between* qubits is bookkeeping,
and the usual tool for this is the better one.

## Common confusions

**"A qubit contains infinitely much information, since its arrow has any direction."** One
needs infinitely many digits to *describe* the arrow. But one question gives one bit, and
then the arrow is gone.

**"The arrow is a direction in space."** For a spin it is. For a qubit in a superconducting
circuit it is a picture. $\mathbf{e}_3$ then means "0 or 1", and nothing points anywhere.

**"The states 0 and 1 are perpendicular, so their arrows are as well."** Their *arrows* are
opposite. It is the half angle again: an angle of 90° between rotors is one of 180° between
arrows.

**"Entanglement sends a signal."** Whatever the sender does, the statistics of the receiver do
not change until the bits arrive.

## Summary

- The state of a qubit is a rotor that turns $\mathbf{e}_3$ to its arrow. The phase is a turn
  about $\mathbf{e}_3$ before all others, on the right side.
- Gates are turns. Any row of gates on a qubit is one turn, and it can be made with two
  pulses.
- A register of $n$ qubits has $2^n$ amplitudes. A gate acts on pairs of them, as on a single
  qubit.
- Two qubits need two copies of space, and a projector that identifies their phases. Then
  $\psi\widetilde\psi$ contains all correlations. For computing, this is too expensive.
- An entangled qubit has a shorter arrow. The rest is in the correlations.

## Exercises

1. Which gate is H, then T, then H? Give the axis and the angle. *Hint:* look at the T from the
   frame that H makes.

2. Count the pulses for 100 random gates if only neighboring pairs $HH$ and $XX$ are removed,
   also those that become neighbors by this. *Hint:* this is what a compiler can do before it
   knows anything about rotors. A `Vec` as a stack is enough.

3. Show that $E^2 = E$ and $\mathbf{a}_{12}E = \mathbf{b}_{12}E$. *Hint:* the two planes
   commute, and both square to $-1$.

4. Swap two qubits with three controlled X gates. *Hint:* the control alternates. Test it with
   random states.

5. Write the search of Grover for 3 qubits: H on all of them, then twice the marking of one row
   and the reflection at the mean. *Hint:* Z with two controls changes the sign of a single
   row. How does the probability of the marked row grow?

6. For the pulse that is too strong, find the parts that also work if the *axis* is wrong by a
   few degrees. *Hint:* compare several orders of quarter and half turns, and let the
   program search.
