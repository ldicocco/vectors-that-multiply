# Chapter 19 · Gauge Fields and Gravity: An Outlook

A potential can be changed without changing the field. Chapter 4 called that a blemish. A
wave function can be turned by a constant angle without changing anything measurable.
Chapter 17 drew the conservation of charge from it. The two freedoms belong together. If we
insist that the angle may be chosen independently at every point, we need a field that
compensates the choice, and it is the electromagnetic one.

The idea has proved to be extraordinarily fruitful. The forces inside the atomic nucleus are
described by it, and gravity can be. This chapter is an outlook. It explains the principle
in full, calculates two applications, and then reports on work that goes beyond this book.

**In this chapter you will learn:**

- what it means to make a symmetry local;
- how electromagnetism follows from a rotation that varies from place to place;
- why potentials matter even where the field is zero;
- what curvature is, by carrying a vector around a loop;
- why clocks run faster in a satellite;
- how gravity has been formulated as a gauge theory in flat spacetime, and how that relates
  to Einstein's theory.

## From global to local

The state of an electron is $\psi$, and the factor $e^{\alpha I\sigma_3}$ on the right turns
its phase. As long as $\alpha$ is the same everywhere, nobody notices. In Chapter 17 we
asked why it should have to be the same. The phase is an angle, and an angle is counted from
some direction. Everybody is free to choose that direction. Why should all the points in the
world have agreed on it?

Let the angle depend on time and place, $\psi' = \psi\thinspace e^{\alpha I\sigma_3}$ with a function
$\alpha(x)$. The derivative of the product has an additional term:

$$
\nabla\psi' = (\nabla\psi + \nabla\alpha\enspace \psi\thinspace I\sigma_3)\thinspace e^{\alpha I\sigma_3}
$$

and the equation of Dirac is spoiled. The program inserts a wave into the equation and
prints what is left. It turns the phase by nothing, by a constant angle, and by an angle
that was chosen without any reason:

```rust
/// The same angle everywhere.
fn constant_angle(_: Moving) -> Dual {
    Dual::from(0.8)
}

/// An angle that depends on time and place, chosen without any reason.
fn local_angle(x: Moving) -> Dual {
    let [t, x, y, z] = [0, 1, 2, 3].map(|k| x[Blade::vector(k)]);
    t.sin() * x + (y * z).cos()
}
```

```text
phase        without A   with eA = -∇α
none            0.0000          0.0000
constant        0.0000          0.0000
local           1.3768          0.0000
```

The middle column shows the damage. The last column shows the repair. If the equation
contains a potential, $\nabla\psi\thinspace I\sigma_3 - eA\psi = m\psi\gamma_0$, then the additional
term can be absorbed by it:

$$
\psi' = \psi\thinspace e^{\alpha I\sigma_3}, \qquad eA' = eA - \nabla\alpha
$$

Together, the two changes leave the equation as it was. This can be read in two ways. If we
know electromagnetism, it says that the freedom to choose the potential and the freedom to
choose the phase are the same freedom. If we do not know it, it is a *derivation*. Whoever
demands that the phase may be chosen freely at each place must introduce a vector field $A$,
and the simplest way in which it can act on the electron is exactly this one. The conserved
current and the form of the force follow, and so does the fact that the value of $A$ at a
point cannot be measured. Only the size of the charge remains to be found by an experiment.

Hermann Weyl had this idea in 1929. (Eleven years before, he had tried it with a scale
instead of a phase, which is where the word *gauge* comes from. It did not work, but the
name has remained.)

## What a potential does

One can see it in a picture. Think of a grid. At each point, there is a value of $\psi$ with
its phase, drawn as the hand of a small clock. Each clock has its own zero, so it makes no
sense to compare two hands directly. For each edge, we need a rule that says how the two
zeros are related. This rule is the potential. It is a small rotation, and it belongs to the *edge*:

![The phase belongs to the points, the potential to the edges, and the field to the faces.](../images/ch19-edges.svg)

The derivative of an electron has to use the rule. Instead of $a\cdot\nabla\psi$ we write

$$
D_a\psi = a\cdot\nabla\psi + e\thinspace (a\cdot A)\thinspace \psi\thinspace I\sigma_3
$$

This is called the **covariant derivative**. It compares the value at the next point,
carried back with the rule, with the value here. The equation of Dirac contains only this
derivative (Exercise 1). If you change the zero of the clocks, the rules on the edges change
with it, and $D_a\psi$ is only turned by the angle of its own place.

In Chapter 3, a vector field on a grid had its values on the edges and a field of areas on
the faces. There, it was a matter of integration. Here is a deeper reason. A potential
relates two neighbors. And the particle physicists of Chapter 16 store the field of the
strong force on the edges because there is no other place where a rule for comparison could
be.

Now go around a face, along four edges, and take the clock with you. Do you come back with
the same phase? If the rules only describe different zeros, yes. The changes cancel. If not,
no choice of zeros can remove the difference, and there is something real inside. For a
small loop, it is the area times $\nabla\wedge A$. In formulas, the two derivatives do not
commute:

$$
D_aD_b\psi - D_bD_a\psi = e\thinspace \bigl((a\cdot F)\cdot b\bigr)\thinspace \psi\thinspace I\sigma_3
$$

The electromagnetic field is what remains if one goes around in a circle.

## Two ways around a magnet

If the phase along a way is changed by the potential, one should be able to see it, even
where there is no field. Yakir Aharonov and David Bohm described the experiment in 1959.
(Werner Ehrenberg and Raymond Siday had seen the effect in their equations ten years
earlier.) A beam of electrons is split. One half passes above and the other below a long
thin coil, and then they meet. The magnetic field is only inside the coil, where no electron
ever goes. The potential goes around the coil outside:

![Two ways around a thin coil. The field is inside, and the potential goes around it.](../images/ch19-two-ways.svg)

On a way with $D_a\psi = 0$, the phase grows by the integral of $e\thinspace \mathbf{A}$ along the
way. The program adds it up:

```rust
/// The phase that an electron collects on its way from the left to the right.
fn collected(
    potential: impl Fn(Vector2) -> Vector2,
    way: impl Fn(f64) -> Vector2,
) -> f64 {
    let steps = 4000;
    let points: Vec<_> = (0..=steps)
        .map(|k| way(f64::from(k) / f64::from(steps)))
        .collect();
    let parts = points.windows(2).map(|ends| {
        let middle = (ends[0] + ends[1]) / 2.0;
        potential(middle).dot(ends[1] - ends[0])
    });
    parts.sum()
}

/// A way from `-4 e1` to `4 e1` that passes the coil at some height.
fn arc(height: f64) -> impl Fn(f64) -> Vector2 {
    move |s| Vector2::new(8.0 * s - 4.0, 4.0 * height * s * (1.0 - s))
}
```

```text
flux   above   below   difference   brightness
   0     0.0     0.0          0.0         1.00
0.25   -45.0    45.0        -90.0         0.50
 0.5   -90.0    90.0       -180.0         0.00
0.75  -135.0   135.0       -270.0         0.50
   1  -180.0   180.0       -360.0         1.00
```

The difference depends on the magnet between the ways. If the flux grows by a quarter of the
unit $2\pi/e$, the bright spot in the middle fades to one half, and with half a unit it is
dark. (As in Chapter 13, the brightness is the squared length of the sum.) The electrons
have never touched the field, and yet they know what is in the coil.

The experiment was done for the first time in 1960 by Robert Chambers. Critics suspected
that a bit of the field had leaked out. In 1986, Akira Tonomura and his colleagues enclosed
a magnetic ring completely in a superconductor, which lets no field through. The effect
remained.

What exactly does the electron feel? The second part of the program compares different ways
and different potentials:

```text
ways, flux ¼             first  second   difference
on both sides            -45.0    45.0        -90.0
far away on both sides   -45.0    45.0        -90.0
both above               -45.0   -45.0          0.0
another potential          0.8    90.8        -90.0
```

The shape of the ways does not matter, as long as the coil is between them. If both ways
pass above, there is no difference. If somebody uses another potential for the same field,
the two phases change, but not their difference. So it is not the potential at some place
that can be observed. It is the *loop*. By the theorem of Chapter 2, the integral around it
is the flux inside. The potential says too much, because we can change it without a
consequence. The field at the place of the electron says too little, because it is zero. The
loops say exactly what can be known.

## Curvature

The same construction is much older in geometry. Take a globe and an arrow that lies flat on
its surface. Carry it from the equator to the pole, along another meridian back to the
equator, and home. On the way, never turn it: at each step, it stays as parallel to itself
as the surface permits. When you come home, it has turned:

![An arrow is carried around a triangle with three right angles and comes back turned by 90°.](../images/ch19-sphere.svg)

With rotors, "as parallel as possible" is simple. From one point to the next one nearby, use
the smallest rotation that takes the first point to the second. That is what
`Rotor3::between` does, and a way is a product:

```rust
/// The rotor that carries everything along a way on the unit sphere, by the shortest
/// rotation from each point to the next.
fn carry(way: &[Vector3]) -> Option<Rotor3> {
    let mut steps = way.windows(2).map(|ends| Rotor3::between(ends[0], ends[1]));
    steps.try_fold(Rotor3::IDENTITY, |total, step| Some(step? * total))
}
```

```text
loop                               turn    area
triangle with three right angles  90.00   90.00
the same, backward               -90.00  -90.00
circle, 10° from the pole          5.47    5.47
circle, 41.15° (Paris)            88.92   88.92
circle, 50°                      128.60  128.60
```

The angle is equal to the area that was enclosed, for each loop, whatever its shape. (The
area is measured here in units of the squared radius, and written in degrees like the
angle.) A loop in the opposite direction turns the arrow back. On a flat map, no arrow would
turn, and this can be used the other way round. A being that lives in the surface and cannot
see the sphere from outside can carry arrows around loops and conclude that its world is
curved. It can even measure the radius. No outer space is needed.

So **curvature** says how much something turns if it is carried around a small area. On a
surface, one number at each point is enough. In a space with more dimensions, the area has a
direction, and the turn happens in a plane. So curvature is a linear map with a bivector as
input and a bivector as output. Bernhard Riemann laid the foundation in 1854. In index
notation, it is the tensor with four indices that makes students of relativity despair: two
for the area and two for the plane of the turn.

Foucault's pendulum in Volume 2, Chapter 2 is an example. Once a day, the Earth carries it
around a circle of latitude. Nobody turns its plane, and yet after a day it has turned
against the floor. The line "Paris" in the table says how much: the pendulum is turned by 88.92°,
relative to the stars, and the floor by 360°. The difference is 271° per day, or 11° per
hour, as we calculated then with the Coriolis force.

Compare the two constructions of this chapter:

| | Phase | Direction |
|---|---|---|
| what is carried | $\psi$ | a vector, or a frame |
| choice at each point | the zero of the clock | the orientation of the axes |
| rule for neighbors | the potential $eA$ | a rotation for each step |
| around a loop | the field $F$ | the curvature |
| a rotor acts | from the right, in one plane | from the left, in all planes |

The other forces of nature fit into this table, too. For the strong force, the state of a
quark has three complex numbers, and the rule on an edge is a rotation of these three. For
the weak force, it is a rotation of two. Such rotations do not commute. Because of that, the
fields act on themselves, and the equations are much harder to solve than Maxwell's. Chen
Ning Yang and Robert Mills wrote them down in 1954.

## Gravity

Can gravity be found in the same way? The last column of the table suggests it. $\psi$ can
also be multiplied by a rotor from the *left*, and then the electron is turned or boosted.
If this rotor may be chosen freely at every place, we need a rule for the neighbors again.
This time it is a rate of turning for each direction, a bivector $\Omega(a)$ that depends
linearly on the direction $a$:

$$
D_a\psi = a\cdot\nabla\psi + \tfrac12\thinspace \Omega(a)\thinspace \psi
$$

A rate of turning in spacetime is an acceleration together with a rotation. We know it from
Chapter 10. The pilot of the accelerated ship feels a weight, although the ship is far from
any star. Albert Einstein's happiest thought, as he said, was to read this backward. Whoever
feels a weight on the ground cannot distinguish it, in a small room, from an acceleration.
Gravity is what one feels if the neighboring frames do not fit together in the simple way.

### Clocks in a tower

One consequence can be calculated with what we have. A light signal goes from the floor of
the accelerated ship to the ceiling, over the height $h$. While it is on its way, the ship
gains the speed $gh$ (with $c = 1$). So the ceiling runs away from the signal, and by the
Doppler effect of Chapter 9 the signals arrive less often than they were sent, by the factor
$1 - gh$. The clock on the ceiling, therefore, sees the one on the floor going slower.

If gravity cannot be distinguished from this, the same is true for a tower on Earth. In
1960, Robert Pound and Glen Rebka measured it at Harvard, with a height of 22.5 meters. The
effect is 2.5 parts in $10^{15}$.

### Gauge theory gravity

In 1998, Anthony Lasenby, Chris Doran and Stephen Gull published a theory of gravity that
takes this path to its end, with the algebra of Chapter 8. Spacetime itself remains flat, as
in this volume. On it, there are two gauge fields. One says how the vectors measured at a
place are related to the coordinates. It is needed because the labels of the events can be
chosen freely. The other is $\Omega(a)$ and belongs to the free choice of a rotor. From the
second one, one goes around a loop and gets the curvature, a linear map from areas to areas:

$$
R(a\wedge b) = a\cdot\nabla\thinspace \Omega(b) - b\cdot\nabla\thinspace \Omega(a) + \Omega(a)\times\Omega(b)
$$

(for constant $a$ and $b$, and with the first field left out). The first two terms are those
of electromagnetism. The third appears because rotors do not commute. Then one writes down
the simplest density, with a number formed from $R$, and varies both fields, as in Chapter 16.

How does this compare with Einstein's theory of 1915? There, the geometry of spacetime
itself is curved, and there is no flat background. According to the authors, both give the
same answers wherever general relativity has been tested: the orbits of the planets, the
bending of light, and gravitational waves. Differences concern the role of the spin of
matter, and questions about the whole of space, such as the interior of black holes.

You should know how to judge this. General relativity is the standard theory, with a century
of literature and a large community. Gauge theory gravity is the work of a small group. It
shows that the geometric algebra of spacetime is rich enough for gravity, and some
calculations become shorter in it, for example with electrons near a black hole. Whether
flat or curved is the better way to think is, as long as the predictions agree, not a
question that an experiment decides. This book cannot decide it either. If you want to learn
gravity, start with a book on general relativity. You will recognize many things.

## At work: 38 microseconds a day

A satellite for navigation is a clock that says where it is and what time it is. An error of
one microsecond is an error of 300 meters. In Chapter 8, we found that the clocks lose 7.2
microseconds per day because they move. Now we can add the second part.

The height is too large to calculate with a constant $g$. The product $gh$ is the energy
that is needed to lift one kilogram. For large heights, it becomes $GM(1/R - 1/r)$, from the
radius of the Earth to that of the orbit. In our units, $GM$ for the Earth is a length, 4.435
millimeters:

$$
4.435 \cdot 10^{-3}\thinspace \text{m}\left(\frac{1}{6.371\cdot10^6\thinspace \text{m}} - \frac{1}{26.56\cdot10^6\thinspace \text{m}}\right) = 5.29 \cdot 10^{-10}
$$

By this share, the clocks in orbit run faster than ours. A day has 86 400 seconds, which
makes 45.7 microseconds. Subtract the 7.2 microseconds, and 38.5 remain. Without a
correction, each measured distance would be wrong by eleven kilometers after a single day.
The error is the same for all satellites, so a receiver could remove most of it. But the
time that it shows would be wrong, and so would be every calculation that needs the true
time. So the clocks are built to run slower by this amount. They are set to 10.229 999 995
43 MHz on the ground instead of 10.23 MHz, and in orbit they are right. When the first such
satellite was launched in 1977, not all engineers believed it, and the correction could be
switched off. After twenty days they switched it on.

## Common confusions

**"Gauge symmetry is a symmetry of nature, like rotations."** Rotate an experiment, and you
have another experiment with the same result. Change the gauge, and you have the *same*
experiment, described differently. It is a freedom of the description. That makes it the
more remarkable that it determines the form of the forces.

**"The effect of Aharonov and Bohm proves that the potential is real."** It proves that the
field at the place of the electron is not enough. The value of the potential at a point
still cannot be measured. What is real, if you want to use this word, is what belongs to
loops.

**"A curved surface has to be curved into something."** The arrows carried around loops know
nothing of an outside. A cylinder looks curved from outside, and no arrow turns on it. In
this sense it is flat.

**"In gauge theory gravity there is no curvature, because spacetime is flat."** There is a
map $R(a\wedge b)$, and it is not zero. What is a property of spacetime in one theory is a
field on spacetime in the other.

## Summary

- If the phase of $\psi$ may be chosen freely at each event, a vector field is needed that
  relates neighbors. It is the potential, and $eA' = eA - \nabla\alpha$.
- The covariant derivative $D_a$ contains this rule. Two such derivatives do not commute,
  and the difference is the field $F$.
- Electrons that pass a coil on two sides notice the flux between the ways. Only loops can
  be observed.
- Curvature is the turn of something that is carried around a small area: a linear map from
  bivectors to bivectors.
- If rotors may be chosen freely at each event, the rule for neighbors is a rate of turning,
  and the result is gravity.
- Clocks run faster at a greater height, in a tower and in a satellite.

## Exercises

1. Show that $\nabla\psi\thinspace I\sigma_3 - eA\psi$ is $\gamma^\mu D _\mu\psi\thinspace I\sigma_3$, where
   $D _\mu$ is $D_a$ with $a = \gamma _\mu$. *Hint:* $\gamma^\mu(\gamma _\mu\cdot A) = A$, and
   $I\sigma_3$ squares to $-1$.

2. Derive the formula for $D_aD_b\psi - D_bD_a\psi$, for constant $a$ and $b$. *Hint:* most
   terms cancel. For the rest, use
   $a\cdot(\nabla\wedge A) = a\cdot\nabla A - \nabla(a\cdot A)$.

3. In a superconductor, the electrons form pairs with the charge $2e$. Why is the flux
   through a superconducting ring always a multiple of $2\pi\hbar/2e$? How large is that in
   SI units?
   *Hint:* after one trip around the ring, the phase must fit to itself.

4. Take three points on a sphere, and calculate the three angles of the triangle. How is the
   sum of the angles related to the turn of a carried arrow? Check it with `polygon` in
   `ch19_curvature`. *Hint:* the arrow keeps its angle to each side. For the triangle in the
   picture, the sum is 270°.

5. Make a cone of paper, by cutting out a wedge with the angle $\delta$ from a disk. Carry
   an arrow around the tip, and around a loop that does not contain the tip. Compare with
   the electrons and the coil. *Hint:* the paper is flat everywhere except at one point.
   Open the cone and draw on the flat paper.

6. By how much does a clock on Mount Everest (8849 meters) run ahead of a clock at the sea
   in one year? *Hint:* use $gh/c^2$. Is the motion of the clocks with the Earth important?
