# Chapter 5 · Rotations and Complex Numbers

In Chapter 1 the area $\mathbf{e} _{12}$ squared to $-1$, and we let it pass. In Chapter 4 the
even elements $s + b\thinspace \mathbf{e} _{12}$ got a type of their own, because products of two
vectors had to live somewhere. This chapter asks what these elements *do*. The answer is that
they rotate and stretch vectors, and that you may have met them under another name: they are
the complex numbers.

In the usual course, complex numbers begin with an act of faith, a number $i$ with
$i^2 = -1$. Here nobody has to believe anything. The object that squares to $-1$ is a unit
square, and we know why it does.

**In this chapter you will learn:**

- why multiplying by $\mathbf{e} _{12}$ is a quarter turn;
- how even elements encode rotations and stretches, in Cartesian and in polar form;
- what the exponential of an area is, and why it describes steady rotation;
- how to treat circular motion without sines and cosines;
- how an electric circuit turns resistance and delay into one number.

## A quarter turn

From here on we call the unit area of the plane $I = \mathbf{e} _{12}$. Look at the table of
Chapter 4 again:

$$
\mathbf{e}_1 I = \mathbf{e}_2, \qquad \mathbf{e}_2 I = -\mathbf{e}_1
$$

Multiplying $\mathbf{e}_1$ by $I$ from the right turns it counterclockwise by 90°, and the
same happens to $\mathbf{e}_2$. Since every vector is a combination of the two, *every*
vector is turned by a quarter turn. Two quarter turns reverse a vector:

$$
\mathbf{a} I I = -\mathbf{a}
$$

That is the geometric content of $I^2 = -1$. There is nothing imaginary about it: half a turn
is minus one.

From the left, $I$ turns the other way, because it anticommutes with every vector of the
plane: $I\mathbf{a} = -\mathbf{a}I$.

## Any turn

To turn a vector $\mathbf{a}$ by an angle $\theta$, take $\cos\theta$ of the vector itself and
$\sin\theta$ of its quarter turn:

$$
\mathbf{a}' = \mathbf{a}\cos\theta + \mathbf{a}I\sin\theta =
\mathbf{a}\thinspace (\cos\theta + I\sin\theta)
$$

The rotation has become a factor. The even element $z = \cos\theta + I\sin\theta$ does not
depend on the vector it turns. If we multiply it by a length $r$, it also stretches. So every
even element has two forms,

$$
z = s + b\thinspace I = r\thinspace (\cos\theta + I\sin\theta)
$$

the first good for adding, the second good for multiplying. The length is
$r = \sqrt{s^2 + b^2}$. Multiplying by $z_1$ and then by $z_2$ turns by both angles, so

$$
(\cos\alpha + I\sin\alpha)(\cos\beta + I\sin\beta) = \cos(\alpha + \beta) + I\sin(\alpha +
\beta)
$$

Multiply out the left side and compare: the addition theorems of sine and cosine fall out,
both at once.

> [!NOTE]
> Replace $I$ by $i$, and you have the complex numbers with all their rules: they add
> component by component, they multiply with $i^2 = -1$, and their products commute. In
> geometric algebra, *vectors* and *complex numbers* are different things. A vector is an
> arrow. An even element is an operation on arrows, the ratio of two of them. The usual
> picture of the complex plane identifies the two by choosing an axis: the vector
> $\mathbf{x}$ becomes the number $z = \mathbf{e}_1\mathbf{x}$.

## The ratio of two vectors

What takes $\mathbf{a}$ to $\mathbf{b}$? Solve $\mathbf{a}z = \mathbf{b}$ by dividing:

$$
z = \mathbf{a}^{-1}\mathbf{b}
$$

So the geometric product of two unit vectors is the rotation between them:
$\mathbf{a}\mathbf{b} = \cos\theta + I\sin\theta$. This explains the two parts of the product
once more. The dot product is the cosine and the outer product is the sine, and they belong
together as the two coordinates of one rotation.

## Reversing

If $z$ turns by $\theta$, what turns back? Changing the sign of the area changes
$\sin\theta$ into $\sin(-\theta)$. The operation is called the **reverse**, and we write it
with a tilde:

$$
\widetilde{z} = s - b\thinspace I
$$

The name comes from its general meaning: write every product of vectors backward. A number
stays, and $\mathbf{e}_1\mathbf{e}_2$ becomes $\mathbf{e}_2\mathbf{e}_1 = -\mathbf{e} _{12}$. For
complex numbers this is the conjugate. The product with the reverse is the squared length,

$$
z\thinspace \widetilde{z} = s^2 + b^2
$$

and therefore $z^{-1} = \widetilde{z}/(z\widetilde{z})$. In Rust:

```rust
impl Even2 {
    /// The element of length `length` that turns by `angle`: `length · e^(angle e12)`.
    pub fn from_polar(length: f64, angle: f64) -> Self {
        Self::new(length * angle.cos(), length * angle.sin())
    }

    /// The exponential of `s + b e12`.
    pub fn exp(self) -> Self {
        Self::from_polar(self.scalar.exp(), self.bivector.xy)
    }

    /// The element with every product written backward: `s - b e12`.
    pub fn reverse(self) -> Self {
        Self::new(self.scalar, -self.bivector.xy)
    }

    /// The square of the length, `z z̃`.
    pub fn length_squared(self) -> f64 {
        (self * self.reverse()).scalar
    }

    /// The length.
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    /// The angle, between -π and π.
    pub fn angle(self) -> f64 {
        self.bivector.xy.atan2(self.scalar)
    }

    /// The element `z⁻¹` with `z z⁻¹ = 1`, or `None` for zero.
    pub fn inverse(self) -> Option<Self> {
        let square = self.length_squared();
        (square > 0.0).then(|| self.reverse() / square)
    }
}
```

The angle comes from `atan2`, which looks at the signs of both coordinates and finds the right
quadrant. A plain arctangent of $b/s$ would confuse opposite directions.

## The exponential of an area

Rotations that add their angles when they are multiplied should remind you of powers:
$e^a e^b = e^{a+b}$. The resemblance is exact. The exponential function is the sum

$$
e^x = 1 + x + \frac{x^2}{2} + \frac{x^3}{6} + \frac{x^4}{24} + \dots
$$

and nothing prevents us from putting an area into it. The powers of $I$ repeat every four
steps, $1, I, -1, -I$, so

$$
e^{I\theta} = \left(1 - \frac{\theta^2}{2} + \frac{\theta^4}{24} - \dots\right) +
I\left(\theta - \frac{\theta^3}{6} + \dots\right) = \cos\theta + I\sin\theta
$$

because the two brackets are the series of cosine and sine. This is **Euler's formula**. For
us it has a plain reading: $e^{I\theta}$ is the rotation by the angle $\theta$ in the plane
$I$. The exponent is not a number but an area, and it says both how far and *in which plane*
to turn. In the plane there is only one plane to choose. In space, from Chapter 8 on, this
will be the most useful formula of the book.

There is another way to see it, without series. Compose the rotation from many tiny ones. A
tiny turn is $1 + I\theta/n$: go one step ahead and a tiny step sideways. Repeating it $n$
times gives $(1 + I\theta/n)^n$, which is the definition of $e^{I\theta}$ as $n$ grows, just
as compound interest leads to $e^x$.

## At work: circular motion

A satellite moves on a circle with constant speed. If it turns by $\omega$ radians per
second, its position is

$$
\mathbf{x}(t) = \mathbf{x}_0\thinspace e^{I\omega t}
$$

The derivative of an exponential is the exponential times the derivative of the exponent. So

$$
\mathbf{v} = \dot{\mathbf{x}} = \mathbf{x}\thinspace \omega I, \qquad
\mathbf{a} = \dot{\mathbf{v}} = \mathbf{x}\thinspace \omega^2 I^2 = -\omega^2\thinspace \mathbf{x}
$$

![On a circle, the velocity is the position times ωI, a quarter turn ahead; one more factor gives the acceleration, which points inward.](../images/ch05-circular.svg)

Each derivative is one more quarter turn and one more factor $\omega$. The velocity is
perpendicular to the position, because a quarter turn is. The acceleration points to the
center, because two quarter turns are a half turn. You know the formula $a = \omega^2 r$ from
school, and here you see where its direction comes from.

The program `code/examples/ch05_circular_motion.rs` puts in the International Space Station:

```rust
// The International Space Station: about 6790 km from the center of the Earth,
// one turn in about 92.9 minutes.
let start = 6.79e6 * Vector2::E1;
let omega = TAU / (92.9 * 60.0) * Bivector2::I;

let position = |t: f64| start * Even2::from(omega * t).exp();
let velocity = |t: f64| position(t) * omega;
let acceleration = |t: f64| velocity(t) * omega;
```

The closures are the three formulas above, and `omega` is a `Bivector2`: a rate of turning is
an area per time. It then compares the velocity with a measured one, the change of the
position over a short time:

```text
after 10 minutes: 5295316 e1 + 4250145 e2 m
speed:        7654 m/s
acceleration: 8.63 m/s²
v by formula:    -4790.895 e1 + 5969.044 e2 m/s
v by difference: -4790.895 e1 + 5969.044 e2 m/s
a · x / |a||x| = -1.000
```

The acceleration of 8.63 m/s² is the gravity at that height, only an eighth less than on the
ground. The astronauts float not because gravity is absent, but because they and the station
fall together.

## At work: a circuit with a resonance

Apply an alternating voltage to a resistor, and the current follows it exactly. A coil delays
the current by a quarter period, because it resists *changes* of the current. A capacitor
does the opposite: its current runs a quarter period ahead. Electrical engineers describe a
voltage or a current that oscillates by a rotating arrow, whose shadow on an axis is the
value at each moment. Delays become angles, and a quarter period is a factor $I$.

For a resistor, a coil and a capacitor in series, the ratio of voltage to current is then an
even element, the **impedance**:

$$
Z = R + I\left(\omega L - \frac{1}{\omega C}\right)
$$

The number part consumes energy. The area part only stores it and gives it back, and it
depends on the frequency. The example `code/examples/ch05_resonance.rs` uses the formula and
divides:

```rust
/// A resistor, a coil and a capacitor in series.
struct Circuit {
    /// Ohms.
    resistance: f64,
    /// Henries.
    inductance: f64,
    /// Farads.
    capacitance: f64,
}

impl Circuit {
    /// Voltage divided by current, at a frequency in hertz.
    fn impedance(&self, frequency: f64) -> Even2 {
        let omega = TAU * frequency;
        Even2::new(
            self.resistance,
            omega * self.inductance - 1.0 / (omega * self.capacitance),
        )
    }
}
```

```rust
let circuit = Circuit {
    resistance: 50.0,
    inductance: 0.1,
    capacitance: 1e-6,
};
let voltage = Even2::from(10.0);

println!("frequency   current   phase");
for frequency in [100.0, 300.0, 450.0, 503.3, 560.0, 800.0, 2000.0] {
    let impedance = circuit.impedance(frequency);
    let current = voltage * impedance.inverse().expect("R is not zero");
    println!(
        "{frequency:6.1} Hz   {:5.1} mA   {:+5.1}°",
        1000.0 * current.length(),
        current.angle().to_degrees()
    );
}
```

```text
frequency   current   phase
 100.0 Hz     6.5 mA   +88.1°
 300.0 Hz    28.9 mA   +81.7°
 450.0 Hz   115.2 mA   +54.8°
 503.3 Hz   200.0 mA    -0.0°
 560.0 Hz   118.9 mA   -53.5°
 800.0 Hz    32.5 mA   -80.7°
2000.0 Hz     8.5 mA   -87.6°
```

At low frequencies the capacitor dominates, and the current runs almost a quarter period
ahead. At high frequencies the coil does, and it lags behind. In between, near 503 Hz, the two
cancel. The circuit then behaves like a resistor alone, the current is largest, and the phase
passes through zero. Old radios selected a station this way.

Notice what we did *not* need: a trigonometric identity. The usual way to add
$A\sin(\omega t)$ and $B\cos(\omega t)$ is tedious, and adding even elements is not.

## Common confusions

**"Left or right?"** In this chapter vectors are multiplied from the right,
$\mathbf{a}\thinspace e^{I\theta}$. From the left the same element turns the other way:
$e^{I\theta}\mathbf{a} = \mathbf{a}\thinspace e^{-I\theta}$. Chapter 6 shows a form that uses both sides
and settles the matter, also in space.

**"Is $I$ the same as $i$?"** As far as the plane goes, it behaves the same. But $I$ has more
to it: it anticommutes with vectors, and it names a particular plane. In space there will be
many different unit areas, each squaring to $-1$. The letter $i$ cannot tell them apart.

**"Do rotations commute?"** In the plane they do, because there is only one plane to turn in.
This is an accident of two dimensions, and Chapter 8 will miss it.

## Summary

- Multiplying a vector by $I = \mathbf{e} _{12}$ from the right is a quarter turn, and
  $I^2 = -1$ says that two of them make a half turn.
- Even elements $r(\cos\theta + I\sin\theta) = r\thinspace e^{I\theta}$ rotate and stretch. They are the
  complex numbers, with a plane attached.
- The product of two unit vectors is the rotation between them.
- The reverse $\widetilde{z}$ turns back, and $z\widetilde{z}$ is the squared length.
- Uniform rotation is $\mathbf{x}_0 e^{I\omega t}$. Every derivative multiplies by
  $\omega I$.
- Oscillations of one frequency become even elements, and delays become angles.

## Exercises

1. Derive the formula for $\cos 3\theta$ in terms of $\cos\theta$.
   *Hint:* expand $(\cos\theta + I\sin\theta)^3$ and compare the numbers on both sides.

2. Find all even elements $z$ with $z^3 = 1$, and draw them.
   *Hint:* use the polar form. Turning three times by the same angle must give full turns.

3. A damped oscillation is $\mathbf{x}(t) = \mathbf{x}_0\thinspace e^{(-\gamma + I\omega)t}$. Compute
   the velocity, and the angle between velocity and position.
   *Hint:* the velocity is $\mathbf{x}(-\gamma + I\omega)$. Read the angle from the factor. This
   path is a spiral that crosses every ray from the center at the same angle.

4. Show that the triangle with the corners $\mathbf{a}$, $\mathbf{b}$, $\mathbf{c}$ is
   equilateral and counterclockwise if and only if
   $\mathbf{c} - \mathbf{a} = (\mathbf{b} - \mathbf{a})\thinspace e^{I\pi/3}$. Write a function that
   finds $\mathbf{c}$.
   *Hint:* `Even2::from_polar(1.0, PI / 3.0)`.

5. In `ch05_resonance.rs`, compute the resonance frequency by a formula instead of reading it
   off the table, and check it. What happens to the peak when you halve the resistance?
   *Hint:* the area part of $Z$ vanishes when $\omega^2 = 1/(LC)$.
