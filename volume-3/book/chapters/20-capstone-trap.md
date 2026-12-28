# Chapter 20 · Capstone: A Particle in a Trap

A single electron can be held for months between a few pieces of metal, in a strong magnetic
field and a weak electric one. Hans Dehmelt called such an arrangement "geonium", an atom in
which the electron is bound to the Earth. By listening to its motion, physicists have
measured the magnetic moment of the electron to about one part in ten trillion. No other
property of a particle is known as precisely, and no other comparison between theory and
experiment goes so far.

We cannot reach that precision, but we can build the experiment. It needs a field that
solves Maxwell's equation, a charge that moves in it, a spin that goes along, an integrator
that can be trusted over a hundred thousand steps, and a way to measure frequencies. Each of
these is a chapter of this volume or of the one before.

**In this chapter you will learn:**

- why no static electric field can hold a charge alone, and how a magnetic field helps;
- the three motions of a trapped particle, and why one of them must not have friction;
- how to choose the step of a long simulation, and how to measure a frequency with it;
- a rule that holds even if the trap is badly built;
- how one rotor carries both the velocity and the spin;
- why $g - 2$ can be measured so much better than $g$.

## The trap

To hold a charge at a place, the force must point toward this place from all sides. For an
electric field, this is impossible. All the lines would have to end there, and by Gauss's
law of Chapter 2, lines end only at charges. In empty space,
$\vec\nabla\cdot\mathbf{E} = 0$. If the field pushes inward along one direction, it must
pull outward along another.

So let it be like this. Take a field that pushes toward the middle along the axis and pulls
outward across it, half as strongly in each of the two directions:

$$
\frac{q}{m}\mathbf{E} = \omega_z^2\left(\tfrac12x\thinspace \mathbf{e}_1 + \tfrac12y\thinspace \mathbf{e}_2 - z\thinspace \mathbf{e}_3\right)
$$

Along the axis, the charge swings with the frequency $\omega_z$. To prevent it from escaping
sideways, add a strong magnetic field along the axis. Electrodes in the shape of hyperbolas
make such a field, two caps and a ring:

![Left: a cut through the trap, with the signs for a positive charge. Right: the way of the charge, with a fast circle, a slow circle and an oscillation.](../images/ch20-trap.svg)

This is a **Penning trap**, named by Dehmelt after Frans Penning. In the program, the charge
and the mass are 1, so the magnetic field is given by the frequency
$\omega_c = \frac qm\lvert\mathbf{B}\rvert$ of the circles that it alone would cause:

```rust
/// A strong magnetic field and a weak electric one. The charge and the mass are 1, so a
/// magnetic field is given by the frequency of the free circle.
struct Trap {
    magnetic: Vector3,
    axial: f64,
    /// The deviation from a round trap.
    squeeze: f64,
}

impl Trap {
    /// The electric force. Its three factors add up to zero, as they must in empty
    /// space.
    fn pull(&self, at: Vector3) -> Vector3 {
        let half = |sign: f64| (1.0 + sign * self.squeeze) / 2.0;
        Vector3::new(half(1.0) * at.x, half(-1.0) * at.y, -at.z) * self.axial.powi(2)
    }
}
```

The field `squeeze` is for later, when we build the trap badly on purpose.

## Three frequencies

Across the axis, we use the complex numbers of Volume 1, Chapter 5, and write the place as
$w = x + iy$. The electric field pulls outward, and the magnetic field turns the velocity
clockwise:

$$
\ddot w = \tfrac12\omega_z^2\thinspace w - i\omega_c\thinspace \dot w
$$

Try a circle, $w = e^{-i\omega t}$. The frequency must satisfy
$\omega^2 - \omega_c\thinspace \omega + \frac12\omega_z^2 = 0$, and this has two solutions:

$$
\omega_\pm = \tfrac12\left(\omega_c \pm \sqrt{\omega_c^2 - 2\omega_z^2}\right)
$$

One is a little below $\omega_c$, the fast circle of a charge in a magnetic field. The other
is much slower. It is the drift of Chapter 12: the electric field pulls outward, the
magnetic field points along the axis, and the charge drifts at right angles to both, around
the center. Together with the oscillation along the axis there are three motions, and a
charge that does all of them runs on the curve in the picture. If the electric field is too
strong, the root becomes imaginary, and the charge escapes.

The two solutions add up to $\omega_c$, and their product is $\frac12\omega_z^2$. From this
follows a remarkable rule:

$$
\omega_+^2 + \omega_z^2 + \omega_-^2 = \omega_c^2
$$

### A motion that must not have friction

The slow circle has a strange property. Its kinetic energy is small, because it is slow. Its
potential energy is *negative* and gets lower toward the outside, because the electric field
pulls outward. So if the charge loses energy, the circle becomes larger. The program adds a
weak friction and measures the size of each motion:

```text
with friction: sizes of the three motions
  time   fast circle   oscillation   slow circle
     0         0.999         1.000         1.001
  1000         0.363         0.606         1.014
  5000         0.006         0.082         1.070
 25000         0.000         0.000         1.395
 50000         0.000         0.000         1.945
```

The fast circle and the oscillation disappear, as one would expect. The slow circle grows,
and in the end the charge hits the wall. The charge sits on top of a hill and is held only
by going around. A trap of this kind works because the slow circle has hardly any friction.
In a good vacuum, it would take years.

This is also a warning for simulations. With the method of Runge and Kutta, the fast circle
would shrink by itself, without any friction in the program, and one might take it for
physics.

## Design of the program

The task has four parts: a field, a step, a run and a measurement. Each can be replaced
without touching the others.

**The step** is that of Boris from Chapter 12, for low speeds: half a drift, half a kick by
the electric field, the turn by the magnetic field, and back. The turn is a rotor and exact:

```rust
impl Trap {
    /// Half a drift, half a kick, the turn, and back: the step of Boris for low speeds.
    fn step(&self, state: State, dt: f64) -> State {
        let middle = state.drift(dt / 2.0);
        let pull = self.pull(middle.position);
        let kicked = middle.kick(pull, dt / 2.0);
        let turn = Rotor3::exp(self.magnetic.plane() * -dt);
        let turned = Motion {
            velocity: turn.rotate(kicked.velocity),
            ..kicked
        };
        turned.kick(pull, dt / 2.0).drift(dt / 2.0)
    }
}
```

**How large may the step be?** We want to know the frequencies to six digits. The program
compares the fast frequency with the formula, for several steps, and for two methods. The
second is the composition of fourth order from Volume 2, Chapter 17, which takes any
symmetric step as an argument:

```text
error of the fast frequency, in parts per million
step    second order   fourth order
 0.4         180.172        -14.338
 0.2          44.970         -0.915
 0.1          11.238         -0.057
```

Halving the step divides the error by 4 in the first column and by 16 in the second. So both
methods do what they promise, and with a step of 0.1 the fourth-order method is wrong by 0.06
parts per million. This is enough. Such a table should be the first thing that a long
simulation prints. Without it, you cannot tell the physics from the method.

**How does one measure a frequency?** Counting the zeros of a signal is a poor way. It uses
only a few points, and here three motions are mixed. It is better to do what a radio does.
Go into a frame that turns with the frequency one is looking for. There, this part of the
signal stands still, everything else turns, and in the mean value only the part that stands
still survives:

```rust
/// The part of a signal with the time dependence `e^(iωt)`: its mean value, seen from a
/// frame that turns along. The weights are zero at both ends.
fn part(signal: &[Even2], dt: f64, frequency: f64) -> Even2 {
    let count = signal.len() as f64;
    let mut sum = Even2::from(0.0);
    for (k, &z) in signal.iter().enumerate() {
        let weight = 1.0 - (TAU * (k as f64 + 0.5) / count).cos();
        sum += z * Even2::from_polar(weight / count, -frequency * dt * k as f64);
    }
    sum
}

/// Corrects a guess: how far does the phase drift from the first half to the second?
///
/// After a long time, one cannot count the full turns that were missed. So listen for a
/// short time first, and then for longer and longer.
fn frequency(signal: &[Even2], dt: f64, guess: f64) -> f64 {
    let shorter = |n: &usize| (n / 2 > 5000).then_some(n / 2);
    let mut lengths: Vec<_> = successors(Some(signal.len()), shorter).collect();
    lengths.reverse();
    lengths.into_iter().fold(guess, |guess, length| {
        let half = length / 2;
        let pause = dt * half as f64;
        let first = part(&signal[..half], dt, guess);
        let second = part(&signal[half..2 * half], dt, guess);
        // The clock of the second part starts later.
        let second = second * Even2::from_polar(1.0, -guess * pause);
        guess + (second * first.reverse()).angle() / pause
    })
}
```

If the guess was not quite right, the part does not stand still but turns slowly. Its angle
in the first half of the signal and in the second half differs a little, and this difference
corrects the guess. The longer one listens, the more precisely one knows the frequency. But
one can also be deceived: after a long time, the angle may have made a full turn that nobody
noticed. So the function begins with a short piece and doubles it until the entire signal is
used. In the laboratory, one does the same.

## A rule for bad traps

Here are the three frequencies, from the formulas and from the simulated signal, and the
root of the sum of their squares:

```text
frequency    formula   measured   crooked trap
fast circle  0.987032   0.987032       0.987091
oscillation  0.160000   0.160000       0.159639
slow circle  0.012968   0.012968       0.012932
all three    1.000000   1.000000       1.000000
```

The last column needs an explanation. No real trap is perfect. The magnet is never exactly
parallel to the axis, and the ring is never exactly round. In a crooked trap, all three
frequencies are wrong, and the experiment needs $\omega_c$ with an error of less than one
part in a billion. The program tilts the magnet by 3 degrees and squeezes the ring by 10
percent. All three frequencies change. But the root of the sum of squares is 1.000000, as
before.

Lowell Brown and Gerald Gabrielse found this rule in 1982, and it is exact for all tilts and
all deformations of this kind. The reason is short. The equation of motion is linear, and
the squares of its three frequencies are the solutions of an equation of third degree. The
sum of the solutions is one of its coefficients, and here it is
$\lvert\frac qm\mathbf{B}\rvert^2$ minus the sum of the three factors in the electric field.
That sum is zero, by Gauss's law. So Maxwell's equation guarantees that an error of the
mechanic does not matter. Three frequencies that one can measure in a crooked trap give the
one that belongs to an ideal magnet.

## The spin goes along

Now the spin. In Chapter 12, the rotor $L$ of a charge followed $\dot L = \frac{q}{2m}FL$,
and if $g$ were exactly 2, the spin would turn with it. For any other $g$, the spin feels a
bit more, but only from the magnetic part of the field in its own rest frame. With the
velocity $u$ of the particle, this part is $\frac12(F + uFu)$, and with $a = \frac12(g - 2)$
we have

$$
\dot L = \frac{q}{2m}\left(F + \tfrac a2\thinspace (F + uFu)\right)L
$$

The additional area does not contain $u$, so it does not turn the velocity. Therefore *one*
rotor is enough for both. It takes $\gamma_0$ to the velocity, and $\gamma_3$, or whatever
the spin was at the start, to the spin:

```rust
/// One rotor for everything: it takes `γ0` to the velocity and `e3` to the spin.
#[derive(Clone, Copy)]
struct Electron {
    frame: Versor<Sta>,
    /// The number `(g - 2) / 2`.
    anomaly: f64,
}

impl Electron {
    /// A step in a uniform field: half a turn with the field, as in Chapter 12, then
    /// the additional turn that leaves the velocity alone, and the other half.
    fn step(self, field: Spacetime, time: f64) -> Self {
        let half = Versor::exp(field * (-time / 2.0));
        let middle = half * self.frame;
        let [_, magnetic] = field_parts(field, middle.velocity());
        let more = Versor::exp(magnetic * (-time * self.anomaly));
        Self {
            frame: half * more * middle,
            ..self
        }
    }
}
```

The step is symmetric again, and in a uniform field each of its three factors is exact.

What does one see? In the plane across the magnetic field, the velocity turns with
$\omega_c/\gamma$. The spin turns with it and gains slowly. The angle between them grows
with the frequency $\omega_a = a\thinspace \omega_c$, at every speed:

![The spin (red) and the velocity (blue), at the beginning, after 100 turns and after 200 turns.](../images/ch20-beat.svg)

The program follows an electron for a thousand turns and counts both angles:

```text
particle        speed    circle         beat   beat / (circle × γ)
electron         0.01  0.999950  0.001159652           0.001159652
fast electron     0.5  0.866025  0.001159652           0.001159652
proton           0.01  0.999950  1.792847000           1.792847000
```

The last column recovers the $a$ that was put in, for a slow electron, for one with half the
speed of light, and for a proton, whose $a$ is not small at all. The proton is not an
elementary particle but consists of quarks, and Dirac's equation does not apply to it.

## Why the difference is easy

You could measure the frequency of the spin and that of the circle, and divide them. The
quotient is $\frac g2$. Or you could measure the *beat*, the frequency with which the spin
overtakes the velocity, and divide this by the frequency of the circle. The quotient is
$\frac g2 - 1$. In theory, there is no difference. The program assumes that every frequency
can be measured with an error of up to one part in a million, and calculates $\frac g2$ in
both ways:

```rust
// Every frequency is measured with an error of about one part in a million.
let anomaly = 0.001_159_652;
let mut random = Random::new(2023);
let mut errors = [0.0; 2];
for _ in 0..10_000 {
    let mut measure = |x: f64| x * (1.0 + 1e-6 * random.between(-1.0, 1.0));
    let (circle, spin, beat) =
        (measure(1.0), measure(1.0 + anomaly), measure(anomaly));
    // Two ways to calculate `g / 2`.
    for (sum, g) in errors.iter_mut().zip([spin / circle, 1.0 + beat / circle]) {
        *sum += (g - 1.0 - anomaly).powi(2) / 10_000.0;
    }
}
let [direct, by_beat] = errors.map(f64::sqrt);
println!("\nerror of g/2 from the spin and the circle: {direct:.1e}");
println!("error of g/2 from the beat and the circle: {by_beat:.1e}");
```

```text
error of g/2 from the spin and the circle: 8.2e-7
error of g/2 from the beat and the circle: 9.5e-10
```

The second way is nearly a thousand times better with the same instruments. The beat is
about a thousandth of the frequency of the circle, so an error of one part in a million of
the beat is only one part in a billion of $\frac g2$. If you want to know a small
difference, do not subtract two large numbers. Build an instrument that shows the
difference. Nature has been kind here: the beat exists as a motion that one can excite and
observe.

## At work: thirteen digits

In the experiment of 2023, by Xing Fan, Gerald Gabrielse and two colleagues, one electron
was in a field of about 5 tesla. The fast circle has then about 150 billion turns per
second, the oscillation along the axis 114 million, and the slow circle 43 thousand. The
trap was cooled to a fraction of a degree above absolute zero. At this temperature, the fast
circle is in its lowest quantum state, and our picture of a small circle is at its limit.
What one observes are jumps between two states, as in Chapter 14: a weak wave with the
frequency $\omega_a$ turns the spin over and at the same time changes the circle by one
step, and then the oscillation along the axis has a slightly different frequency, which one
can hear.

The result was

$$
\frac g2 = 1.001\thinspace 159\thinspace 652\thinspace 180\thinspace 59
$$

with an uncertainty of 13 in the last two digits. And what does the theory say? Dirac's
equation says 1. The rest comes from quantum electrodynamics. In it, the electron constantly
exchanges light with itself, and the result is a series in powers of the constant
$\alpha = e^2/4\pi\hbar c \approx 1/137$ of Appendix A. Julian Schwinger found the first
term in 1948: $\alpha/2\pi$. For the next ones, generations of physicists have calculated
thousands of integrals. The program adds the first four terms, with a value of $\alpha$ that
was measured with atoms and has nothing to do with this experiment:

```text
power of α   (g-2)/2
         1   0.00116140973
         2   0.00115963743
         3   0.00115965223
         4   0.00115965218
measured     0.00115965218
```

After four terms, theory and experiment agree to all the digits that are printed. With a few
smaller contributions, they agree to about one part in a trillion of $\frac g2$. At present,
the limit is the value of $\alpha$, for which two very precise measurements do not quite
agree.

It is good to be clear about who has achieved what. Geometric algebra has given us one rotor
for the velocity and the spin, a short program, and the insight that the additional part of
the field leaves the velocity alone. The digits come from quantum field theory and from
experimental art, and neither needs geometric algebra.

## Looking back

This volume started with a derivative that behaves like a vector. What has come of it?

*What became simpler.* Maxwell's equation is one equation, and its derivative can be
inverted. An observer in motion is a rotor, and so are a boost, a rotation, the motion of a
charge, a spin in a field and the operations on a qubit. The energy and momentum of the
field are one sandwich, $\frac12Fa\widetilde F$. The state of an electron shows its velocity
and its spin.

*What stayed the same.* All predictions. Each result of this volume can be found without
geometric algebra, and nearly all were found without it.

*What it does not help with.* Fields of numbers, waves on a grid as such, and several
quantum particles. For general curved spaces and for symmetric tensors, index notation
remains the usual tool.

*What programs gained.* Products that check the geometry, one type for rotations and boosts,
and steps that keep lengths exactly. For speed, we stored fields as plain numbers for each
blade, not as general multivectors.

If you want to go further in physics, the usual textbooks on electrodynamics, quantum
mechanics and general relativity are open to you, and Appendix B translates. The book *Geometric
Algebra for Physicists* by Chris Doran and Anthony Lasenby continues many of the subjects of
this volume.

Volume 4 turns to the computer. The motors of Volume 1 will move robots, cameras will be
calibrated with the linear maps of planes and points, and a program will multiply
multivectors with vector instructions. If you came for that, you are well prepared: a robot
arm is easier than an electron.

## Common confusions

**"The particle is held by the electric field."** Along the axis, yes. Across it, the
electric field drives the particle out, and the magnetic field turns this into a circle.

**"The spin turns faster because the electron is a small rotating ball."** A model of this
kind gives $g = 1$ or some number that depends on the ball. The value 2 comes from Dirac's
equation and the rest from quantum fields.

**"With a smaller step, the simulation gets better and better."** Up to a point. The errors
of the method become smaller, and the rounding errors accumulate over more steps. For our
six digits, there is plenty of room.

**"The sum rule is a coincidence of the ideal trap."** It is the other way round. In the
ideal trap, several relations between the frequencies hold, and this is the only one of them
that survives the errors.

## Summary

- An electrostatic field in empty space cannot hold a charge. A magnetic field along the
  axis turns the outward push into a slow circle.
- A trapped charge has three motions. The slow circle has negative energy, and friction
  makes it larger.
- An error budget compares steps and orders before the run. Frequencies are measured by
  turning along and watching the phase.
- $\omega _+^2 + \omega_z^2 + \omega _-^2 = \omega_c^2$ holds even in a tilted and squeezed
  trap, because the electric field has no divergence.
- One rotor carries the velocity and the spin. The additional rate for $g \neq 2$ is the
  magnetic part of the field in the rest frame, times $a$.
- The beat between spin and velocity measures $g - 2$ directly, and this gains a factor of a
  thousand.

## Exercises

1. For which $\omega_z$ does the trap stop working? Try values on both sides of the limit in
   `ch20_trap`. *Hint:* the root must be real. Look at the largest distance from the axis.

2. Calculate the energy of the slow circle with the radius $r$, per mass. *Hint:* it is
   $\frac12\omega _-^2r^2 - \frac14\omega_z^2r^2$. Use $\omega _+\omega _- = \frac12\omega_z^2$
   to show that this is negative.

3. Prove the sum rule. *Hint:* with $\mathbf{x} = \mathbf{x}_0e^{-i\omega t}$, the equation
   of motion becomes a linear equation for $\mathbf{x}_0$, with a determinant that is a
   polynomial of third degree in $\omega^2$. Only the coefficient of $\omega^4$ is needed.

4. In the experiment, the relativistic increase of the mass matters, although the electron
   is slow. By how much does the frequency of the fast circle change if its energy is one
   quantum $\hbar\omega_c$ higher, at 150 GHz? *Hint:* $\omega_c/\gamma$ with
   $\gamma - 1 = \hbar\omega_c/mc^2$, and $mc^2 = 511$ keV. Planck's constant is
   $4.14\cdot10^{-15}$ eV s.

5. Let the electron of `ch20_g_minus_two` move in the full trap, with a weak electric field.
   Does the electric field change the beat? *Hint:* in the rest frame of the electron, an
   electric field has a magnetic part. At which speed would its effect on the beat vanish?
   Storage rings for muons run at exactly this speed, with $\gamma = 29.3$.

6. Replace the function `frequency` by one that counts zeros. How long must the signal be
   for the same precision? *Hint:* first remove the other two motions, or see what happens
   if you do not.

7. Choose one program of this volume and make it wrong in a way that is hard to notice: a
   sign, a half step, a wrong metric. Which of the tests that you have met would find it?
   *Hint:* conservation laws, a known limit, a second method, the order of the error, and
   another observer.
