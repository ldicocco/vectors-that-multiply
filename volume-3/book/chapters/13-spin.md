# Chapter 13 · Spin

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
- why the direction of the spin is a rotated vector, and why half angles appear;
- how to calculate probabilities;
- how a full turn becomes visible;
- what this reformulation claims, and what it does not.

## Two answers for every direction

A silver atom behaves like a tiny magnet, because of a single electron on its outside. In a
magnetic field that is stronger on one side than on the other, a small magnet is pulled
aside, more or less strongly depending on its direction. The atoms come from an oven and
should point in all directions. So the beam should become a wide band. Instead, there were
two narrow lines, 0.2 millimeters apart.

It gets stranger if one magnet follows another. Take the atoms that went up in the first
magnet, and send them through a second one that is tilted by an angle $\theta$. Again there
are only two answers. They are random, but the shares are always the same:

```text
angle   counted   cos²(θ/2)
   0°     1.000       1.000
  30°     0.933       0.933
  60°     0.746       0.750
  90°     0.506       0.500
 120°     0.256       0.250
 180°     0.000       0.000
```

The probability of "up" is $\cos^2\frac{\theta}{2}$. At 0° the answer is always repeated, at
180° always reversed, and at 90° it is a coin toss. There is half an angle in the formula.
After Volume 1 this should make you suspicious.

Now three magnets in a row. The first lets those pass that are up along $\mathbf{e}_3$, the
second those that are up along $\mathbf{e}_1$, and the third asks again about
$\mathbf{e}_3$:

![Three magnets in a row. The lower beam is stopped each time.](../images/ch13-magnets.svg)

```text
magnets                     of 10000 atoms, always on the upper way
z                            4932
z, z                         5048
z, x                         2584
z, x, z                      1279
z, -z                           0
z, x, -z                     1223
z, then nine steps to x      4737
```

Compare the third line with the fourth. After the second magnet, all atoms have been "up
along $\mathbf{e}_3$" at some time. Nevertheless the third magnet finds that half of them
are not. The question about $\mathbf{e}_1$ has destroyed the answer about $\mathbf{e}_3$. In
the fifth line, nobody gets through a magnet that asks for the opposite. If one puts a
magnet *between* the two, in the sixth line, suddenly some do. The last line shows the other
side: with many small steps, nearly all atoms can be led from $\mathbf{e}_3$ to
$\mathbf{e}_1$.

If you have used three polarizing filters, you know this behavior from light. The next
chapter will explain why it is the same.

## What a state has to do

What do we have to know about an atom to predict all this? Obviously a direction, the one in
which "up" is certain. For a single beam that is enough. But beams can be split and brought
together again. Then they can amplify each other or cancel, like the light in Chapter 7.
What adds up is not the probability but something like its root, an *amplitude*.

Pauli's answer consists of two complex numbers, one for "up" and one for "down" along
$\mathbf{e}_3$. The probabilities are the squares of their lengths. The three questions "up
or down along $\mathbf{e}_k$?" are represented by the matrices
$\hat\sigma_1, \hat\sigma_2, \hat\sigma_3$. (The hat distinguishes them from vectors.)
Applied to a column that is "up" along $\mathbf{e}_k$, the matrix $\hat\sigma_k$ gives the
column itself, and for "down", minus the column.

This works, and all of quantum mechanics is written in this way. But a pair of complex
numbers does not show a direction. One has to calculate it.

## Columns and rotors

The matrices multiply like vectors. So every element of the algebra of space can be read as
a matrix, and a matrix can be applied to a column. Take the simplest one, "up along
$\mathbf{e}_3$", which we write as $\lvert\uparrow\rangle$. Apply all elements $M$ of the
algebra to it. Which columns do we get, and when do two elements give the same?

The key is that $\hat\sigma_3\lvert\uparrow\rangle = \lvert\uparrow\rangle$. So we may
multiply $M$ by $\mathbf{e}_3$ from the right, and the result does not change. If $M$ is
odd, $M\mathbf{e}_3$ is even. Therefore the even elements suffice. There are four numbers in
an even element,

$$
\psi = a_0 + a_1\thinspace I\mathbf{e}_1 + a_2\thinspace I\mathbf{e}_2 + a_3\thinspace I\mathbf{e}_3
$$

and four in two complex numbers. If you multiply the matrices, you find that they are the
same four numbers, in another order:

$$
\psi\lvert\uparrow\rangle = \begin{pmatrix} a_0 + i a_3 \cr  -a_2 + i a_1 \end{pmatrix}
$$

So a column *is* an even element, applied to "up". Since even elements are rotors with a
length, a state says how to *turn* the direction $\mathbf{e}_3$ to get what we have. In the
library, a state is an `Even3`, and it needs no new type. The complex numbers for the
translation are the `Even2` of Volume 1, Chapter 5:

```rust
/// The two complex numbers of a state in the notation of Pauli.
///
/// The complex numbers of this library are the [`Even2`] of the plane.
pub fn column(state: Even3) -> [Even2; 2] {
    let Bivector3 { yz, zx, xy } = state.bivector;
    [Even2::new(state.scalar, xy), Even2::new(-zx, yz)]
}

/// The state that belongs to two complex numbers.
pub fn from_column([up, down]: [Even2; 2]) -> Even3 {
    Even3 {
        scalar: up.scalar,
        bivector: Bivector3::new(down.bivector.xy, -down.scalar, up.bivector.xy),
    }
}
```

Everything that is done with columns can now be translated. We only have to bring each
result into the even form:

| With columns | With even elements | Why |
|---|---|---|
| $\hat\sigma_k\lvert\psi\rangle$ | $\mathbf{e}_k\thinspace \psi\thinspace \mathbf{e}_3$ | $\mathbf{e}_k\psi$ is odd, so one $\mathbf{e}_3$ is added |
| $i\lvert\psi\rangle$ | $\psi\thinspace I\mathbf{e}_3$ | $I$ acts as $i$, commutes with $\psi$, and is odd |
| $\langle\psi\vert\psi\rangle$ | $\psi\widetilde\psi$ | the sum of the four squares |
| rotation of the state | $R\thinspace \psi$ | from the left, on one side only |

The second line deserves a pause. In Volume 1, the product of all three Pauli matrices was
$i$, so the unit imaginary was the volume $I$. Here it gets a partner $\mathbf{e}_3$ and
becomes the *area* $I\mathbf{e}_3 = \mathbf{e} _{12}$, multiplied from the right. The famous
$i$ of quantum mechanics is, for a spin, a turn around the direction from which we started.
The arbitrary choice of the $z$ axis, which hides in the form of Pauli's matrices, is
visible now: it is the $\mathbf{e}_3$ on the right.

The program checks the table with a thousand pairs of random states. The columns are treated
as in a book on quantum mechanics, and the even elements with the products of Volume 1:

```rust
/// The lines of the dictionary, each with the question whether it holds for two states.
fn dictionary(psi: Even3, phi: Even3) -> [(&'static str, bool); 7] {
    let (e1, e2, e3) = (Vector3::E1, Vector3::E2, Vector3::E3);
    let on_columns = PAULI.map(|matrix| matrix(column(psi)));
    let on_states = [e1, e2, e3].map(|e| column(e * psi * e3));
    let [x, y, z] = std::array::from_fn(|k| close(on_columns[k], on_states[k]));
    // The mean values of the three measurements, from columns.
    let means = on_columns.map(|image| bracket(column(psi), image).scalar);
    let density = bracket(column(psi), column(psi)).scalar;
    [
        ("matrix 1 times column    e1 ψ e3", x),
        ("matrix 2 times column    e2 ψ e3", y),
        ("matrix 3 times column    e3 ψ e3", z),
        ("i times column           ψ e12", {
            close(column(psi).map(|z| z * I), column(psi * Bivector3::E12))
        }),
        (
            "⟨ψ|ψ⟩                    ψ ψ̃",
            density.is_close(&(psi * psi.reverse()).scalar),
        ),
        (
            "three mean values        ψ e3 ψ̃",
            Vector3::from(means).is_close(&spin(psi)),
        ),
        (
            "⟨φ|ψ⟩                    numbers and e12 in φ̃ ψ",
            { bracket(column(phi), column(psi)).is_close(&amplitude(phi, psi)) },
        ),
    ]
}
```

```text
of 1000   columns                  even elements
   1000   matrix 1 times column    e1 ψ e3
   1000   matrix 2 times column    e2 ψ e3
   1000   matrix 3 times column    e3 ψ e3
   1000   i times column           ψ e12
   1000   ⟨ψ|ψ⟩                    ψ ψ̃
   1000   three mean values        ψ e3 ψ̃
   1000   ⟨φ|ψ⟩                    numbers and e12 in φ̃ ψ
```

## Where the arrow points

If the state turns $\mathbf{e}_3$, let it do so:

$$
\mathbf{s} = \psi\thinspace \mathbf{e}_3\thinspace \widetilde\psi
$$

This is a vector, for every even $\psi$. Its three components are the *mean values* that one
gets by measuring along $\mathbf{e}_1$, $\mathbf{e}_2$ or $\mathbf{e}_3$ many times and
counting "up" as 1 and "down" as $-1$. In the language of columns, these are three separate
products, $\langle\psi\vert\hat\sigma_k\vert\psi\rangle$. Here it is one sandwich, and it is
obvious that the three numbers form a vector.

![The state turns the first direction into the direction of the spin.](../images/ch13-arrow.svg)

Write $\psi = \sqrt\rho\thinspace R$ with a rotor $R$. The number $\rho = \psi\widetilde\psi$ is the
density, which will be interesting when the electron is spread over space. For a single spin
it is 1. The rotor contains three angles: two for the direction of $\mathbf{s}$ and one
more. If we turn *before* everything else around $\mathbf{e}_3$, the direction
$\mathbf{e}_3$ does not notice it, and $\mathbf{s}$ is the same:

$$
\psi' = \psi\thinspace e^{\varphi\thinspace \mathbf{e}_{12}}
$$

In the old language, the column is multiplied by the complex number $e^{i\varphi}$. This is
the *phase*, about which every textbook says that it cannot be observed. It can be observed
only by comparing two parts of a beam. It becomes important in Chapter 19, where it is the
origin of the electromagnetic field.

The half angles have lost their mystery. The angle between $\mathbf{e}_3$ and $\mathbf{s}$
is $\theta$ if the rotor is $e^{-\theta B/2}$. The columns contain $\cos\frac\theta2$ and
$\sin\frac\theta2$ because they are components of a rotor and not of a vector.

## Probabilities

What is the probability of finding "up" along a direction $\mathbf{n}$? The atom that leaves
the magnet on the upper way has its spin along $\mathbf{n}$. In the old language, this means
$\hat\sigma_n\lvert\psi\rangle = \lvert\psi\rangle$, in the new one
$\mathbf{n}\psi\mathbf{e}_3 = \psi$. Any state can be split into a part with this property
and a part with the opposite one:

$$
\psi = \tfrac12(\psi + \mathbf{n}\psi\mathbf{e}_3) + \tfrac12(\psi - \mathbf{n}\psi\mathbf{e}_3)
$$

The magnet separates the two parts, and the share of each is the square of its length.
Multiply the first part by its reverse, and use
$\psi\mathbf{e}_3\widetilde\psi = \mathbf{s}$. For a state with the length 1, the result is

$$
P = \tfrac12(1 + \mathbf{n}\cdot\mathbf{s})
$$

With $\mathbf{n}\cdot\mathbf{s} = \cos\theta$ this is $\cos^2\frac\theta2$, the curve of the
experiment.

```rust
/// The part of a state that is "up" along the unit vector `n`: `½(ψ + n ψ e3)`.
pub fn part_along(state: Even3, n: Vector3) -> Even3 {
    (state + n * state * Vector3::E3) * 0.5
}

/// The probability of the answer "up" along the unit vector `n`.
pub fn probability(state: Even3, n: Vector3) -> f64 {
    part_along(state, n).length_squared() / state.length_squared()
}
```

A magnet in the simulation asks for this probability, tosses a coin with these odds, and
hands on the part that belongs to the answer:

```rust
/// Sends an atom through a magnet with the direction `n`.
///
/// Returns the atom that leaves on the upper way, or `None` for the lower one.
fn magnet(atom: Even3, n: Vector3, random: &mut Random) -> Option<Even3> {
    let up = random.between(0.0, 1.0) < probability(atom, n);
    up.then(|| part_along(atom, n))
}
```

Look at the last line. After the measurement, the state is `part_along(atom, n)`, with a
spin along $\mathbf{n}$. Nothing of the old direction is left, except in the length. This is
why the third magnet found a coin toss.

For a chain of magnets, vectors would be enough: $\mathbf{s}$ determines all probabilities.
The even element is needed when the beams are not stopped but reunited.

## A full turn that can be seen

Turn a spin by 360°, and $\mathbf{s}$ is what it was before. But the state is multiplied by
the rotor on one side only, and the rotor of a full turn is $-1$. So $\psi$ becomes $-\psi$.
For a single beam, this is a phase, and nobody can see it.

Split a beam of neutrons into two halves. Send one of them through a magnetic field that
turns the spins, and the other through empty space, and reunite them. The amplitudes add up,
$\psi + R\psi$:

```rust
println!("\nturn of one half   brightness");
for degrees in [0.0_f64, 180.0, 360.0, 540.0, 720.0] {
    // The spin points along `e1` and is turned in the plane of `e1` and `e2`.
    let turn = Rotor3::exp(Bivector3::E12 * degrees.to_radians());
    let Some(neutron) = state_along(Vector3::E1) else {
        continue;
    };
    let turned = Even3::from(turn) * neutron;
    let together = (neutron + turned) * 0.5;
    println!("{degrees:15}°   {:10.3}", together.length_squared());
}
```

```text
turn of one half   brightness
              0°        1.000
            180°        0.500
            360°        0.000
            540°        0.500
            720°        1.000
```

![Brightness of the reunited beam, and the direction of the spin in the turned half.](../images/ch13-neutrons.svg)

After a turn of 360°, the turned half has the same spin as before, and the two halves *extinguish*
each other. Only after 720° everything is as it was. The experiment was done in 1975 by two
groups, one in Europe and one in the United States, with crystals of silicon that split the
beam. The sign of a rotor is not a flaw of the notation. Nature keeps it.

## What is claimed, and what is not

It is easy to read too much into a beautiful notation. So let us be precise.

*The two forms are equivalent.* For one particle with spin ½, every calculation can be
translated line by line, and the numbers are the same. No experiment can prefer one of them.
If you know the columns, you do not have to give them up.

*What is gained* is that the geometry is visible. The rotation is in the state from the
beginning, the vector $\mathbf{s}$ is one sandwich, the $i$ has a plane, and all of it is in
the same language as the motion of a satellite in Volume 2. The next chapter profits from
this in every line.

*What is not explained* is the experiment itself. The algebra does not say why there are
only two answers, why they are random, or what happens to the other part of the state when
one answer has been given. These questions are as open here as with columns. They belong to
the interpretation of quantum mechanics, not to its notation.

*And there is a limit.* Two spins are not two rotors. A state of two spins needs four
complex numbers, and most such states cannot be taken apart into one state for each. The
algebra can follow with some effort, but it loses its simplicity. Volume 4, Chapter 14 shows
how it is done.

## At work: a key that nobody can copy

If a question destroys the answer to another one, this can be used. In 1984, Charles Bennett
and Gilles Brassard described how two people can agree on a secret key over a line that
anybody can tap.

The sender writes each random bit into a spin, along $\mathbf{e}_3$ or along $\mathbf{e}_1$,
chosen at random. The receiver measures each spin along one of the two axes, also at random.
Afterward, both announce in public which *axes* they used, but not the results. Where the
axes were equal, the bits have to be equal, and they become the key. The rest is thrown
away.

Somebody in between, who wants to listen, has to measure the spin and send it on. The axis
is not known yet. In half of the cases the wrong one is used, and then the spin that travels
on has forgotten its bit:

```rust
/// Sends spins and returns how many both sides keep, and how many of these differ.
fn exchange(spins: u32, listening: bool, random: &mut Random) -> (u32, u32) {
    let (mut kept, mut wrong) = (0, 0);
    for _ in 0..spins {
        // The sender: a random bit, written along a random axis.
        let (bit, sent) = (coin(random), axis(coin(random)));
        let Some(mut spin) = state_along(if bit { sent } else { -sent }) else {
            continue;
        };
        // Somebody in between looks at the spin and sends on what is left.
        if listening {
            (_, spin) = ask(spin, axis(coin(random)), random);
        }
        // The receiver: another random axis.
        let read = axis(coin(random));
        let (answer, _) = ask(spin, read, random);
        // Afterward, both tell their axes in public, and keep the bits where they
        // agree.
        if read == sent {
            kept += 1;
            wrong += u32::from(answer != bit);
        }
    }
    (kept, wrong)
}
```

```text
nobody listens     9939 bits kept, 0 of them wrong
somebody listens   9981 bits kept, 2538 of them wrong
```

A quarter of the bits is wrong, half for the wrong axis times half for the coin toss. To
find out, the two compare a few hundred bits in public. If they all agree, nobody has
listened to more than a small part, and the remaining bits are secret, or nearly so. (Real
protocols estimate this part and shorten the key accordingly.) The security does not depend
on a hard calculation but on the fourth line of the table with the magnets. In practice, one
uses polarized light in glass fibers instead of spins. It has the same algebra.

## Common confusions

**"The electron is a little ball that rotates."** The spin is an angular momentum, and it
can be turned in space. But a ball of the size that experiments permit would have to rotate
much faster than light. The rotor in $\psi$ describes a *direction*, not a motion.

**"The vector is the true direction of the spin before the measurement."** $\mathbf{s}$ is
the direction in which "up" is certain. Along other directions, no value existed that one
could have found, and experiments with pairs of particles (by Alain Aspect and others)
exclude the simplest ways to imagine hidden ones.

**"The state is a rotor, so it rotates something in space."** $\psi$ tells how to get from
the reference $\mathbf{e}_3$ to the spin. If we had chosen another reference, $\psi$ would
be multiplied by a constant rotor on the right, and all results would be the same.

**"Why does a rotation act on one side here, and on two sides for vectors?"** Because $\psi$
is itself a rotor. A second rotation after a first is $R\psi$. The vector
$\mathbf{s} = \psi\mathbf{e}_3\widetilde\psi$ then becomes $R\thinspace \mathbf{s}\thinspace \widetilde R$ by
itself.

## Summary

- A measurement of a spin along any direction has only two answers, and the probability of
  "up" is $\cos^2\frac\theta2$. A measurement along one direction destroys the answer for
  another.
- A column of two complex numbers is an even element $\psi$ of the algebra of space, applied
  to "up along $\mathbf{e}_3$".
- $\hat\sigma_k\lvert\psi\rangle$ becomes $\mathbf{e}_k\psi\mathbf{e}_3$, and
  $i\lvert\psi\rangle$ becomes $\psi\thinspace \mathbf{e} _{12}$.
- The spin points along $\mathbf{s} = \psi\mathbf{e}_3\widetilde\psi$, and
  $P = \frac12(1 + \mathbf{n}\cdot\mathbf{s})$.
- A turn by 360° changes the sign of $\psi$, and beams of neutrons show it.
- The two languages are equivalent. The new one shows the geometry and does not explain the
  randomness.

## Exercises

1. Find the even element for "down along $\mathbf{e}_3$" and for "up along $\mathbf{e}_2$",
   and their columns. *Hint:* which rotor turns $\mathbf{e}_3$ into the opposite direction?
   There are many, and they differ by a phase.

2. Show that $\mathbf{e}_1\psi\mathbf{e}_3$ belongs to the column with the two entries
   exchanged. *Hint:* write
   $\psi = a_0 + a_1\mathbf{e} _{23} + a_2\mathbf{e} _{31} + a_3\mathbf{e} _{12}$ and multiply
   out. The four products are $\mathbf{e} _{13}$, and so on.

3. Between two magnets that ask for up along $\mathbf{e}_3$ and up along $-\mathbf{e}_3$,
   put $n$ magnets with equal steps of the angle. Which share of the atoms gets through, for
   $n = 1$, 2, 10 and 100? What is the limit? *Hint:* the probability of each step is
   $\cos^2$ of half the step. For small $x$, $\cos^2 x \approx 1 - x^2$.

4. Prove $P = \frac12(1 + \mathbf{n}\cdot\mathbf{s})$. *Hint:*
   $\frac14(\psi + \mathbf{n}\psi\mathbf{e}_3)(\widetilde\psi + \mathbf{e}_3\widetilde\psi\mathbf{n})$
   has four terms, and two of them are $\mathbf{s}\mathbf{n}$ and $\mathbf{n}\mathbf{s}$.

5. The listener of the key exchange has the idea to measure along the direction halfway
   between $\mathbf{e}_3$ and $\mathbf{e}_1$, always the same. How often does this give the
   correct bit, and how many wrong bits appear in the key? Change the program and try it. *Hint:*
   the angle to both axes is 45°, up to the sign, and the spin is measured twice.

6. Write the state of a spin that is up along a direction with the angles $\theta$ from
   $\mathbf{e}_3$ and $\varphi$ around it as a product of two rotors. Compare the column
   with the one in a textbook, $(\cos\frac\theta2,\ e^{i\varphi}\sin\frac\theta2)$. *Hint:*
   turn first in the plane $\mathbf{e} _{31}$, then in $\mathbf{e} _{12}$. A common phase may
   be different.
