# Chapter 10 · Relativistic Motion

Newton's second law needs a time, and relativity has as many times as observers. But a
moving body carries its own clock, and everyone agrees on what that clock shows. Take
derivatives with respect to it, and mechanics can be written once for all. The velocity is a
vector of length one. The momentum is the mass times this vector, and its time part turns
out to be the energy.

With this, two laws of conservation become one, and calculations with particles become
surprisingly short. The second half of the chapter is about a ship that never switches off
its engine. It shows how far one can get in a human lifetime, and it carries a gyroscope
that does something odd.

**In this chapter you will learn:**

- why the velocity and the acceleration in spacetime are always perpendicular;
- how energy and momentum form one vector, whose length is the mass;
- how to calculate decays and collisions without choosing an observer;
- how to simulate a ship with a rotor, and what a horizon is;
- how a frame is carried along a path without turning it, and why it comes back turned;
- how particle physicists measure the mass of something that nobody sees.

## A velocity of length one

Let $x(\tau)$ be the worldline of a body, with its own time $\tau$ as the parameter. Since
$\tau$ is the length along this worldline, the velocity $v = dx/d\tau$ satisfies $v^2 = 1$.
This is the unit speed of Volume 1, Chapter 21. Differentiate $v^2 = 1$, and you get

$$
v \cdot \dot{v} = 0
$$

(From here on, a dot means the derivative by the body's own time.) The acceleration is
always perpendicular to the velocity. Again there is no contradiction to braking a car in a
straight line. *Perpendicular* has the meaning of spacetime. To an observer who moves along
with the body at this moment, $v$ is the pure direction of time. So $\dot{v}$ is a pure
direction of space, and its length is the acceleration that you *feel*, the one that presses
you into the seat.

A vector of constant length can only turn. We will use this for the ship below, and in
Chapter 12 for a charge in a field.

## Energy and momentum

The **momentum in spacetime** is $p = mv$. What does an observer see? Multiply by
$\gamma_0$, as always. With $v\gamma_0 = \gamma(1 + \mathbf{v})$ and the Lorentz factor
$\gamma = 1/\sqrt{1 - \mathbf{v}^2}$,

$$
p\gamma_0 = E + \mathbf{p}, \qquad E = \gamma m, \qquad \mathbf{p} = \gamma m\mathbf{v}
$$

The space part is the momentum of school with an additional factor. Why is the time part
called energy? Expand the square root for small speeds:

$$
E = \frac{m}{\sqrt{1 - \mathbf{v}^2}} \approx m + \tfrac12 m\mathbf{v}^2 + \tfrac38 m\mathbf{v}^4
$$

The second term is the kinetic energy. The first is a constant that nobody had noticed,
because only differences of energy matter as long as no mass appears or disappears. In units
with $c$ it is $mc^2$. The square of $p$ gives the relation between the parts, which is the
interval of Chapter 8 with other names:

$$
E^2 - \mathbf{p}^2 = m^2
$$

In this picture, mass is what is left when the momentum of space has been removed in the
only way on which all agree. It is the length of a vector.

```rust
/// The energy and momentum of a particle, from its mass and the momentum in space.
pub fn momentum(mass: f64, p: Vector3) -> Spacetime {
    event((mass * mass + p.dot(p)).sqrt(), p)
}

/// The mass that belongs to an energy and momentum: the length of the vector.
///
/// `None` if the momentum is larger than the energy. If the energy is almost a million
/// times the mass or more, rounding errors hide the mass, and the result is 0.
pub fn mass(p: Spacetime) -> Option<f64> {
    match Separation::of(p) {
        Separation::Time(mass) => Some(mass),
        Separation::Light => Some(0.0),
        Separation::Space(_) => None,
    }
}
```

For light, the length is zero, and the energy equals the size of the momentum. This was
already the result of Chapter 6 for the pressure of sunlight.

**Masses do not add up.** The momenta of two bodies do, as vectors. The length of a sum is
not the sum of the lengths, and in spacetime it is larger. Two equal particles that fly
apart have more mass together than both at rest, by their kinetic energy. For the same
reason, a hot pan is heavier than a cold one, and the parts of a helium nucleus are heavier
than the nucleus. The first difference is far too small for any scale. The second is what
keeps the Sun shining.

### The action of a free particle

In Chapter 8 a free body took the worldline on which its clock shows the most time. Volume 2
always looked for the *least* action. So we choose a factor with a minus sign, and the mass
makes the units right:

$$
S = -m\int d\tau = \int -m\sqrt{1 - \mathbf{v}^2}\thinspace dt
$$

For small speeds, the function under the integral is $-m + \frac12 m\mathbf{v}^2$: the
Lagrangian of Volume 2, and a constant that changes no equation of motion. Its derivative by
$\mathbf{v}$ is $\gamma m\mathbf{v}$, the momentum. If you ever wondered in Volume 2 why the *difference*
of kinetic and potential energy should be minimal, this is a large part of the answer. For a
free particle, the action is a clock.

## Decays and collisions

A particle decays into two others. How much energy does each get? The total momentum is
conserved, $p = p_1 + p_2$. This is one equation for vectors, and it contains the laws for
energy and for momentum.

![A pion at rest decays into a muon and a neutrino: a triangle whose sides are masses.](../images/ch10-decay.svg)

The picture is a triangle whose three sides are known, since the sides are the masses. As in
the law of cosines, one isolates a side and squares:

$$
(p - p_1)^2 = p_2^2, \qquad m^2 + m_1^2 - 2\thinspace p\cdot p_1 = m_2^2
$$

If the first particle is at rest, $p \cdot p_1$ is $m E_1$, and the energy follows. A
charged pion, with 139.57 MeV, decays into a muon with 105.66 MeV and a neutrino with
practically nothing:

```text
pion at rest: a muon with 109.78 MeV and a neutrino with 29.79 MeV
```

The energy is always the same, because the triangle can only be drawn in one way. In the
beta decay of radioactive nuclei, however, electrons were found with *all possible*
energies. Wolfgang Pauli concluded in 1930 that there had to be a third particle that nobody
had seen. It was the neutrino.

**Light on an electron.** An X-ray hits a resting electron and is scattered. Before that,
the vectors were $p$ for the electron and $k$ for the light, and afterward $p'$ and $k'$. We
do not want to know anything about the electron afterward, so we isolate it and square:
$p' = p + k - k'$. With $p'^2 = p^2 = m^2$ and $k^2 = k'^2 = 0$, only the products remain:

$$
p\cdot k = k' \cdot (p + k)
$$

The direction of $k'$ is where we have put the detector, and its size is what we look for:

```rust
/// The energy of light after it has hit a resting electron, for an angle in degrees.
fn compton(energy: f64, degrees: f64) -> f64 {
    let direction = |angle: f64| Vector3::E1 * angle.cos() + Vector3::E2 * angle.sin();
    let electron = event(ELECTRON, Vector3::default());
    let before = event(energy, Vector3::E1 * energy);
    // The light afterward, but with the energy 1: the size is what we look for.
    let after = event(1.0, direction(degrees.to_radians()));
    electron.scalar_product(before) / (electron + before).scalar_product(after)
}
```

```text
light with 662 keV on an electron
   0°   662.0 keV
  45°   479.9 keV
  90°   288.4 keV
 180°   184.3 keV
```

This is Arthur Compton's experiment of 1923. It convinced most physicists that light has a
momentum like a particle. The numbers belong to a common radioactive source, cesium-137. In
every spectrum taken with it there is a bump at 184 keV, from light that was thrown back by
the walls.

**How much is needed for something new?** To create an antiproton, one shoots a proton at a
resting one. In the end there have to be at least four particles, the two old ones, a new
proton and the antiproton. At the threshold they all fly together, like one body with the
mass $4m$. So $(p_1 + p_2)^2 = (4m)^2$. The left side is $2m^2 + 2mE$, and $E = 7m$. Six
times the rest energy, 5.6 GeV, is needed as kinetic energy, although only $2m$ is created.
The accelerator in Berkeley that found the antiproton in 1955 was built with this number in
mind. Two beams that meet head-on need only $2m$ together. This is why the large machines of
today are colliders.

Look back at the three calculations. None of them has used a Lorentz transformation, and
none has more than three lines. The recipe is always the same: write the conservation law as
a vector equation, isolate what you do not care about, and square.

## A ship that always accelerates

Imagine a ship whose engine runs without a pause, so that everybody on board feels their
normal weight. The acceleration is constant *for the crew*. In spacetime, the velocity turns
steadily in one plane. The angle is the rapidity, and it grows as $a\tau$:

$$
L = e^{a\tau\thinspace \mathbf{e}_1/2}, \qquad v = \gamma_0\cosh a\tau + \gamma_1\sinh a\tau
$$

Integrate the velocity, and you get the worldline

$$
t = \frac{\sinh a\tau}{a}, \qquad x = \frac{\cosh a\tau}{a}
$$

which satisfies $x^2 - t^2 = 1/a^2$. It is a hyperbola: all its points have the same
distance from one event. Motion with a constant felt acceleration is the *circle* of this
geometry, and $1/a$ is its radius.

For anything more general, we store a frame. It consists of the traveler's own four axes, or
rather the rotor that has produced them from $\gamma_0, \dots, \gamma_3$. The first axis is
the velocity.

```rust
/// Somebody who carries a clock and three axes along a worldline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traveler {
    /// Where and when the traveler is.
    pub place: Spacetime,
    /// The motion that takes the axes `γ0, γ1, γ2, γ3` to the traveler's own.
    pub frame: Versor<Sta>,
}

impl Traveler {
    /// Moves on for a short time of the traveler's clock.
    ///
    /// `rate` is the bivector `Ω` of the turn, `v̇ = Ω · v`, for an observer outside.
    pub fn step(self, time: f64, rate: impl Fn(Spacetime) -> Spacetime) -> Self {
        let half = |frame: Versor<Sta>| frame.velocity() * (time / 2.0);
        let middle = self.place + half(self.frame);
        let frame = Versor::exp(rate(middle) * -time) * self.frame;
        let place = middle + half(frame);
        Self { place, frame }
    }

    /// Moves on with an engine. The acceleration is the one that the traveler feels,
    /// as a vector of the traveler's own space.
    pub fn accelerate(self, time: f64, felt: Vector3) -> Self {
        let own = in_spacetime(felt);
        self.step(time, |_| self.frame.apply(own))
    }
}
```

The step has the shape that has proved itself since Volume 2, Chapter 3: half of the way,
then the turn, then the other half with the new velocity. The turn is an exact rotor, so the
velocity keeps its length, whatever the step. There is no speed of light to be checked,
because a rotor cannot reach it.

The method `accelerate` is for engines. An engine is mounted on the ship, so its push is
given in the ship's own axes, and `apply` brings it to ours. Written with rotors,
$L e^{\Theta/2}\widetilde{L}\thinspace L = L e^{\Theta/2}$. What happens in the body's own axes is
multiplied *on the right*, and what comes from outside on the left. This is the same rule as
for the rigid body in Volume 2, Chapter 11.

One normal weight is $9.8\thinspace \mathrm{m/s^2}$. In the units of long journeys, this is 1.03
light-years per year per year, which is easy to remember. The ship flies to Proxima
Centauri, the nearest star, and back. It accelerates up to half of the way and then brakes,
with the engine turned around:

```rust
let home = Traveler {
    place: event(0.0, Vector3::default()),
    frame: Versor::identity(),
};
// Half of the way to Proxima Centauri, by the clock of the ship.
let quarter = (1.0 + G * 4.25 / 2.0).acosh() / G;
let phases = [
    ("speeding up", Vector3::E1),
    ("braking", -Vector3::E1),
    ("speeding up", -Vector3::E1),
    ("braking", Vector3::E1),
];
println!("phase          ship   Earth   light-years    speed");
let mut ship = home;
for (i, (name, direction)) in (1..).zip(phases) {
    ship = fly(ship, quarter, direction * G);
    let (time, place) = time_and_place(ship.place);
    // Without the rounding, the last distance could be "-0.000".
    let distance = (place.x * 1e3).round() / 1e3 + 0.0;
    let speed = rapidity(ship.frame.velocity()).length().tanh();
    let clock = f64::from(i) * quarter;
    println!("{name:12} {clock:6.2}  {time:6.2}   {distance:11.3}   {speed:6.3}");
}
```

```text
phase          ship   Earth   light-years    speed
speeding up    1.77    2.94         2.125    0.950
braking        3.54    5.88         4.250    0.000
speeding up    5.31    8.81         2.125    0.950
braking        7.09   11.75         0.000    0.000
```

The crew is away for seven years, and at home nearly twelve have passed. With the formulas,
no simulation is needed for longer trips:

```text
one way, with braking           light-years    ship        Earth
Proxima Centauri                       4.25     3.5          5.9
the center of the Milky Way        26700.00    19.8      26701.9
the Andromeda galaxy             2500000.00    28.6    2500001.9
```

The time on the ship grows only with the logarithm of the distance. In principle, a crew
could reach the center of our galaxy within twenty years, and return to an Earth that is
more than fifty thousand years older. Only in principle: Exercise 4 calculates the fuel, and
the answer is devastating.

### The horizon

![Messages from the Earth to a ship that accelerates forever. After some time, none arrives.](../images/ch10-rocket.svg)

The hyperbola approaches a line at 45°. Behind this line lies a part of spacetime from which
no light ever reaches the ship. The Earth passes into it after the time $1/a$, somewhat less
than a year. The program lets the ship fly without braking and sends messages after it:

```text
message sent after    arrives, by the clock of the ship
    0.50 years         after 0.70 years
    0.90 years         after 2.56 years
    0.96 years         after 4.56 years
    0.98 years         not within eight years
```

What the Earth sends after 0.9 years arrives after two and a half years. The message sent
after 0.98 years is still on its way, always getting closer, and will never arrive unless
the ship switches off its engine. On board, one would see the calendar on Earth go slower
and slower and never pass the date $1/a$, while its light gets redder until it cannot be
seen. Nothing special happens on Earth on this date. The horizon belongs to the ship. The
horizon of a black hole is of the same kind.

## Carrying a frame

The velocity alone does not tell how the traveler's other axes point. A captain who holds a
gyroscope will ask: which rotor describes axes that do *not* turn?

For the velocity, we need a bivector $\Omega$ with $\dot{v} = \Omega \cdot v$ and
$\dot{L} = \frac12\Omega L$. Many are possible, since one can add any turn that leaves $v$
alone, such as a spin around the direction of the flight. The smallest one turns only in the
plane of $v$ and $\dot{v}$:

$$
\Omega = \dot{v}\wedge v
$$

Check it with the contraction:
$(\dot{v}\wedge v)\cdot v = \dot{v}\thinspace (v\cdot v) - v\thinspace (\dot{v}\cdot v) = \dot{v}$. For the
traveler, this $\Omega$ consists of boosts only, never of a rotation. A gyroscope on which
no torque acts follows this rule.

> [!NOTE]
> In Volume 2 a turning body obeyed $\dot{R} = -\frac12\Omega R$. The sign is different
> here, because in this volume the field itself shall be the rate of turning. Appendix A
> compares the two conventions.

Now carry a gyroscope around a circle at constant speed. After one round it is back at the
same place, with the same velocity. Does its axis point in the same direction as before?

```rust
/// Carries a gyroscope once around a circle with the radius 1, from `e1` toward `e2`.
///
/// Returns the angle, in degrees, by which its axis has turned in the same direction.
fn one_round(alpha: f64) -> f64 {
    let start = Traveler {
        place: event(0.0, Vector3::E1),
        frame: Versor::boost(Vector3::E2 * alpha),
    };
    // `Ω = v̇ ∧ v`, the smallest turn that keeps the traveler on the circle.
    let rate = |x: Spacetime| {
        let (_, outward) = time_and_place(x);
        let forward = Vector3::E3.cross(outward);
        let velocity = event(alpha.cosh(), forward * alpha.sinh());
        let acceleration = event(0.0, outward * -alpha.sinh().powi(2));
        acceleration.wedge(velocity)
    };
    let steps = 20_000;
    let time = TAU / alpha.sinh() / f64::from(steps);
    let end = (0..steps).fold(start, |traveler, _| traveler.step(time, rate));
    let turn = end.frame.boost_and_turn().map(|(_, turn)| turn.log().xy);
    turn.unwrap_or_default().to_degrees()
}
```

```text
speed   turn of a gyroscope   360° (cosh α - 1)
 0.01           -0.0180°            0.0180°
 0.10           -1.8136°            1.8136°
 0.30          -17.3825°           17.3825°
 0.60          -90.0000°           90.0000°
```

It does not. The axis has turned back, against the direction of the motion. At 0.6 of the
speed of light it is a quarter of a full turn, and the formula $360°\thinspace (\cosh\alpha - 1)$
fits for all speeds.

![A gyroscope on a circle at 0.6 of the speed of light, seen from above.](../images/ch10-gyroscope.svg)

This is the Wigner rotation of Chapter 9, collected on the way. In every short time, the
velocity gets a small boost at right angles to the last one, and the rest of each pair is a
tiny turn. Geometrically it is the same as on the Earth: if you carry an arrow around a
parallel without ever turning it, it comes back turned, by an amount that depends on the
area you have surrounded. The surface here is not a sphere but the hyperbola of all
velocities, which is curved in the opposite way. That is why the arrow turns *against* the
round.

It is called the **Thomas precession**. An electron in a hydrogen atom moves at about 1/137
of the speed of light, so the effect is a hundredth of a degree per round. But there are
almost $10^{16}$ rounds per second. The magnetic field that the electron feels turns its
spin the other way, twice as fast. In 1926, theory and spectra differed by exactly this
factor of two, until Llewellyn Thomas, 22 years old, found the missing half in geometry.

## At work: the mass of a particle that nobody sees

A neutral kaon leaves no track. It lives for $10^{-10}$ seconds and then decays, often into
two pions of opposite charge. In the magnetic field of a detector their tracks are curved,
and the curvature gives the momentum of each. How do we know that there was a kaon?

For each pion, the momentum in space is measured and the mass is known, so the energy
follows. The sum of the two vectors is the momentum of the kaon, and its *length* is the
mass, however fast the kaon was and in whatever direction it flew. The program simulates
5000 decays with a measurement error of one percent:

```rust
let mut random = Random::new(10);
let mut measured = Vec::new();
for _ in 0..5000 {
    // A kaon flies along a random direction and decays into two pions.
    let kaon = Versor::boost(random.vector3() * 0.15);
    let tracks = halves(KAON, PION, &mut random).map(|pion| kaon.apply(pion));
    // The detector measures the momentum in space, with an error of one percent.
    let seen = tracks.map(|pion| {
        let (_, p) = time_and_place(pion);
        momentum(PION, p * (1.0 + 0.01 * normal(&mut random)))
    });
    measured.extend(mass(seen[0] + seen[1]));
}
```

```text
mass of the pair in MeV, 5000 decays
489 to 491     7  
491 to 493    81  ##
493 to 495   523  #############
495 to 497  1303  ################################
497 to 499  1744  ###########################################
499 to 501  1003  #########################
501 to 503   303  #######
503 to 505    35  
505 to 507     1  
mean 497.6, the mass of a kaon is 497.6
```

The kaons had all kinds of speeds. Nevertheless, all values gather around one mass. This is
how unstable particles are found. One takes all pairs of tracks, calculates the length of
the sum, and looks for a peak above the pairs that do not belong together. The Higgs
particle appeared in this way in 2012, first as a small bump in the mass of two flashes of
light.

## Common confusions

**"The mass of a body increases with its speed."** Older books say this and call $\gamma m$
the mass. Today, this is simply the energy. The mass is the length of $p$ and the same for
everybody.

**"With one $g$ the ship passes the speed of light after a year."** With Newton it would.
Here the *rapidity* passes 1 after a year, and the speed is $\tanh 1 = 0.76$. The crew feels
no difference, because in their own frame they always start from rest.

**"The ship could not know that it accelerates."** Yes, it could. Uniform motion is
relative, but acceleration is not. $\dot{v}$ is a vector with a length on which all agree,
and everybody on board feels it.

**"The famous formula is only about nuclear energy."** $E = mc^2$ holds for every kind of
energy. A charged battery is heavier than an empty one. The fraction is just millions of
times smaller than in nuclear reactions.

## Summary

- With the body's own time, $v^2 = 1$ and $v \cdot \dot{v} = 0$. The length of $\dot{v}$ is
  the acceleration that is felt.
- Energy and momentum are the parts of $p = mv$ for an observer. The length of $p$ is the
  mass, $E^2 - \mathbf{p}^2 = m^2$. For light it is zero.
- The momenta of all bodies together are conserved. Isolate what you do not want to know,
  and square.
- The action of a free particle is $-m$ times the time on its clock.
- A constant felt acceleration gives a hyperbola with a horizon.
- A frame is carried without turning if $\Omega = \dot{v}\wedge v$. On a closed path it
  comes back turned by the Thomas precession.

## Exercises

1. A particle with the mass $M$ decays at rest into two flashes of light. What is the energy
   of each? The particle now flies with the rapidity $\alpha$ in the direction of one of the
   flashes. What are the energies then, and what is the length of the sum of their momenta? *Hint:*
   Chapter 9 has the factor for light, and the second question needs no calculation.

2. Derive the usual form of Compton's formula, $1/\omega' - 1/\omega = (1 - \cos\theta)/m$,
   from $p\cdot k = k'\cdot(p + k)$. *Hint:* put $p = m\gamma_0$, and use
   $k\cdot k' = \omega\omega'(1 - \cos\theta)$.

3. Expand the formulas of the ship for small $a\tau$ and show that $t \approx \tau$ and
   $x - 1/a \approx \frac12 a t^2$. When does the difference between $t$ and $\tau$ reach
   one second, at one $g$? *Hint:* $\sinh z \approx z + z^3/6$. The answer is a matter of
   days.

4. The best conceivable engine turns fuel into light and sends it backward. Show that a ship
   with the mass $M$ at the start has the mass $Me^{-\alpha}$ when it has reached the
   rapidity $\alpha$. How much of the ship is left after the round trip to Proxima Centauri,
   and after a one-way trip to the center of the galaxy, with braking? *Hint:* the light has
   the total momentum $k$ with $k^2 = 0$. Isolate it in $M\gamma_0 = p + k$ and square. The
   rapidity gained in all phases counts, including the braking.

5. Show that the Thomas angle for one round at a slow speed is about $\frac12 v^2$ of a full
   turn. A gyroscope is mounted on the rim of a fast wheel, which makes 50 turns per second
   and has a rim speed of 300 m/s. By how much would its axis turn in a year? *Hint:*
   $\cosh\alpha - 1 \approx \alpha^2/2$, and the speed of light is $3 \times 10^8$ m/s. (A
   satellite is not a good example. It falls freely and feels no acceleration, and gravity
   has its own way of turning a gyroscope.)

6. Add a background to the simulation of the detector: combine a pion of one decay with a
   pion of another. Print the histogram from 300 to 900 MeV. Is the peak still visible if
   there are ten wrong pairs for each correct one? *Hint:* keep all tracks in a vector, and
   pair the element $i$ with the element $i + 1$ of the next decay.
