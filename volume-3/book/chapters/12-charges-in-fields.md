# Chapter 12 · Charges in Fields

The force on a charge is $q(\mathbf{E} + \mathbf{v}\times\mathbf{B})$. The magnetic part is
always perpendicular to the motion, so it turns the velocity and never changes the speed. In
spacetime the electric part does the same thing. The velocity has length one, and all a
force can do to a vector of fixed length is turn it. An electromagnetic field, then, is a
rate of turning. That is what an area is for, and the equation of motion becomes the
equation of a rotor.

This view explains in a few lines why charges drift sideways in crossed fields, how to build
a filter for velocities, and what a good simulation program has to look like. It also gives
a first answer to the question of what the spin of an electron does while the electron
flies.

**In this chapter you will learn:**

- how the force on a charge becomes the equation of a rotor;
- the exact motion in constant fields: circles, spirals, hyperbolas, drifts;
- how to measure the ratio of charge and mass of the electron with two coils;
- the integrator that plasma physicists use, and why it is a rotor step;
- how the magnetic field of the Earth keeps protons prisoner;
- how the same rotor carries a spin, and what the number 2 has to do with it.

## The force as a rate of turning

What could the force on a charge look like in spacetime? It should depend on the field $F$
and the velocity $v$, and it has to be a vector. The product of an area and a vector has a
vector in it, the contraction. So the simplest law is

$$
m\dot{v} = q\thinspace F\cdot v, \qquad F\cdot v = \tfrac12(Fv - vF)
$$

with the dot for the derivative by the particle's own time. It is also the correct one. To
check it, split it as in Chapter 10. With $p = mv$ and the relation $dt = \gamma\thinspace d\tau$
between the times, the two parts are

$$
\frac{dE}{dt} = q\thinspace \mathbf{E}\cdot\mathbf{v}, \qquad
\frac{d\mathbf{p}}{dt} = q(\mathbf{E} + \mathbf{v}\times\mathbf{B})
$$

The second is the known force. The first says that only the electric field does work, and
Newton's mechanics had to derive it separately. You get both or none.

The law has the form $\dot{v} = \Omega\cdot v$ with the area

$$
\Omega = \frac{q}{m}F
$$

In Chapter 10, an area $\Omega$ was the rate at which a traveler's frame turns. The field *is*
such a rate, up to the ratio of charge and mass. So we do not follow the velocity but a
rotor $L$, with $v = L\gamma_0\widetilde{L}$ and

$$
\dot{L} = \frac{q}{2m}\thinspace F L
$$

The electric half of $F$ generates boosts, and the magnetic half rotations. Both act on the
same rotor, by the same rule. The rotor equation says slightly more than the force law. It
also tells how the other three axes of the frame move, and there are other choices that give
the same $v$. We come back to this at the end.

(The action of Chapter 10 needs one term more as well. It is
$S = -\int(m + q\thinspace A\cdot v)\thinspace d\tau$ with the potential $A$ of the field. The curious thing
is that the potential appears, and not the field. Chapter 19 will begin here.)

## Constant fields, solved

If $F$ does not change along the way, the rotor equation is solved by an exponential, as in
Volume 1, Chapter 16:

$$
L(\tau) = e^{qF\tau/2m}\thinspace L_0
$$

One formula, and all the motions that a course on electromagnetism treats one by one:

| Field | Motion |
|---|---|
| only $\mathbf{E}$ | the hyperbola of Chapter 10, constant felt acceleration $qE/m$ |
| only $\mathbf{B}$ | a circle, or a spiral if there is a velocity along $\mathbf{B}$ |
| $\mathbf{E}$ parallel to $\mathbf{B}$ | the two exponentials commute: a spiral that gets longer and longer |
| $\mathbf{E}$ perpendicular to $\mathbf{B}$ | a drift, or a hyperbola |
| light, $F^2 = 0$ | the series ends: $L = (1 + qF\tau/2m)\thinspace L_0$ |

In a magnetic field, the rate is $qB/m$ by the clock of the particle and $qB/\gamma m$ by
ours. As long as the particle is slow, the time for one turn does not depend on its speed.
This made the cyclotron possible, in which particles are kicked forward twice in every turn,
at a fixed frequency. When they get fast, they fall behind the beat. Bigger accelerators
have to adjust the frequency or the field.

### Crossed fields

Let $\mathbf{E}$ and $\mathbf{B}$ be perpendicular and $\mathbf{E}$ the weaker one. Chapter
11 found an observer who sees only a magnetic field. This observer moves with

$$
\mathbf{v}_d = \frac{\mathbf{E}\times\mathbf{B}}{\mathbf{B}^2}
$$

For this observer, every charge moves in circles, or along the field, or not at all. For us,
all of this happens in addition to the velocity $\mathbf{v}_d$. So the charge drifts, *perpendicular*
to the electric force that pulls it. We have found this without solving an equation. The
program takes $\mathbf{E} = 0.1\thinspace \mathbf{e}_2$ and $\mathbf{B} = \mathbf{e}_3$ and different
velocities along $\mathbf{e}_1$:

```text
start velocity   average   largest distance from the straight line
          0.00      0.10                 0.202
          0.05      0.10                 0.101
          0.10      0.10                 0.000
          0.30      0.10                 0.423
```

![Three charges in crossed fields, with different velocities at the start. The magnetic field points out of the page.](../images/ch12-drift.svg)

The average is always 0.1, in the direction $\mathbf{e}_2\times\mathbf{e}_3 = \mathbf{e}_1$.
The charge and the mass do not appear in the formula. Positive and negative, heavy and light
particles all drift together.

A charge that has the drift velocity from the start flies straight ahead, and all others are
deflected. With a narrow opening at the end, this is a **filter for velocities**. Joseph
John Thomson used crossed fields in 1897 to measure the velocity of the rays in a vacuum
tube, and then the ratio of charge and mass of their particles. So the electron was
discovered.

If the electric field is stronger, no observer sees a magnetic field alone, but one sees an
electric field alone. For this observer, the charge flies away on a hyperbola, and so it
does for us.

## Two coils and a beam

The experiment can be done in school. In Chapter 4 we built a pair of coils with a field of 0.779
millitesla per ampere. Between them stands a glass ball with a little gas. A beam of
electrons, accelerated by a few hundred volts, makes the gas glow, and one sees a circle.
Its diameter can be measured with a ruler.

The program sends one electron through the field of the coils, calculated piece by piece as
in Chapter 4. Each of the 130 turns of wire carries a current of 1 ampere:

```rust
/// How wide is the circle of an electron in the coils of Chapter 4?
fn diameter(volts: f64) -> f64 {
    // The electron, in units with meters for time and length, and tesla times c.
    let charge_to_mass = -1.758_820e11 / 299_792_458.0;
    let gamma = 1.0 + volts / 510_999.0;
    let axes = [Vector3::E1 * 0.15, Vector3::E2 * 0.15];
    let coils: Vec<_> = [-0.075, 0.075]
        .into_iter()
        .flat_map(|z| ring(4e-7 * PI * 130.0, Vector3::E3 * z, axes, 90))
        .collect();
    let rate = |x: Spacetime| {
        let (_, place) = time_and_place(x);
        Spacetime::from(static_field(&coils, place)) * charge_to_mass
    };
    let start = Traveler {
        place: event(0.0, Vector3::E2 * -0.06),
        frame: Versor::boost(Vector3::E1 * gamma.acosh()),
    };
    // Follow the beam until it has turned around and crosses the line above the start.
    let place = |electron: Traveler| time_and_place(electron.place).1;
    let mut electron = start.step(0.01, rate);
    while place(electron).x > 0.0 {
        electron = electron.step(0.01, rate);
    }
    (place(electron) - place(start)).length()
}
```

```text
volts   diameter of the beam (cm)
  100   8.7
  200   12.4
  300   15.7
```

In a perfectly uniform field, the diameter for 200 volts would be $2mv/eB = 12.2$
centimeters. The difference to 12.4 is due to the field, which is a little weaker away from
the center. If you measure the voltage, the current and the diameter, you know $e/m$,
although a single electron weighs only $10^{-30}$ kilograms.

This `electron` is the `Traveler` of Chapter 10, without any change. Its `step` turns the
frame by the field in the middle of the step. All that is new is the rate, $F$ times the
ratio of charge and mass.

## Steps that turn

In a fusion reactor, in the wind of the Sun or in an accelerator, there are more charges
than anyone can count. Programs follow a sample of billions, for millions of turns, with
perhaps twenty steps for each. Everything depends on the quality of a single step.

In 1970, Jay Boris described the one that is still used in nearly all of them. It works with
the momentum per mass $\gamma\mathbf{v}$ and our time:

1. half of the push by the electric field;
2. the turn by the magnetic field;
3. the other half of the push.

```rust
/// The step of Boris, for the place and the momentum `γv`.
fn boris(state: Motion<Vector3>, dt: f64) -> Motion<Vector3> {
    let gamma = |p: Vector3| (1.0 + p.length_squared()).sqrt();
    let drift = |x: Vector3, p: Vector3| x + p * (dt / 2.0 / gamma(p));
    let middle = drift(state.position, state.velocity);
    let [e, b] = split(field(middle));
    let p = state.velocity + e * (dt / 2.0);
    let turn = Rotor3::exp(b.plane() * (-dt / gamma(p)));
    let p = turn.rotate(p) + e * (dt / 2.0);
    Motion {
        position: drift(middle, p),
        velocity: p,
    }
}
```

You have seen this pattern several times. It is the symmetric splitting of Volume 2: two
motions that cannot be done at the same time are done in turns, each of them exactly. In
Chapter 11 of that volume, the motion of a rigid body was split into three rotations. Here,
the exponential of the sum $\mathbf{E} + I\mathbf{B}$ is replaced by exponentials of the
parts. (Boris himself avoided the sine and the cosine and turned by an angle whose half has
the tangent $qB\thinspace dt/2\gamma m$. This keeps the energy as well, and only the time for a turn
is a little wrong.)

How good is it? The program puts a charge into a uniform magnetic field with an electric
force toward the center, and compares three methods, with twenty steps for a turn:

```text
largest error of the energy in ten turns, in percent
method        turns 1-10    91-100    991-1000
Runge-Kutta        0.015     0.167       1.284
Boris              0.045     0.045       0.045
rotor              0.124     0.124       0.124
```

The method of Runge and Kutta is the most accurate one at the start. But its error grows
with every turn, and always in the same direction. After a thousand turns, more than a
percent of the energy is lost. This counts the rest energy as well. Of the energy of the
motion, it is seven percent. And after a million turns the result would be useless. The
other two have an error that oscillates and does not grow. A turn cannot change the length
of the momentum, whatever the step is, and a symmetric step treats past and future in the
same way.

Note the last line. The rotor step uses the exact exponential of the *whole* field, and one
might expect it to be the best. In this test, it is not as good as the splitting of Boris.
In a uniform field, its velocity is exact. But here the main error comes from the field,
which changes on the way and is only evaluated in the middle. It does not help to turn
exactly by a rate that is slightly wrong. If you simulate a plasma, take Boris, as everybody
does. If you need the frame of the particle, for its spin, take the rotor.

## At work: prisoners of the Earth

In 1958 the first American satellite carried a Geiger counter. At a certain altitude it
stopped counting. James Van Allen and his group concluded that it had not found too little
radiation but too much. There were protons and electrons in belts around the Earth, held by
its magnetic field.

The field is nearly that of a small magnet in the center of the Earth. The program follows a
proton with 10 MeV, at 2.5 radii from the center, whose velocity makes an angle of 45° with
the field:

```rust
/// The magnetic field of the Earth, a dipole, in units of `q/m` for a proton.
///
/// Places are given in radii of the Earth, with `e3` pointing north.
fn earth(place: Vector3) -> Field {
    // 31.2 microtesla at the equator; 9.579e7 is the charge of a proton per kilogram.
    let strength = 3.12e-5 * 9.579e7 * EARTH;
    let r = place.length();
    let south = -Vector3::E3 * strength;
    let field = (place * (3.0 * place.dot(south) / (r * r)) - south) / r.powi(3);
    join(Vector3::default(), field)
}
```

```text
turns back at 22.4° north
from pole to pole and back in 1.3 s
around the Earth toward the west in 115 s
relative change of the energy below 10⁻⁹: true
```

![A proton spirals around the lines of the magnetic field, turns back near the poles, and drifts to the west.](../images/ch12-belt.svg)

There are three motions, each much slower than the one before.

**It circles** around a field line about thirty times per second.

**It bounces** between north and south. Where the lines come closer together, the field is
stronger, and the circles get faster and smaller. The energy cannot change in a magnetic
field, so the speed around the line grows at the expense of the speed along it. At some
point nothing is left, and the proton turns back. This is a *magnetic mirror*. For small
circles, theory says that the square of the momentum across the field divided by $B$ stays
constant. A proton at 45° can enter until the field is twice as strong, which is at a
latitude of 23°. The program finds 22.4°, because its circles are not that small. A charge
that flies almost along the field line gets much further, and is lost in the atmosphere.
Near the poles, one can see such charges as an aurora.

**It drifts** around the Earth, once in two minutes. On the side away from the Earth the
field is weaker and the circle wider, so the ends do not meet. Protons drift to the west and
electrons to the east. Together they form a current around the Earth, which weakens the
magnetic field at the ground during strong magnetic storms by one or two percent.

The program needs about a thousand steps for each second and no theory of drifts. In
practice, one often follows only the center of the circle, with equations for its motion,
because the electrons of the belts turn hundreds of times faster than the protons.

One effect is missing in this whole chapter. A charge that is accelerated radiates and loses
energy. For protons, and for all slow particles, this can be neglected. For electrons at
high energy it cannot. In the largest ring that was ever built for them, at CERN, they lost
about three percent of their energy in each turn.

## A first look at spin

Electrons carry an angular momentum that never changes its size, the *spin*, and a small
magnet along with it. The next chapter is about its strange quantum side. But on average,
the spin of a beam of electrons is an ordinary vector $s$, perpendicular to $v$ in
spacetime, which means that it is a direction in the space of the electron itself.

We have a rotor that carries all axes of the electron's frame. Does it carry the spin as
well? The magnet that belongs to the spin is described by a number $g$, and the equation of
motion in the electron's frame says that the spin turns in the magnetic field at the rate
$gq\mathbf{B}/2m$. The rotor of the force law turns the axes at the rate $q\mathbf{B}/m$.
The two agree if

$$
g = 2
$$

For an electron, theory and experiment give $g = 2.00232$. So the spin is carried by the
same rotor as the velocity, almost. This is one of the reasons why $L$ is a natural
description of an electron, and in Chapter 15 it will become the wave function. In 1926
nobody knew why $g$ should be 2, since a rotating charged ball has $g = 1$. And in this
picture there is no separate Thomas precession to be added. It is contained in the boosts of
$L$, as we saw in Chapter 10.

The small rest $a = (g - 2)/2$ gives an additional turn, caused by the magnetic field that
the particle feels in its own frame. For any observer, this is the half $\frac12(F + vFv)$
of the field from Chapter 11, so we can write

$$
\dot{s} = \Omega_s\cdot s, \qquad \Omega_s = \frac{q}{m}\left(F + a\thinspace \tfrac12(F + vFv)\right)
$$

(Books call this the equation of Bargmann, Michel and Telegdi, and write it with
components.) What does it mean for a muon that circles in a magnetic field, with its spin
along the momentum at the start? The program carries two rotors, one for the velocity and
one for the spin, and compares them after one turn:

```rust
/// The angle in degrees between the spin and the momentum after one turn in a magnetic
/// field. At the start, they are parallel.
fn spin_ahead(gamma: f64) -> f64 {
    let field = Spacetime::from(join(Vector3::default(), Vector3::E3));
    let steps = 2000;
    let time = TAU / f64::from(steps);
    let half = Versor::exp(field * (-time / 2.0));
    let start = Versor::boost(Vector3::E1 * f64::acosh(gamma));
    let (frame, spin) = (0..steps).fold((start, start), |(frame, spin), _| {
        let frame = half * frame;
        // The magnetic field that the muon feels turns the spin a little more.
        let [_, magnetic] = field_parts(field, frame.velocity());
        let rate = field + magnetic * ANOMALY;
        (half * frame, Versor::exp(rate * -time) * spin)
    });
    let ahead = (frame.inverse() * spin).boost_and_turn();
    ahead.map_or(0.0, |(_, turn)| turn.log().area().to_degrees())
}
```

```text
    γ    spin ahead of the momentum after one turn   360° a γ
 1.001                 0.4202°                           0.4202°
10.000                 4.1978°                           4.1976°
29.300                12.3033°                          12.2990°
```

With $g = 2$ exactly, the spin would always stay along the momentum. It runs ahead by the
angle $a\gamma$ times a full turn. At $\gamma = 29.3$, this is 12° per turn, and easy to
measure, since a muon tells the direction of its spin when it decays. In this way, *only the
difference* between $g$ and 2 is measured. This is why it could be determined with an
accuracy of better than one part in a million. Chapter 20 will calculate a similar
experiment, with a single electron.

## Common confusions

**"A magnetic field does no work, but the magnet lifts the car on the scrapyard."** The
energy does not come from the magnetic field acting on moving charges. It comes from the
source that keeps the current in the coil constant, or from the energy that is stored in the
field, by way of electric fields that appear when the field changes.

**"The drift must come from a force in the direction of the drift."** The force points along
$\mathbf{E}$, and the drift is at right angles to it. The electric field makes the charge
faster on one half of the circle and slower on the other. The circle is wider where it is
fast, so it does not close.

**"Exact steps make an exact simulation."** Each factor may be exact, but the splitting is
not, and neither is the field in the middle of the step. What the method guarantees is a
structure: a momentum of constant length in a magnetic field, and no error that grows
steadily.

**"The spin is the rotation of the electron's frame."** The frame is a mathematical choice,
and there are others with the same velocity. That the spin follows this one, apart from a
tenth of a percent, is an experimental fact.

## Summary

- The law of force is $m\dot{v} = q\thinspace F\cdot v$. The field is a rate of turning,
  $\Omega = \frac{q}{m}F$.
- The rotor equation is $\dot{L} = \frac{q}{2m}FL$. For a constant field, it is solved by
  $e^{qF\tau/2m}$.
- In crossed fields, all charges drift with $\mathbf{E}\times\mathbf{B}/\mathbf{B}^2$,
  because an observer with this velocity sees only a magnetic field.
- The step of Boris splits the motion into pushes and turns. Its energy error does not grow.
- In the field of the Earth, charges circle, bounce and drift.
- For $g = 2$, the spin is carried by the same rotor as the velocity. The rest, $a\gamma$ of
  a full turn for each turn, is what experiments measure.

## Exercises

1. An ion with one elementary charge has a kinetic energy of 1000 eV and shall pass a
   velocity filter with a magnetic field of 0.1 tesla. Which electric field is needed for
   hydrogen ($m = 938$ MeV), and which for carbon with twelve times the mass? *Hint:*
   $\frac12 v^2 = 1000\thinspace \mathrm{eV}/m$ in units with $c = 1$, and $E = vB$ in SI units with
   $v$ in meters per second.

2. Show that $v^2 = 1$ is conserved by $m\dot{v} = qF\cdot v$, whatever $F$ is. *Hint:*
   $v\cdot(F\cdot v)$ is the scalar part of $v\thinspace \frac12(Fv - vF)$. Use that the scalar part
   of a product does not change if a factor is moved from the front to the end.

3. A charge at rest is hit by a wave of light with $F^2 = 0$ that is constant for a time
   $\tau$. Find $v(\tau)$ from $L = 1 + qF\tau/2m$. In which direction does the charge move
   for small $\tau$, and in which for large $\tau$? *Hint:* $F\gamma_0 F$ is a vector along
   the ray, by Chapter 11.

4. Replace the exact angle in `boris` by the one that Boris used, $2\arctan(B\thinspace dt/2\gamma)$.
   Does the error of the energy change? Measure the time for one turn in a uniform field
   with 20 steps. *Hint:* $\arctan z \approx z - z^3/3$. The energy has no opinion about the
   angle.

5. Derive the latitude at which a proton turns back. Along a field line of the dipole, the
   field grows as $\sqrt{1 + 3\sin^2\lambda}/\cos^6\lambda$ with the latitude $\lambda$.
   Which angle with the field at the equator is needed to reach the surface of the Earth on
   a line that crosses the equator at 2.5 radii? *Hint:* the line is $r = 2.5\cos^2\lambda$.
   The ratio of the fields is $1/\sin^2$ of the angle.

6. In the ring of the muon experiment, a weak electric field at right angles to the momentum
   keeps the beam together. At $\gamma = 29.3$ it has no effect on the angle between spin
   and momentum. Test it: add a field $\mathbf{E}$ of the size 0.01 that always points to
   the center to `spin_ahead`, and compare the angle after the same time with and without
   it, for $\gamma = 10$, 29.3 and 100. Which $\gamma$ is this, expressed by $a$? *Hint:*
   the frame $L$ no longer keeps one axis along the momentum. But the time part of the spin
   vector is $\cos\theta\thinspace \sinh\alpha$, with the angle $\theta$ between spin and momentum.
   The answer is $\gamma^2 = 1 + 1/a$.
