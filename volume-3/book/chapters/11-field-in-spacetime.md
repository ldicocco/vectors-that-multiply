# Chapter 11 · The Field in Spacetime

A charge at rest has an electric field and no magnetic one. Walk past it, and the charge is
a current, and there is a magnetic field. Did walking create it? Einstein's paper of 1905
opens with a puzzle of this kind, a magnet and a conductor in relative motion. Its title is
not about space and time at all, but "On the Electrodynamics of Moving Bodies".

In the algebra of spacetime the puzzle has a short answer. There is one field, an area $F$.
Each observer splits it into the part that contains the observer's own direction of time and
the part that does not, and calls the first electric and the second magnetic. Two people who
look at the same box from different sides also see different widths and depths.

**In this chapter you will learn:**

- why the electromagnetic field is an area of spacetime;
- how electric and magnetic fields mix for a moving observer, from a single sandwich;
- the field of a moving charge in one line, and what magnets have to do with relativity;
- the two numbers on which all observers agree, and the observer for whom a field is
  simplest;
- Maxwell's equation in its shortest form, $\nabla F = J$;
- where the field carries its energy and momentum.

## One area, two halves

In Chapter 5, the field was $F = \mathbf{E} + I\mathbf{B}$, a vector plus an area of space.
In Chapter 8, the vectors of space turned out to be areas of spacetime,
$\mathbf{e}_k = \gamma_k\gamma_0$. Put the two together: $\mathbf{E}$ is a sum of areas with
a direction of time, $I\mathbf{B}$ is a sum of areas without one, and $F$ is one object of
one grade. Six basis areas, six components.

This explains something that looked like a trick in Chapter 5. Adding a vector and an area
worked well, but why should nature do such a thing? It does not. It has a single area, and
we have looked at it through the algebra of one observer.

How does an observer $u$ find the two halves without naming a basis? Put $F$ between two
factors of $u$. For $\gamma_0$, the area $\gamma_k\gamma_0$ changes its sign, because
$\gamma_0$ anticommutes with $\gamma_k$. An area of space contains two vectors that
anticommute with $\gamma_0$, and does not change. So

$$
uFu = -\mathbf{E} + I\mathbf{B}, \qquad
\mathbf{E} = \tfrac12(F - uFu), \qquad I\mathbf{B} = \tfrac12(F + uFu)
$$

for any observer $u$, with this observer's $\mathbf{E}$ and $\mathbf{B}$:

```rust
/// The electric and the magnetic part of a field for an observer: the areas that
/// contain the direction `u`, and those that do not.
pub fn field_parts(field: Spacetime, u: Spacetime) -> [Spacetime; 2] {
    let mirrored = u * field * u;
    [(field - mirrored) * 0.5, (field + mirrored) * 0.5]
}

/// The field `E + IB` that a moving observer measures: `L̃ F L`.
pub fn seen_by(observer: Versor<Sta>, field: Field) -> Field {
    in_space(observer.inverse().apply(field.into()))
}
```

The second function goes one step further. It turns the field *back* with the observer's own
motion, as in Chapter 9, so that the observer's halves can be read in our basis, as ordinary
vectors.

## A moving observer

What does $F' = \widetilde{L}FL$ look like? Let $L = e^{\alpha\mathbf{e}_1/2}$. The parts of
$F$ along $\mathbf{e}_1$ commute with $L$, for the electric and the magnetic half. They stay
as they are. The parts across anticommute with $\mathbf{e}_1$. For them, we can take one
half of the sandwich to the other side:

$$
F'_\perp = e^{-\alpha\mathbf{e}_1}F_\perp = \gamma\thinspace (1 - \mathbf{v})\thinspace (\mathbf{E} + I\mathbf{B})_\perp
$$

with $\gamma = \cosh\alpha$ and $\mathbf{v} = \mathbf{e}_1\tanh\alpha$. Multiply out and
sort by grade. The vectors are $\mathbf{E}$ and what $-\mathbf{v}$ makes of the area, the
areas are $I\mathbf{B}$ and $-\mathbf{v}\wedge\mathbf{E}$:

$$
\mathbf{E}'_\perp = \gamma(\mathbf{E} + \mathbf{v}\times\mathbf{B})_\perp, \qquad
\mathbf{B}'_\perp = \gamma(\mathbf{B} - \mathbf{v}\times\mathbf{E})_\perp
$$

These are the formulas of the textbooks. The six components need no table, since they are
all contained in $\widetilde{L}FL$.

```rust
let nothing = Vector3::default();
let fields = [
    ("a magnet at rest", join(nothing, Vector3::E3)),
    ("a capacitor at rest", join(Vector3::E2, nothing)),
];
for (name, field) in fields {
    println!("{name}, for an observer who moves along e1");
    for speed in [0.0_f64, 0.1, 0.6] {
        let observer = Versor::boost(Vector3::E1 * speed.atanh());
        let [e, b] = split(seen_by(observer, field));
        println!("  speed {speed:.1}   E = {e:.3}   B = {b:.3}");
    }
}
```

```text
a magnet at rest, for an observer who moves along e1
  speed 0.0   E = 0   B = 1.000 e3
  speed 0.1   E = -0.101 e2   B = 1.005 e3
  speed 0.6   E = -0.750 e2   B = 1.250 e3
a capacitor at rest, for an observer who moves along e1
  speed 0.0   E = 1.000 e2   B = 0
  speed 0.1   E = 1.005 e2   B = -0.101 e3
  speed 0.6   E = 1.250 e2   B = -0.750 e3
```

Whoever moves past a magnet finds an electric field. For slow motion it is
$\mathbf{v}\times\mathbf{B}$, and this solves the puzzle of 1905. Move a loop of wire toward
a magnet: the charges in the wire move, feel the force $q\mathbf{v}\times\mathbf{B}$, and a
current flows. Now move the magnet toward the loop: the charges are at rest, but there is an
electric field, by Faraday's law, and a current flows. The books of the time had two
different explanations for a current that was obviously the same. It *is* the same, seen by
two observers. The force was called magnetic by one and electric by the other.

## The field of a moving charge

The field of a charge at rest is $q\thinspace \mathbf{x}/4\pi r^3$. What is it for a charge that
moves with the velocity $u$ in spacetime? We could take the field at rest and boost it. But
we can also ask what the observer who travels with the charge would write, and then write
the same without this observer. For $u$, the place of the event $x$ is $x\wedge u$, the time
is $x\cdot u$, and the distance follows from $x^2 = t^2 - r^2$:

$$
F = \frac{q}{4\pi}\thinspace \frac{x\wedge u}{r^3}, \qquad r^2 = (x\cdot u)^2 - x^2
$$

This is the complete answer, for any speed and any direction. If $u$ is $\gamma_0$, it is
Coulomb's law. If it is not, a magnetic part appears by itself:

```rust
/// The field at `x` of a charge of size 1 that moves with `u` through the origin.
fn charge<T: Real>(
    u: Multivector<Sta, T>,
    x: Multivector<Sta, T>,
) -> Multivector<Sta, T> {
    // The time and the squared distance for somebody who moves with the charge.
    let time = x.scalar_product(u);
    let square = time * time - (x * x).scalar();
    let sphere = T::from(4.0 * PI) * square * square.sqrt();
    x.wedge(u) * (T::ONE / sphere)
}
```

The program takes the electric half at the distance 1 from the charge, at different angles
to the motion:

```text
         4π × the electric field at the distance 1
angle    speed 0   speed 0.5   speed 0.9   speed 0.99
   0°      1.0000      0.7500      0.1900      0.0199
  30°      1.0000      0.8262      0.2668      0.0303
  60°      1.0000      1.0241      0.7727      0.1459
  90°      1.0000      1.1547      2.2942      7.0888
```

![The electric field of a charge at rest, and of one that moves with 0.9 of the speed of light.](../images/ch11-pancake.svg)

Ahead of a fast charge the field is weak, and at its sides strong, as if it had been pressed
flat like a pancake. When a fast particle passes an atom, the atom feels a short, violent
jolt that looks almost like a flash of light. The lines point away from the place where the
charge is *now*, although the news of its motion travels at the speed of light. The field at
a distance was made by the charge earlier, and it "expects" the charge to go on uniformly.
If the charge is stopped suddenly, the lines out there still point to where it would have
been. The kink between old and new lines runs outward at the speed of light. It is the
radiation of an X-ray tube.

### Magnets, and the slowest relativity in the world

For slow charges, the magnetic field is $\mathbf{B} = \mathbf{v}\times\mathbf{E}$, smaller
than the electric one by the factor $v$. And how fast are the electrons in a wire? With a
current of 1 ampere in a copper wire of one square millimeter, it is 0.07 millimeters per
second. A snail is ten times faster. In units of the speed of light, this is
$2.5\times10^{-13}$.

Two such wires attract each other. The force between two moving charges contains the speed
twice, once for the field and once for the force. So it is smaller than the electric force
by the factor $v^2 = 6\times10^{-26}$. How can one feel it at all? Because there are so many
charges. The free electrons in one meter of this wire have a charge of 13 600 coulombs. If
the nuclei did not balance it, two wires at a distance of one meter would repel each other
with $3\times10^{18}$ newtons per meter. The nuclei do balance it, to all digits. What
remains is a relativistic correction in the 26th digit, $2\times10^{-7}$ newtons per meter.
It drives every electric motor.

So one can say that magnetism is the part of the electric force that does not cancel when
charges move. But do not conclude that magnetic fields are not real, or less real than
electric ones. The next section shows why this would be wrong.

## What everyone agrees on

Square the field, and use that $\mathbf{E}$ and $\mathbf{B}$ are vectors of space and that
$I$ commutes with both:

$$
F^2 = \mathbf{E}^2 - \mathbf{B}^2 + 2I\thinspace \mathbf{E}\cdot\mathbf{B}
$$

A rotor passes through numbers, and in spacetime an even element also passes through $I$. So
$\widetilde{L}F^2L = F^2$, and both parts are the same for every observer. The program looks
at one field through the eyes of four random observers:

```text
  |E|     |B|    F²
1.960   1.751    0.775 + 1.080 e123
1.384   1.068    0.775 + 1.080 e123
1.894   1.676    0.775 + 1.080 e123
1.092   0.646    0.775 + 1.080 e123
```

(`e123` is $I$ in the algebra of space.) The two numbers sort all fields:

![The two numbers on which all observers agree.](../images/ch11-invariants.svg)

If $\mathbf{E}\cdot\mathbf{B}$ is not zero, nobody can find an observer without an electric
or without a magnetic field. This is why neither of the two can be explained away. If it is
zero, the sign of $\mathbf{E}^2 - \mathbf{B}^2$ decides. The field of a charge is electric
for somebody, namely for the charge. The field of a permanent magnet is magnetic for
somebody. For a moving charge, magnetic and electric are both there, but it remains an
electric field in motion. If both numbers are zero, the field is a wave of light, or it has
the same shape as one at this event. By Chapter 6, light satisfies $F^2 = 0$, and now we
know that it does so for everybody. No matter how you move, you cannot turn light into
anything but light.

### The simplest view

For every field that is not light, there is an observer who sees $\mathbf{E}$ and
$\mathbf{B}$ parallel, or only one of the two. To find this observer, recall two results of
Chapter 5: the energy of the field per volume, $w = \frac12(\mathbf{E}^2 + \mathbf{B}^2)$,
and the flow of energy $\mathbf{E}\times\mathbf{B}$. When the two are parallel, nothing
flows. So we have to run along with the energy. But not as fast as
$\mathbf{E}\times\mathbf{B}/w$. The correct *rapidity* is half of the one that belongs to
this speed:

```rust
/// The observer for whom `E` and `B` are parallel, or one of them is zero.
///
/// `None` for a wave of light, and for no field at all.
pub fn calm_observer(field: Field) -> Option<Versor<Sta>> {
    let (density, flow) = energy(field);
    let speed = flow.length() / density;
    // The energy flows with this speed. The observer has half of its rapidity.
    let direction = flow.normalized().unwrap_or_default();
    // For light it is 1, up to rounding.
    (speed < 1.0 - 1e-12).then(|| Versor::boost(direction * (speed.atanh() / 2.0)))
}
```

```text
field                speed    |E|     |B|   for the calm observer
mostly electric      0.500  0.866   0.000
mostly magnetic      0.500  0.000   0.866
not perpendicular    0.448  0.931   0.161
light                nobody sees less than two fields
```

Why half? A boost changes the vectors across it by $e^{-\alpha\mathbf{e}_1}$ on *one* side,
as we have seen. The energy and its flow are built from $F$ twice, and change by
$e^{-2\alpha\mathbf{e}_1}$. They need only half of the rapidity to lose their flow. This
factor of two has followed us since Volume 1. A vector turns by $\theta$ when the rotor
contains $\theta/2$, and Exercise 5 looks at the reason here.

For perpendicular fields the result is simple. If the field is mostly electric, the magnetic
part is gone for an observer with $\mathbf{v} = \mathbf{E}\times\mathbf{B}/\mathbf{E}^2$. If
it is mostly magnetic, the electric part is gone for
$\mathbf{v} = \mathbf{E}\times\mathbf{B}/\mathbf{B}^2$. We will meet this second velocity in
the next chapter, where it is the speed at which charges drift.

## Maxwell, once more

In Chapter 5, the four equations of Maxwell became one,
$(\partial_t + \nabla)F = \rho - \mathbf{J}$. Two things were strange about it. Time was
added to the vectors of space like a number, and there was an unexpected minus sign. In
spacetime, both disappear.

The vector derivative of Chapter 1 is a sum over directions. For each, there is the inverse
of the basis vector and the change of the field along it. The inverse of $\gamma_0$ is
itself, and that of $\gamma_k$ is $-\gamma_k$:

$$
\nabla = \gamma_0\thinspace \partial_t - \gamma_1\thinspace \partial_x - \gamma_2\thinspace \partial_y - \gamma_3\thinspace \partial_z
$$

From now on, $\nabla$ is this operator, and the derivative of space gets an arrow,
$\vec\nabla$. Charge and current are the parts of one vector,
$J = \rho\gamma_0 + J_1\gamma_1 + J_2\gamma_2 + J_3\gamma_3$. A charge at rest is a current
in the direction of time. Then

$$
\nabla F = J
$$

contains all of electromagnetism. To see that it is the old equation, multiply by $\gamma_0$
from the left. Since $-\gamma_0\gamma_k = \gamma_k\gamma_0 = \mathbf{e}_k$, we get
$\gamma_0\nabla = \partial_t + \vec\nabla$. And for the current,
$\gamma_0\gamma_k = -\mathbf{e}_k$ gives $\gamma_0 J = \rho - \mathbf{J}$. The time was
added like a number because an observer had multiplied by the direction of time, and the
minus sign comes from exchanging two vectors.

The library does not need a new function for this. `vector_derivative` from Chapter 1 works
in every algebra whose vectors have inverses. The program evaluates it for the field of a
moving charge, with random velocities at random events:

```rust
let mut random = Random::new(11);
let largest = (0..1000)
    .map(|_| {
        let u = Versor::boost(random.vector3() * 0.1).velocity();
        let x = event(random.between(-1.0, 1.0), random.vector3() * 0.2);
        let field = |x| charge(constant(u), x);
        vector_derivative::<Sta>(field, x).deviation(&Spacetime::zero())
    })
    .fold(0.0, f64::max);
println!("\nnabla F is zero away from the charge: {}", largest < 1e-9);
```

```text
nabla F is zero away from the charge: true
```

The product of the vector $\nabla$ and the area $F$ has two grades. $\nabla\cdot F$ is a
vector and equal to $J$. $\nabla\wedge F$ is a volume and zero. These are the two halves in
which most books write the theory: the first contains the charges, and the second says that
there are no magnetic ones.

**Charge is conserved**, by the shortest of all proofs. Apply $\nabla\cdot{}$ to the first
half. As in Chapter 5, the divergence of a divergence is zero, so $\nabla\cdot J = 0$.

**The potential** is a vector $A$ with $F = \nabla\wedge A$. This satisfies the second half
automatically, because $\nabla\wedge\nabla\wedge A = 0$. If we also choose
$\nabla\cdot A = 0$, which the freedom in $A$ permits, then $F = \nabla A$, and Maxwell's
equation becomes

$$
\nabla^2 A = J, \qquad \nabla^2 = \partial_t^2 - \vec\nabla^2
$$

These are four separate wave equations, one for each component. This is the reason why the
antennas of Chapter 5 were called "one integral": a wave equation with a known source can be
solved by adding up what arrives from each piece of the source, with the delay of light. For
static fields, $\gamma_0 A = \phi - \mathbf{A}$ is the potential $P$ of Chapter 4, with the
same strange minus sign and the same explanation.

## Energy and momentum

In Chapter 5, the product $\frac12 F\widetilde{F}$ gave the energy and its flow. It used the
reverse of the algebra of space, which leaves $\mathbf{E}$ alone and changes the sign of
$I\mathbf{B}$. In spacetime, both are areas, and the reverse changes the sign of both. To
get the old result, $\gamma_0$ has to be brought in, and this is natural, since energy is
something that an observer measures:

$$
T(u) = \tfrac12 F u \widetilde{F}
$$

This is a vector, for every $u$: the energy and momentum per volume that the observer $u$
finds. For $\gamma_0$, its parts are

$$
T(\gamma_0)\thinspace \gamma_0 = \tfrac12(\mathbf{E}^2 + \mathbf{B}^2) + \mathbf{E}\times\mathbf{B}
$$

As a function of a vector with a vector as its value, $T$ is a linear map. Books call it the
energy–momentum tensor and write it with ten components. Here it is a sandwich with the
field itself as the bread. For a direction of space $n$ in place of $u$, it gives, up to the
sign, the force on a wall that is perpendicular to $n$.

How much energy does a wave of light have for an observer who runs after it?

```rust
/// The energy and the momentum per volume for an observer: `½ F u F̃`.
fn flow(field: Field, u: Spacetime) -> Spacetime {
    let field = Spacetime::from(field);
    field * u * field.reverse() * 0.5
}
```

```text
speed   energy of the wave   e^(-2α)
  0.0               1.0000   1.0000
  0.5               0.3333   0.3333
  0.9               0.0526   0.0526
```

The energy per volume falls by $e^{-2\alpha}$. But a flash of light is also *longer* for
this observer, by the factor $e^\alpha$. So the energy of the whole flash changes by
$e^{-\alpha}$. This is exactly the factor by which the frequency changes, according to
Chapter 9. Energy and frequency of a flash of light have the same ratio for all observers.
Einstein noted this in 1905 and called it remarkable. A few months before, he had proposed
that the energy of light comes in portions proportional to the frequency, and if the ratio
had depended on the observer, that idea would have been dead.

## At work: a flow meter without moving parts

How much water flows through a pipe? One can put a small wheel into it. It gets dirty, it
wears out, and in blood or acid it is not an option at all.

An electromagnetic flow meter uses this chapter. A coil outside the pipe makes a magnetic
field across it. The water moves through this field, and for the water, there is an electric
field $\mathbf{v}\times\mathbf{B}$, perpendicular to both. Its ions are pulled apart until
the charges on the walls balance it. Two electrodes measure the voltage. With 10 millitesla,
a pipe of 10 centimeters, and water at 1 meter per second, it is

$$
0.01\thinspace \mathrm{T}\cdot 1\thinspace \mathrm{m/s}\cdot 0.1\thinspace \mathrm{m} = 1\thinspace \mathrm{mV}
$$

This is easy to measure, proportional to the average speed, and it does not depend on
density, pressure or temperature. Michael Faraday tried to measure the flow of the Thames in
this way in 1832, with the magnetic field of the Earth and two plates in the river at
Waterloo Bridge. His galvanometer moved all the time, but for other reasons: differences in
the purity and the temperature of the water, and in the plates. He gave up, but the idea was
right. Today it is used in waterworks and in heart surgery.

The factor $\gamma$ differs from 1 by less than $10^{-17}$ here. It is an application of
relativity all the same, because of the term $\mathbf{v}\times\mathbf{B}$, which is not
small.

## Common confusions

**"Magnetic fields are only an illusion caused by relativity."** They are as real as the
depth of a box, which also depends on where you stand. If $\mathbf{E}\cdot\mathbf{B} \ne 0$
or $\mathbf{B}^2 > \mathbf{E}^2$, no observer can make $\mathbf{B}$ disappear. What is real
without any doubt is $F$.

**"The field moves with the charge."** A field does not move. It has a value at each event.
For a uniformly moving charge the *pattern* moves, like the pattern of light in a wave.

**"Is the reverse of $F$ equal to $-F$ or not?"** In spacetime, yes: every area changes its
sign. In the algebra of space, $F$ is a vector plus an area, and only the area does. The two
operations differ by a sandwich with $\gamma_0$. When a formula from Chapters 1 to 7 is
taken over into spacetime, this is the place where signs go wrong.

**"Is $\nabla F = J$ better than four equations?"** For deriving things, yes. For a
calculation with given coils and capacitors, an engineer uses $\mathbf{E}$ and $\mathbf{B}$
and is right to do so. Chapter 7 did the same with its two leaps.

## Summary

- The electromagnetic field is an area $F$ of spacetime. An observer $u$ splits it into
  $\frac12(F - uFu)$ and $\frac12(F + uFu)$, electric and magnetic.
- A moving observer measures $\widetilde{L}FL$. The parts across the motion are multiplied
  by $\gamma(1 - \mathbf{v})$, and this mixes them.
- A charge with the velocity $u$ has the field $q\thinspace x\wedge u/4\pi r^3$, with
  $r^2 = (x\cdot u)^2 - x^2$.
- All agree on $F^2$, that is, on $\mathbf{E}^2 - \mathbf{B}^2$ and
  $\mathbf{E}\cdot\mathbf{B}$. Light has $F^2 = 0$ for everybody.
- Maxwell's equation is $\nabla F = J$. With a potential, $F = \nabla\wedge A$.
- The energy and momentum per volume that $u$ finds is $\frac12 Fu\widetilde{F}$.

## Exercises

1. A capacitor has the field $\mathbf{E} = E\thinspace \mathbf{e}_2$ between its plates. Somebody
   flies along $\mathbf{e}_2$, from one plate to the other. What does this observer measure?
   What if the flight is along $\mathbf{e}_1$? Explain the difference with the length of the
   plates. *Hint:* the field depends on the charge per area, and lengths shrink only along
   the motion.

2. Show directly that $uFu$ is an area again if $F$ is one, and that it is what the mirror
   formula of Volume 1, Chapter 6 makes of the area. What happens to $\mathbf{E}$ and
   $\mathbf{B}$ in it? *Hint:* the reverse of a product, and $u^2 = 1$. Think of a mirror
   for time.

3. The Earth's magnetic field over Central Europe has a vertical part of about 45
   microtesla. An airliner with a wing span of 60 meters flies at 250 m/s. Which voltage is
   there between the tips of the wings? Why can it not light a lamp in the cabin? *Hint:*
   the wires to the lamp move with the aircraft.

4. Two charges fly side by side with the same velocity $v$ at the distance $d$. Calculate
   the force between them in the frame of the charges, and then with the electric and the
   magnetic field of `ch11_moving_observer`. How are the two related, and why do parallel
   beams of electrons in an accelerator repel each other less, the faster they are? *Hint:*
   at 90°, the electric field is larger by $\gamma$, and the magnetic force cancels the
   fraction $v^2$.

5. Show that the energy and its flow transform as a vector of spacetime with
   $e^{-2\alpha\mathbf{e}_1}$ on one side, if the flow is along $\mathbf{e}_1$, by using
   $F' = \gamma(1 - \mathbf{v})F$. Derive the rapidity of the calm observer. *Hint:*
   $w + \mathbf{S} = \frac12 F F^\dagger$, where the dagger is the reverse of space, and
   $(1 - \mathbf{v})^\dagger = 1 - \mathbf{v}$.

6. Write the potential of a moving charge, $A = q\thinspace u/4\pi r$ with $r$ as in the text, as a
   function for dual numbers. Check with `vector_derivative` that $\nabla\cdot A = 0$ and
   $\nabla A = F$. *Hint:* the function `charge` needs only a few changes. The result has no
   part of grade 0.
