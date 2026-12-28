# Chapter 14 · Two-State Systems

A hospital scanner turns the nuclei of hydrogen with radio waves and listens to what they do
afterward. An atomic clock counts the swings of an atom between two states. A quantum
computer nudges a circuit between two levels. The three machines share one equation. In the
language of the last chapter it is an equation from mechanics, the one that turns a
satellite: a rotor and its rate.

So this chapter has little new mathematics. Instead it shows how far one can get by looking
at a rotation from the right frame, and by multiplying rotors in the right order.

**In this chapter you will learn:**

- why a spin in a magnetic field precesses like a top;
- how a weak field in step with the precession turns a spin over completely;
- why it helps to describe a rotation from a rotating frame;
- how an echo undoes a disorder that seems irreversible;
- why every two-state system, whatever it is made of, is a spin.

## The equation of a spin

A small magnet in a magnetic field has an energy that depends on its direction. For a spin,
quantum mechanics translates this energy into an equation of motion for the state, which
Pauli wrote down in 1927. With columns it reads

$$
i\hbar\thinspace \frac{d}{dt}\lvert\psi\rangle = -\frac{\hbar\kappa}{2}\thinspace \bigl(B_1\hat\sigma_1 + B_2\hat\sigma_2 + B_3\hat\sigma_3\bigr)\lvert\psi\rangle
$$

The *gyromagnetic ratio* $\kappa$ says how strong the magnet is, compared with its angular
momentum. Most books call it $\gamma$, but in this volume $\gamma$ has enough to do.
Planck's constant is on both sides and cancels. Now translate with the table of Chapter 13.
The left side becomes $\dot\psi\thinspace I\mathbf{e}_3$, and on the right we get
$-\frac12\kappa\thinspace \mathbf{B}\psi\mathbf{e}_3$. Remove $\mathbf{e}_3$ and $I$:

$$
\dot\psi = \tfrac12\thinspace \kappa\thinspace I\mathbf{B}\thinspace \psi
$$

There is no imaginary unit left, only the plane $I\mathbf{B}$ perpendicular to the field.
This is the equation $\dot R = -\frac12\Omega R$ of Volume 2, Chapter 2, with the rate
$\Omega = -\kappa\thinspace I\mathbf{B}$. A field turns a spin as an axis turns a wheel. For the
vector $\mathbf{s} = \psi\mathbf{e}_3\widetilde\psi$, the product rule gives

$$
\dot{\mathbf{s}} = \kappa\thinspace \mathbf{s}\times\mathbf{B}
$$

which is what a compass needle with an angular momentum would do according to Newton. For
one spin in a field, the *mean values* of quantum mechanics follow the classical law
exactly, not just approximately. The difference shows only when somebody measures.

If the field is constant, the solution is one rotor:

```rust
/// What a constant field does to a spin in some time: `e^(IBt/2)`.
///
/// The field is given as `κB`, the rate of turning, with the gyromagnetic ratio `κ`.
pub fn precession(field: Vector3, time: f64) -> Rotor3 {
    // For a positive ratio, the spin turns clockwise around the field.
    Rotor3::exp(field.plane() * -time)
}
```

The spin circles the field with the *Larmor frequency*
$\omega_0 = \kappa\lvert\mathbf{B}\rvert$, and the angle between them stays the same. For
$\kappa > 0$, as for a hydrogen nucleus, it circles clockwise, seen against the arrow of the
field. For electrons, $\kappa$ is negative, and they go the other way.

## In step

A strong field $\mathbf{B}_0$ along $\mathbf{e}_3$, and a spin that points up. How do we
turn it over? The obvious way is a second field, stronger than the first, across it. In
practice this is out of the question: the magnet of a scanner has 3 tesla.

But remember a child on a swing. Small pushes are enough if they come at the right moment.
Take a weak field that lies across the strong one and rotates, with the frequency $\omega$
and in the direction in which the spins precess:

$$
\kappa\mathbf{B} = \omega_0\thinspace \mathbf{e}_3 + \omega_1(\cos\omega t\enspace \mathbf{e}_1 - \sin\omega t\enspace \mathbf{e}_2)
$$

Both fields are given as rates here. The program below uses a weak field with
$\omega_1 = \omega_0/50$. It makes small steps, and each of them is a precession around the
field of the moment:

```rust
/// The probability of finding the spin turned over after some time in both fields.
fn flipped(frequency: f64, time: f64) -> f64 {
    // About fifty steps for one turn.
    let steps = (time * 50.0 / TAU).ceil().max(1.0);
    let dt = time / steps;
    let mut state = Even3::ONE;
    let mut now = dt / 2.0;
    while now < time {
        let (sin, cos) = (frequency * now).sin_cos();
        let field = Vector3::new(WEAK * cos, -WEAK * sin, LARMOR);
        state = Even3::from(precession(field, dt)) * state;
        now += dt;
    }
    probability(state, -Vector3::E3)
}
```

If the weak field has exactly the frequency of the precession, $\omega = \omega_0$, this
happens:

```text
in step with the spin
time     simulated   formula
   0.0      0.0000    0.0000
  39.3      0.1463    0.1464
  78.5      0.4995    0.5000
 117.8      0.8530    0.8536
 157.1      1.0000    1.0000
 314.2      0.0000    0.0000
```

After the time 157, the spin points down with certainty, turned over by a field fifty times
weaker than the one that holds it. If we wait twice as long, it is up again. The arrow
$\mathbf{s}$ runs around the axis many times, and each turn takes it a bit lower:

![Left: the way of a spin that is turned over. Right: which frequencies can do it.](../images/ch14-flip.svg)

If the frequency is a little wrong, the pushes soon come at the wrong moment and undo what
they have done. After the same time, the share of the spins that have turned over is this:

```text
after the time 157.1, for different frequencies
frequency  simulated   formula
    0.95      0.1080    0.1082  ####
    0.96      0.0262    0.0263  #
    0.97      0.0287    0.0286  #
    0.98      0.3167    0.3166  #############
    0.99      0.7729    0.7728  ###############################
    1.00      1.0000    1.0000  ########################################
    1.01      0.7729    0.7728  ###############################
    1.02      0.3167    0.3166  #############
    1.03      0.0287    0.0286  #
    1.04      0.0262    0.0263  #
    1.05      0.1080    0.1082  ####
```

A frequency that is wrong by 2 percent reaches a third of the spins, and one that is wrong
by 3 percent nearly none. This is *magnetic resonance*. Isidor Rabi used it from 1938 on, to
measure the magnets in atomic nuclei. The second and third columns of the tables agree, so
there must be a formula. We find it by changing the point of view.

## Turn with it

Jump onto a platform that rotates along with the weak field, clockwise with $\omega$. From
there, the weak field stands still. In the language of rotors, we split off the rotation of
the platform:

$$
\psi = e^{\omega t\thinspace \mathbf{e}_{12}/2}\thinspace \varphi
$$

Here $\varphi$ is the state as it is seen from the platform. Put this into the equation. The
rotor of the platform turns the fixed field $\omega_0\mathbf{e}_3 + \omega_1\mathbf{e}_1$
into the field above. Its time derivative gives a term $\frac12\omega\thinspace I\mathbf{e}_3$, since
$\mathbf{e} _{12} = I\mathbf{e}_3$. After canceling the rotor on the left, there remains

$$
\dot\varphi = \tfrac12\thinspace I\bigl[(\omega_0 - \omega)\thinspace \mathbf{e}_3 + \omega_1\mathbf{e}_1\bigr]\varphi
$$

This has the same form as before, with a field that is *constant*. From the platform, the
strong field looks weaker, and at $\omega = \omega_0$ it has disappeared. Only the weak
field is left, and the spin circles around it at leisure, from up to down and back.

If the frequencies differ, a rest of the strong field remains, and the axis in the brackets
is tilted. The spin circles around the tilted axis with the rate

$$
\Omega = \sqrt{(\omega_0-\omega)^2 + \omega_1^2}
$$

on a cone that starts at $\mathbf{e}_3$ and no longer reaches $-\mathbf{e}_3$. A little
geometry on this cone, and $P = \frac12(1 - \mathbf{e}_3\cdot\mathbf{s})$, give the formula
of Rabi:

$$
P(t) = \frac{\omega_1^2}{\Omega^2}\thinspace \sin^2\frac{\Omega t}{2}
$$

```rust
/// The formula of Rabi.
fn rabi(frequency: f64, time: f64) -> f64 {
    let rate = (LARMOR - frequency).hypot(WEAK);
    (WEAK / rate * (rate * time / 2.0).sin()).powi(2)
}
```

Look at the width of the resonance: the weaker the second field, the narrower the peak, and
the longer one has to wait. This is no accident of the formula. To notice that two
frequencies differ by $\Delta\omega$, one has to compare them for a time of about
$1/\Delta\omega$. We come back to this with the clock.

## Pulses and an echo

On the platform, a weak field that is in step and switched on for a certain time gives a
rotor of our choice. A *quarter pulse* takes a spin from $\mathbf{e}_3$ into the plane
across. A *half pulse* turns it over. The rest of the time, the spins on the platform stand
still.

They do not quite. In a real piece of matter, the strong field is not the same everywhere.
After a quarter pulse, all spins point along $\mathbf{e}_1$, and together they are a
rotating magnet, which induces a voltage in a coil. But some spins are faster and others are
slower. They fan out, the arrows cancel, and the voltage fades. The program takes 2000 spins
with random differences of the field, and we look from the platform:

```rust
// Every spin sees a slightly different field. We look from a frame that turns with
// the average rate, so only the differences are left.
let mut random = Random::new(1950);
let fields: Vec<_> = (0..2000)
    .map(|_| Vector3::E3 * (0..12).map(|_| random.between(-0.5, 0.5)).sum::<f64>())
    .collect();
```

```rust
/// The size of the average spin in the plane of `e1` and `e2`, which an antenna hears.
fn signal(states: &[Even3]) -> f64 {
    let sum: Vector3 = states.iter().map(|&state| spin(state)).sum();
    sum.x.hypot(sum.y) / states.len() as f64
}
```

After four units of time, nearly nothing is left (column "without"):

```text
time   without   with a half turn at 4
   0      1.00   1.00 ########################################
   1      0.61   0.61 ########################
   2      0.12   0.12 #####
   3      0.04   0.04 ##
   4      0.02   0.02 #
   5      0.01   0.04 ##
   6      0.03   0.12 #####
   7      0.03   0.61 ########################
   8      0.03   1.00 ########################################
   9      0.03   0.61 ########################
  10      0.02   0.12 #####
```

It looks like heat, or like milk in coffee. What was in order is in disorder, and one would
not expect it to come back. In 1950, Erwin Hahn had the idea of a second pulse. At time 4,
all spins get a half turn around $\mathbf{e}_1$:

```rust
// The first pulse tips all spins from `e3` into the plane.
let quarter = Rotor3::exp(Bivector3::E31 * FRAC_PI_2);
let half = Rotor3::exp(Bivector3::E23 * PI);
let mut free: Vec<Even3> = fields.iter().map(|_| quarter.into()).collect();
let mut echo = free.clone();
println!("time   without   with a half turn at 4");
for time in 0..=10 {
    if time == 4 {
        for state in &mut echo {
            *state = Even3::from(half) * *state;
        }
    }
    let (a, b) = (signal(&free), signal(&echo));
    let bar = "#".repeat((b * 40.0).round() as usize);
    println!("{time:4}   {a:7.2}   {b:4.2} {bar}");
    for states in [&mut free, &mut echo] {
        for (state, &field) in states.iter_mut().zip(&fields) {
            *state = Even3::from(precession(field, 1.0)) * *state;
        }
    }
}
```

The half turn reflects the fan. The spin that was ahead by 30° is now behind by 30°, but it
is still the faster one:

![Seven spins, seen from above. The faster ones are red.](../images/ch14-echo.svg)

So all spins meet again, at time 8, and the voltage returns out of nothing. Hahn called it
the *spin echo*.

With rotors, the calculation is one line. Let $R$ be the rotor of the precession of one spin
in the time before the pulse, with any rate around $\mathbf{e}_3$, and
$X = e^{-I\mathbf{e}_1\pi/2} = -I\mathbf{e}_1$ the half turn. Then $R$, the pulse, and the
same $R$ again give

$$
R\thinspace X\thinspace R = X\thinspace \widetilde R\thinspace R = X
$$

because $\mathbf{e} _{23}$ anticommutes with $\mathbf{e} _{12}$, and moving it past $R$
reverses the rotor. The rate has disappeared from the result. This holds for every spin,
whatever its field.

The disorder was not a real disorder. Each spin had kept its own rate, and the order was
stored in the differences. If the field at a spin changes at *random* during the wait,
because the neighbors move, the echo is weaker. No pulse can bring this part back, and no
single rotor describes it. So the strength of the echo tells how lively the surroundings of
the spins are. A physician uses exactly this.

## Every two-state system

We never used that a spin is something that rotates in space. All we needed was that a state
consists of two complex numbers, and that the equation of motion preserves
$\psi\widetilde\psi$. Whenever a system has two states, and quantum mechanics permits all
mixtures of them, there is a $\psi$. It has an arrow
$\mathbf{s} = \psi\mathbf{e}_3\widetilde\psi$ on a sphere, and everything one can do to the
system is a rotor. The first state is the north pole and the second the south pole. This is
the *Bloch sphere*, named after Felix Bloch. Its three directions are not directions in
space. They only behave like them.

*Light.* The two amplitudes are those of the horizontal and the vertical wave. Horizontal is
$\mathbf{e}_3$, vertical $-\mathbf{e}_3$. The mixture with equal amplitudes swings
diagonally and is $\mathbf{e}_1$. If the two are a quarter of a period apart, the light is
circular and is $\mathbf{e}_2$. A polarizing filter is one of the magnets of Chapter 13. A
right angle between two filters is a half turn on the sphere, so an angle $\alpha$ between
filters is $\theta = 2\alpha$ on the sphere, and

$$
P = \cos^2\frac\theta2 = \cos^2\alpha
$$

is the law that Étienne-Louis Malus found in 1809. This is the reason why three filters
behave like three magnets: a diagonal filter between two crossed ones is the question about
$\mathbf{e}_1$ between two questions about $\mathbf{e}_3$. A plate of a crystal in which the
two waves have different speeds delays one of them. On the sphere, it turns around an axis.
With a quarter turn, it makes circular light from diagonal light.

*Atoms.* Two levels of an atom, and a wave whose frequency fits the difference of their
energies: the strong field is the distance of the levels, the weak field is the wave, and
Rabi's formula says how the atom swings between them. The oscillation is named after Rabi
even here, where no magnet turns.

*Circuits.* The unit of a quantum computer is a *qubit*, any system with two states that one
can control and protect well enough. The operations on a single qubit are rotors of our
choice, up to a phase:

| Name | Rotation on the sphere |
|---|---|
| X | half turn around $\mathbf{e}_1$ |
| Z | half turn around $\mathbf{e}_3$ |
| H | half turn around the axis halfway between $\mathbf{e}_1$ and $\mathbf{e}_3$ |
| S | quarter turn around $\mathbf{e}_3$ |
| T | an eighth of a turn around $\mathbf{e}_3$ |

Books define them by matrices, and prove identities between them by multiplying the
matrices. On the sphere, many of these identities are visible. H exchanges the axes
$\mathbf{e}_1$ and $\mathbf{e}_3$, so H, then Z, then H is X. That is Exercise 3.

## Where the picture ends

With two qubits, the sphere is no longer enough. Each could have an arrow of its own, and
that makes four numbers. But the state of two two-state systems consists of four *complex*
numbers, six real ones if we take away the length and the phase. The missing ones describe
states in which neither system has an arrow with length 1, and nevertheless the answers of
the two are connected, however far apart they are. Such states are called *entangled*. All
that makes a quantum computer more than a set of tops is in them.

The algebra can follow. One needs a copy of the algebra of space for each particle, and a
rule that identifies their phases. Volume 4, Chapter 14 shows how this looks and what it
costs. For many particles, matrices and tensors are the more practical tool, and most
programs that simulate quantum computers use them. (Volume 4, Chapter 15 shows an
exception.)

## At work: a scanner and a clock

**The scanner.** Your body consists mostly of water, and each molecule of water has two
hydrogen nuclei. For them, $\kappa/2\pi$ is 42.58 million turns per second and tesla. In a
field of 3 tesla, they precess at 127.7 MHz, not far above the radio stations. A pulse in
step tips them, a coil hears them, and an echo repeats the signal.

Where does the picture come from? The machine makes the field a bit stronger on one side.
Then the spins there are faster, and the frequency tells the *place*: on the scale of a
piano, each slice of the body has its own key. Doing this in different directions, one after
another, gives a Fourier transform of the picture. In the end, a computer transforms it
back. The strength of the echo shows the surroundings of the water, and fat, muscle and
swollen tissue differ in this. No radiation is involved that could break a molecule. The
noise during the examination comes from the coils that switch the additional field.

**The clock.** Since 1967, the second has been defined by an atom of cesium: 9 192 631 770
periods of the wave that fits two of its levels. A clock produces a wave, asks the atoms
whether it is in step, and corrects it. How precisely can the atoms answer?

With one pulse, the resonance is as wide as the pulse is short. Norman Ramsey found a better
way in 1949. Give the atoms a quarter pulse, then leave them alone for a long time, and give
them a second quarter pulse. If the wave has kept step, the two add up to a half turn. If
not, the arrow of the atom has moved on in the plane during the pause, and the second pulse
hits it from the wrong side:

```rust
/// The share of the atoms that has changed the state, if the oscillator of the clock is
/// wrong by `hertz`.
fn changed(hertz: f64, pause: f64) -> f64 {
    let quarter = Even3::from(Rotor3::exp(Bivector3::E23 * FRAC_PI_2));
    // In a frame that turns with the oscillator, only the error is left.
    let wait = precession(Vector3::E3 * (TAU * hertz), pause);
    let state = quarter * Even3::from(wait) * quarter;
    probability(state, -Vector3::E3)
}
```

```text
error in Hz    pause 0.01 s    pause 0.5 s
       0.00          1.0000         1.0000
       0.10          1.0000         0.9755
       0.25          0.9999         0.8536
       0.50          0.9998         0.5000
       1.00          0.9990         0.0000
       2.00          0.9961         1.0000
```

An error of 1 hertz in nine billion goes unnoticed if the pause takes a hundredth of a
second. With half a second, it turns the answer into its opposite. Only the length of the
pause counts. This is why modern clocks throw their atoms up like a fountain. They are
cooled with lasers until they hardly move, rise for about a meter and fall back, and pass
the same pulse twice. By averaging over many throws, such clocks find the middle of the peak
so well that their error is about one second in some hundred million years.

## Common confusions

**"The radio wave is so strong that it turns the spins over."** It is weak. It is in step.
From the rotating platform, there is no strong field to fight against.

**"The atom jumps from one level to the other."** While nobody asks, $\psi$ turns
continuously, and halfway the arrow points to the equator. Only a measurement gives one of
two answers. The jump is in the answer, not in the motion.

**"The Bloch sphere shows where the spin points in space."** For a real spin ½ it does. For
light, atoms with two levels and circuits it is a map of the states. There, opposite points
are states that exclude each other, such as horizontal and vertical, which are only 90°
apart in space.

**"The echo contradicts the law that disorder grows."** The half pulse did not lower any
entropy. The spins had kept their information, and we made use of it. What the neighbors
have really mixed up does not come back.

## Summary

- A spin in a field obeys $\dot\psi = \frac12\kappa I\mathbf{B}\psi$. It precesses around
  the field with the Larmor frequency $\omega_0 = \kappa\lvert\mathbf{B}\rvert$.
- In a frame that rotates with $\omega$, the strong field is reduced to $\omega_0 - \omega$.
  In step, even a weak field turns the spin over completely.
- Rabi's formula describes the resonance. The longer the interaction, the narrower the peak.
- Pulses are rotors. A half turn in the middle removes all constant differences of the
  rates: $RXR = X$.
- Every system with two states has a $\psi$ and a sphere: polarized light, two levels of an
  atom, a qubit.
- Two such systems need more than two arrows.

## Exercises

1. Derive $\dot{\mathbf{s}} = \kappa\thinspace \mathbf{s}\times\mathbf{B}$ from the equation for
   $\psi$. *Hint:* the reverse of $\dot\psi$ is
   $-\frac12\kappa\thinspace \widetilde\psi I\mathbf{B}$, and
   $\mathbf{a}\times\mathbf{b} = -I(\mathbf{a}\wedge\mathbf{b})$.

2. Derive Rabi's formula from the picture of the cone. *Hint:* split $\mathbf{e}_3$ into a
   part along the axis, with the length $(\omega_0-\omega)/\Omega$, and one across it, with
   the length $\omega_1/\Omega$. Only the second one turns.

3. Show with rotors that H Z H is X, up to a sign. *Hint:* a half turn around the unit
   vector $\mathbf{n}$ is $-I\mathbf{n}$. The product $\mathbf{n}\thinspace \mathbf{e}_3\thinspace \mathbf{n}$
   is a reflection of Volume 1, up to the sign.

4. In practice, the weak field does not rotate. It swings along $\mathbf{e}_1$. Show that it
   is the sum of two rotating fields, one of which is in step. Change `ch14_rabi` and see
   what the other one does. *Hint:* the swinging field needs twice the size. From the
   platform, the wrong half rotates with about $2\omega_0$ and averages out nearly
   completely.

5. Give every spin in `ch14_echo` a field that changes a little at random in each step. How
   does the echo at time 8 depend on the size of the changes? What happens if you use four
   half pulses, at the times 1, 3, 5 and 7, instead of one? *Hint:* between two pulses that
   are close together, the field has less time to change. Doctors use trains of many echoes.

6. Explain in your own words why the resonance in the picture has small side peaks, and why
   the share is exactly zero between them. *Hint:* how many times has the spin gone around
   the tilted axis in this time?
