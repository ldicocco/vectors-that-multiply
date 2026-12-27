# Chapter 9 · Boosts Are Rotations

Sitting in a moving train, you have a different time direction from someone on the platform.
In Volume 1 we met one kind of map that turns a direction into another without changing any
product: a rotor. So the question "how do the measurements of two observers compare?" has an
answer that we have already programmed. Only the plane is new. It contains a time direction,
its unit area squares to $+1$, and the exponential series that gave cosine and sine now
gives their hyperbolic relatives.

The usual name for the result is *Lorentz transformation*, after Hendrik Lorentz, who found
the formulas before Albert Einstein found what they mean. In most books they are four
equations with square roots. Here they are one product, and we have applied it to so many
things by now that the interesting part can start at once.

**In this chapter you will learn:**

- how a rotor in a plane with time takes one observer to another;
- time dilation, length contraction and the loss of simultaneity, read off one picture;
- why rapidities add and velocities do not;
- the Doppler effect and aberration, each in one line;
- why two boosts in different directions leave a rotation behind;
- how to calculate near the speed of light without losing all digits.

## A rotor with a hyperbolic angle

Volume 1, Chapter 16 turned the time direction $\gamma_0$ toward $\gamma_1$ with
$e^{-\alpha\gamma_0\gamma_1/2}$. This is the old rule for a rotor, with the plane from the
first vector to the second. In Chapter 8 we have called $\gamma_1\gamma_0$ the direction
$\mathbf{e}_1$ of an observer, and exchanging two perpendicular vectors changes the sign. So
the same rotor looks friendlier:

$$
L = e^{\alpha\mathbf{e}_1/2} = \cosh\frac{\alpha}{2} + \mathbf{e}_1\sinh\frac{\alpha}{2}
$$

The series gives hyperbolic functions because $\mathbf{e}_1^2 = +1$. This rotor is a **boost**
along $\mathbf{e}_1$. Since $\mathbf{e}_1$ anticommutes with $\gamma_0$, one side of the
sandwich can be brought to the other, and

$$
L\gamma_0\widetilde{L} = e^{\alpha\mathbf{e}_1}\gamma_0 = \gamma_0\cosh\alpha + \gamma_1\sinh\alpha
$$

Compare it with the velocity in spacetime of Chapter 8. The ordinary velocity is the ratio
of the parts, $v = \tanh\alpha$, and the first part is the factor by which the clock is
slow, $\cosh\alpha = 1/\sqrt{1 - v^2}$. The angle $\alpha$ is called the **rapidity**. For
slow things it is the velocity itself, since $\tanh\alpha \approx \alpha$.

In the library, a boost is a `Versor<Sta>`, like any other motion. It is created from a
vector that points along the motion and has the length $\alpha$:

```rust
impl Versor<Sta> {
    /// The boost `e^(α/2)`. The vector `α` points along the motion, and its length is
    /// the rapidity.
    pub fn boost(rapidity: Vector3) -> Self {
        // `exp` computes `e^(-Θ/2)`.
        Self::exp(-in_spacetime(rapidity))
    }

    /// The velocity of somebody who was at rest before the motion: the image of `γ0`.
    pub fn velocity(self) -> Spacetime {
        self.apply(Spacetime::basis(0))
    }
}
```

There is no new type for boosts, although `Rotor3` had one. The reason will appear below:
the product of two boosts is in general no boost.

As always, a rotor can be read in two ways. $L x \widetilde{L}$ *moves* things. It takes a
clock at rest and makes it fly. And $\widetilde{L} x L$ is what the flying observer *measures*:
it brings the observer's own axes back to $\gamma_0, \gamma_1, \dots$, where the components
can be read off. The motion and the change of the observer are inverse to each other, as in
Volume 2, where a turning body and the view from the turning body differed by the same
exchange.

## One picture, three effects

Somebody flies past with $v = 0.6$, and carries a clock and a rod of length 1 that points
forward. At rest, one second on the clock would be the event $\gamma_0$, and the front end
of the rod at time zero would be $\gamma_1$. The boost gives:

```text
the clock shows 1         1.25 g0 + 0.75 g1
the front end of the rod  0.75 g0 + 1.25 g1
the front end at the time 0: 0.80 g1
```

![A clock and a rod that fly past with 0.6 of the speed of light. The gray strip is the rod at all times.](../images/ch09-classics.svg)

**The clock is slow.** The moving clock shows 1 at the event $u$. For us this event has the
time 1.25.

**Simultaneous is relative.** For the person with the rod, its front end at time zero is
simultaneous with the origin. For us, this event has the time 0.75. Both ends of a rod "at
the same time" are different pairs of events for the two.

**The rod is short.** To measure the length of a moving thing, we look where its ends are at
one moment, *our* moment. This is where the strip crosses the horizontal axis. The worldline
of the front end passes through $0.75\gamma_0 + 1.25\gamma_1$ with the velocity 0.6, so at
the time 0 it was at $1.25 - 0.6 \cdot 0.75 = 0.8$. The rod is shorter than 1 by the factor
$\sqrt{1 - v^2}$. The boost did not shrink it. We have cut the same strip along another
line.

Now the other side. The person with the rod says that *our* clock is slow and *our* rods are
short. The picture shows that this is no contradiction. The orange dashed line joins the
events that are simultaneous for the other person when the moving clock shows 1. It meets
our worldline at 0.8. So this person says: "when my clock showed 1, theirs showed 0.8." And
we say: "when that clock showed 1, ours showed 1.25." Both are right, because the two
sentences use different lines for the word "when".

## Adding velocities

Two boosts in the same direction commute, and the exponents add:

$$
e^{\beta\mathbf{e}_1/2}\thinspace e^{\alpha\mathbf{e}_1/2} = e^{(\alpha + \beta)\mathbf{e}_1/2}
$$

Rapidities add up as angles do. For the velocities, this is the addition theorem of the
hyperbolic tangent,

$$
\tanh(\alpha + \beta) = \frac{\tanh\alpha + \tanh\beta}{1 + \tanh\alpha\tanh\beta} = \frac{u + v}{1 + uv}
$$

which is Einstein's rule. The program builds a rocket with six stages. Each stage gains half
of the speed of light, seen from the stage before:

```rust
let step = Versor::boost(Vector3::E1 * 0.5_f64.atanh());
let mut total = Versor::identity();
println!("\nstages  rapidity     speed");
for stage in 1..=6 {
    total = step * total;
    let rapidity = f64::from(stage) * 0.5_f64.atanh();
    println!("{stage:6}  {rapidity:8.4}  {:8.6}", speed(total));
}
```

```text
stages  rapidity     speed
     1    0.5493  0.500000
     2    1.0986  0.800000
     3    1.6479  0.928571
     4    2.1972  0.975610
     5    2.7465  0.991803
     6    3.2958  0.997260
```

The rapidity grows steadily and has no limit. The speed is what the hyperbolic tangent makes
of it, and never reaches 1. If physics had started with rapidities, nobody would have been
surprised that they can be arbitrarily large, and that light, whose rapidity would be
infinite, cannot be reached.

For two velocities $u$ and $w$ in arbitrary directions, no formula with components is
needed. In Chapter 8, an observer $u$ found the time $x \cdot u$ and the place $x \wedge u$
of any event. Do this with the vector $w$, and the ratio of the two parts is the velocity
that $u$ measures:

$$
\mathbf{v}_{\text{rel}} = \frac{w \wedge u}{w \cdot u}, \qquad w \cdot u = \cosh\alpha
$$

The second equation is worth remembering. The Lorentz factor between any two observers is
the product of their velocities in spacetime, as the cosine of the angle was the product of
two unit vectors.

## Light

A ray of light has a vector $k$ with $k^2 = 0$. Its time part is the frequency $\omega$, and
its space part has the same size and points along the ray, as in Chapter 6. An observer $u$
measures the frequency $k \cdot u$.

Take light along $\mathbf{e}_1$, with $k = \omega(\gamma_0 + \gamma_1)$. A short calculation
gives $\mathbf{e}_1 k = k$ and $k\thinspace \mathbf{e}_1 = -k$. Therefore the rotor does nothing to
$k$ but multiply it:

$$
L k \widetilde{L} = e^{\alpha}\thinspace k, \qquad \widetilde{L} k L = e^{-\alpha}\thinspace k
$$

![A boost stretches one direction of light and shrinks the other. The area stays the same.](../images/ch09-stretch.svg)

This is perhaps the best picture of a boost. The two directions of light are its *eigenvectors*.
One is stretched by $e^\alpha$, the other shrinks by $e^{-\alpha}$, and the product, the
area, stays. No direction of a plane survives a rotation, but in spacetime light is still
light for everybody, only with another frequency.

If you run ahead of the light with the rapidity $\alpha$, you see the frequency
$\omega e^{-\alpha}$, and the light becomes redder. If you run toward it, you see
$\omega e^{\alpha}$. This is the **Doppler effect**. For sound, two formulas are needed, one
for a moving source and one for a moving listener, because the air decides who is moving.
For light there is only one.

Light from the side changes its frequency and also its direction. It is the same effect that
makes rain hit the front window of a car. A star at the angle $\theta$ from the direction of
the flight sends light with
$k = \omega(\gamma_0 - n_1\gamma_1 - n_2\gamma_2 - n_3\gamma_3)$, where $\mathbf{n}$ points *toward*
the star. The program asks what a moving observer makes of it:

```rust
/// Light with this frequency that comes from the direction of a star.
fn light(frequency: f64, star: Vector3) -> Spacetime {
    event(frequency, star * -frequency)
}

/// The frequency of light, and the cosine of the angle between its star and `e3`, for
/// somebody who moves with the boost.
fn look(light: Spacetime, boost: Versor<Sta>) -> (f64, f64) {
    let own = boost.inverse().apply(light);
    let (frequency, along) = time_and_place(own);
    (frequency, -along.dot(Vector3::E3) / frequency)
}
```

```text
at rest     speed 0.5             speed 0.99
  angle     angle  frequency      angle  frequency
     0°      0.0°      1.732      0.0°     14.107
    30°     17.6°      1.655      2.2°     13.167
    60°     36.9°      1.443      4.7°     10.598
    90°     60.0°      1.155      8.1°      7.089
   120°     90.0°      0.866     14.0°      3.580
   150°    130.2°      0.655     29.6°      1.011
   180°    180.0°      0.577    180.0°      0.071
```

At half of the speed of light, a star at right angles has moved forward to 60°, and at 0.99
even a star that is almost behind you appears in front. In between lies a simple law. Let us
write the light as $\widetilde{L}kL$, with the part along the flight and the part across.
The part across does not change, and the other two mix with $\cosh\alpha$ and $\sinh\alpha$:

$$
\omega' = \omega(\cosh\alpha + \cos\theta\sinh\alpha), \quad
\omega'\cos\theta' = \omega(\cos\theta\cosh\alpha + \sinh\alpha), \quad
\omega'\sin\theta' = \omega\sin\theta
$$

Add the first two and divide the third by the sum. In the sum,
$\cosh\alpha + \sinh\alpha = e^\alpha$ is a common factor, and $\sin\theta/(1 + \cos\theta)$
is the tangent of half the angle. So

$$
\tan\frac{\theta'}{2} = e^{-\alpha}\tan\frac{\theta}{2}
$$

This is called **aberration**. The tangent of half the angle has a meaning. Project the sky
onto a flat map, from the point exactly behind you. This is the *stereographic projection*,
which is used for maps of the polar regions, and it places the star at the distance
$\tan\frac{\theta}{2}$ from the center, up to the scale. So a boost only changes the scale
of the map. The projection is an inversion as in Volume 1, Chapter 19, and maps circles to
circles. That is why a circle of stars on the sky remains a circle for everybody.

![Twenty-four stars around an observer who moves to the right.](../images/ch09-sky.svg)

The program counts it with ten thousand stars at random places:

```text
stars within 30° of the direction of the flight, of 10000
speed 0.00:   677
speed 0.50:  1785
speed 0.90:  5801
speed 0.99:  9346
```

You do not need a rocket to observe this. The Earth moves around the Sun with a
ten-thousandth of the speed of light, and all stars trace small ellipses in the course of a
year:

```text
the Earth's motion moves a star by 20.5 arc seconds
```

James Bradley discovered this in the 1720s, when he looked for something else, and measured
about 20 arc seconds. It was the first direct proof that the Earth moves, and it gave him
the speed of light within a few percent.

## Two boosts make a turn

Boost along $\mathbf{e}_1$ first and then along $\mathbf{e}_2$. The product of the two
rotors has four terms:

$$
e^{\beta\mathbf{e}_2/2}\thinspace e^{\alpha\mathbf{e}_1/2} = c_\beta c_\alpha + c_\beta s_\alpha\thinspace \mathbf{e}_1 + s_\beta c_\alpha\thinspace \mathbf{e}_2 - s_\beta s_\alpha\thinspace \mathbf{e}_{12}
$$

where $c _\alpha = \cosh\frac{\alpha}{2}$ and $s _\alpha = \sinh\frac{\alpha}{2}$. The first
three terms could belong to a boost in some direction between. The last cannot. It is an
area of space, which generates rotations. Two boosts are not a boost, but a boost and a
rotation.

This should remind you of the sphere. Walk along the equator, then up a meridian, without
ever turning the arrow in your hand. Compared with somebody who took the direct way, your
arrow is turned. (Volume 1, Chapter 8 had two rotations in different planes whose product
turned in a third.) Velocities in spacetime form a surface too, the hyperbola of Chapter 8
with two more dimensions, and it is curved.

Every product of boosts and rotations can be taken apart into *one* boost and one rotation.
The image of $\gamma_0$ gives the boost, and what is left does not move $\gamma_0$:

```rust
/// The rapidity of a velocity in spacetime, as a vector of the observer `γ0`.
pub fn rapidity(velocity: Spacetime) -> Vector3 {
    // The length of `w` is the hyperbolic sine of the rapidity.
    let (_, w) = time_and_place(velocity);
    let sine = w.length();
    let factor = if sine > 1e-8 {
        sine.asinh() / sine
    } else {
        1.0
    };
    w * factor
}

impl Versor<Sta> {
    /// Takes a product of boosts and rotations apart: first a rotation, then a boost.
    ///
    /// `None` if the versor reverses the time or mirrors the space.
    pub fn boost_and_turn(self) -> Option<(Vector3, Rotor3)> {
        let rapidity = rapidity(self.velocity());
        let rest = Self::boost(rapidity).inverse() * self;
        let element = in_space(rest.into());
        let [_, axis] = split(element);
        let turn = Rotor3::normalize(Even3 {
            scalar: element.scalar(),
            bivector: axis.plane(),
        })?;
        Some((rapidity, turn))
    }
}

impl From<Rotor3> for Versor<Sta> {
    fn from(turn: Rotor3) -> Self {
        let element = Multivector::<G3>::from(Even3::from(turn));
        Self::from_checked(element.into())
    }
}
```

For a product $B R$ of a boost and a rotation, the number is $C\cos\frac{\theta}{2}$ and the
area of space $-C\sin\frac{\theta}{2}\thinspace \mathbf{e} _{12}$, with the same factor $C$ from the
boost. Compare this with the four terms above, and the angle appears:

$$
\tan\frac{\theta}{2} = \tanh\frac{\alpha}{2}\thinspace \tanh\frac{\beta}{2}
$$

```text
boosts along e1, then along e2      turn     formula
both with 0.010                   0.0029°     0.0029°
both with 0.500                   8.2132°     8.2132°
both with 0.900                  42.8962°    42.8962°
both with 0.999                  84.8800°    84.8800°
```

This is called the **Wigner rotation**. At everyday speeds it is so small that nobody
notices it. The angle grows with the *product* of the speeds. But for an electron that
circles in an atom or in a storage ring, the direction of the velocity changes all the time,
and the small turns add up. This *Thomas precession* corrected the theory of spectral lines
by a factor of two in 1926. Chapter 10 carries a gyroscope around a circle and measures it.

## At work: digits near the speed of light

Accelerators and cosmic rays work so close to the speed of light that the speed is a bad
number to store. The program takes three particles, given by their energy as a multiple of
the rest energy, which is $\cosh\alpha$ (Chapter 10 will show this):

```rust
// The energy as a multiple of the rest energy.
let particles = [
    ("electron in a television tube", 1.05),
    ("proton in the LHC", 7247.0),
    ("cosmic ray of 1991", 3.4e11),
];
println!("\n                               rapidity   1 - v, naive   1 - v");
for (name, energy) in particles {
    let rapidity: f64 = f64::acosh(energy);
    let naive = 1.0 - rapidity.tanh();
    let better = 2.0 / ((2.0 * rapidity).exp() + 1.0);
    println!("{name:30} {rapidity:8.3}   {naive:12.3e}   {better:.3e}");
}
```

```text
                               rapidity   1 - v, naive   1 - v
electron in a television tube     0.315       6.951e-1   6.951e-1
proton in the LHC                 9.581       9.520e-9   9.520e-9
cosmic ray of 1991               27.245        0.000e0   4.325e-24
```

The first two are fine. In the last line, $1 - v$ is zero for the computer. The speed
differs from 1 only in the 24th digit, and an `f64` has 16. Whoever stores the speed has
lost everything: a particle at the speed of light, with infinite energy. The rapidity is 27.2,
a harmless number with all its digits. From it, the difference to the speed of light follows
without a subtraction, $1 - \tanh\alpha = 2/(e^{2\alpha} + 1)$.

(The third particle exists. It was registered in Utah in 1991, with an energy of about 50
joules, as much as a brick has that falls from two meters. In a race against light over a
whole year, it would be some forty nanometers behind.)

This is a general rule, not a trick for physicists. When a quantity crowds against a limit,
store another one that has no limit. Statisticians do the same with probabilities close to
1, for which they keep the logarithm of the odds. By the way, the function is the same:
$\tanh$ of half the log-odds is $2p - 1$.

## At work: how to hear a planet

In 1995, Michel Mayor and Didier Queloz found the first planet of another star like the Sun.
They did not see it. They saw that the star, 51 Pegasi, came nearer and went away again
every 4.2 days, with a speed of about 56 meters per second. Its light changes color by the
factor $e^{\alpha}$, with a rapidity of $1.9 \times 10^{-7}$. A yellow line in the spectrum
moves by about a ten-thousandth of a nanometer. The instrument had to compare thousands of
lines at once.

For such small rapidities, $e^\alpha \approx 1 + v$, and nobody needs the algebra of
spacetime. It is needed for the correction. The Earth itself moves around the Sun, 500 times
as fast as the star wobbles, and the observatory turns with the Earth. All this has to be
removed with an error below one meter per second, and then the terms with $v^2$ count. With
$v = 10^{-4}$, half of $v^2$ corresponds to 1.5 meters per second.

## Common confusions

**"Does the rod really become shorter?"** Nothing happens to the rod. Its worldlines form a
strip in spacetime, and the width of a strip depends on the direction in which you cut it.
Slices of a round loaf are longer when you cut it at an angle. In spacetime they are
shorter.

**"If both see the other's clock slow, whose is right in the end?"** As long as both move
uniformly, they meet at most once and can never compare the clocks twice at the same place.
If they do meet again, one of them has changed the velocity, and the lengths of the two
worldlines decide, as for the twins of Chapter 8.

**"What one sees and what one measures."** Time dilation and length contraction are about
events, after the travel time of the light has been taken into account. The Doppler effect
and aberration are about the light that arrives. A clock that comes toward you *runs* slow
but *looks* fast.

**"The boost formula in my book has the opposite sign."** It probably describes what the
moving observer measures, $\widetilde{L}xL$, and not what a moving object does,
$Lx\widetilde{L}$. The two differ by the sign of $\alpha$.

## Summary

- A boost is a rotor $L = e^{\alpha\mathbf{e}_1/2}$ in a plane that contains time. It turns
  $\gamma_0$ into $\gamma_0\cosh\alpha + \gamma_1\sinh\alpha$, and the speed is
  $\tanh\alpha$.
- $L x\widetilde{L}$ moves things, and $\widetilde{L}xL$ is what the moving observer
  measures.
- Slow clocks, short rods and the relativity of "now" are one fact, seen in three ways.
- Along one line, rapidities add. For any two velocities in spacetime,
  $w \cdot u = \cosh\alpha$.
- A boost multiplies light by $e^{\pm\alpha}$: the Doppler effect. The directions of stars
  change according to $\tan\frac{\theta'}{2} = e^{-\alpha}\tan\frac{\theta}{2}$.
- Two boosts in different directions are a boost and a rotation.
- Near the speed of light, store the rapidity and not the speed.

## Exercises

1. Two probes leave the Earth in opposite directions, each at 0.6 of the speed of light. How
   fast is one, seen from the other? Solve it once with rapidities and once with
   $w \wedge u$ and $w \cdot u$. *Hint:* $\tanh^{-1}(0.6) = \ln 2$.

2. Show that $\mathbf{e}_1 k = k$ and $k\thinspace \mathbf{e}_1 = -k$ for $k = \gamma_0 + \gamma_1$,
   and derive $Lk\widetilde{L} = e^\alpha k$ from the series. What happens to
   $\gamma_0 - \gamma_1$? *Hint:* $\mathbf{e}_1 = \gamma_1\gamma_0$, and equal neighbors
   become their squares.

3. A rod of length 1 flies with the speed 0.6 through a shed that is 0.8 long and has two
   doors. For the shed, there is a moment when the rod is inside completely and both doors
   are shut. For the rod, the shed is only 0.64 long. Find the times of the two events "the
   door closes" for the rod, and explain. *Hint:* the events are the origin and
   $0.8\gamma_1$. Use `observe`.

4. A radar sends a pulse every second to a probe that moves away with the rapidity $\alpha$.
   How much time lies between the echoes? A police radar measures cars in this way. For
   $v \ll 1$, by which fraction does the frequency change? *Hint:* the factor $e^{-\alpha}$
   appears twice.

5. Boost along $\mathbf{e}_1$ with $\alpha$ and then along $\mathbf{e}_2$ with $\beta$. Show
   that the total rapidity $\eta$ is given by $\cosh\eta = \cosh\alpha\cosh\beta$. What is
   this for small rapidities? *Hint:* $\cosh\eta$ is the $\gamma_0$ part of the image of
   $\gamma_0$. For small angles, $\cosh\alpha \approx 1 + \alpha^2/2$.

6. Which share of all stars should appear within 30° of the direction of the flight? Derive
   a formula with aberration, compare it with the counts of `ch09_starry_sky`, and draw a
   random sky for $v = 0.9$ to see the circles of the text. *Hint:* on the unit sphere, the
   area within the angle $\theta$ of a point is $2\pi(1 - \cos\theta)$, out of $4\pi$.
