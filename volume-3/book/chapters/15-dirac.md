# Chapter 15 · The Dirac Equation

In 1928 Paul Dirac looked for an equation for the electron that respects relativity and is
of first order in time. He found that he needed four quantities whose products behave in a
peculiar way: each pair anticommutes, one squares to $+1$ and three to $-1$. Numbers cannot
do that, so he used matrices.

We have had such quantities since Chapter 8. They are the basis vectors of spacetime. This
chapter writes Dirac's equation without matrices, in the form that Hestenes found in 1967,
solves it for a free electron, lets a wave packet run, and reads off the magnetic moment.
The physics is Dirac's, and every result can be found with matrices as well. What the
language adds is a picture: the state of an electron is a rotor that turns a rest frame into
the frame of the electron, with a density and a phase.

**In this chapter you will learn:**

- why a relativistic wave equation of first order needs vectors that multiply;
- the Dirac–Hestenes equation, and how it translates to the usual one;
- why the wave of a free electron is a boost with a clock;
- what the mass does, seen step by step;
- where the magnetic moment with $g = 2$ comes from;
- which interpretations are settled, and which are proposals.

This chapter uses units with $c = 1$ and $\hbar = 1$. A mass is then also a frequency and an
inverse length.

## The square root of a wave equation

Quantum mechanics connects the energy and the momentum of a particle with the frequency and
the wave vector of a wave. For an electron, $E^2 - \mathbf{p}^2 = m^2$. If a wave
$\cos(p\cdot x)$ is to satisfy this, its equation must be

$$
\nabla^2\psi = -m^2\psi
$$

since each derivative brings down a factor $p$, and $p^2 = m^2$. This is the *Klein–Gordon
equation*. It is a good equation for some particles, but it is of second order in time. To
predict the future, one has to know $\psi$ and also $\dot\psi$, and then no combination of
the two can be a probability, which would have to be positive.

Dirac wanted a root of this equation. With numbers, $\sqrt{\nabla^2}$ makes no sense: what
is the root of $\partial_t^2 - \partial_x^2 - \partial_y^2 - \partial_z^2$? He wrote it as a
sum $\hat\gamma^0\partial_t + \hat\gamma^1\partial_x + \dots$ with unknown factors,
multiplied out, and found the rules that the factors have to obey.

For us, the root was there first. In Chapter 1 we found $\nabla^2 = \nabla\nabla$, and in
Chapter 11 the wave equation of light came from $\nabla$ taken twice. The derivative is a
vector, and it is the root of its square. Dirac's rules are the rules of the contraction
$\gamma _\mu\gamma _\nu + \gamma _\nu\gamma _\mu = 2\thinspace \gamma _\mu\cdot\gamma _\nu$. His step, seen
from here, was to take $\nabla$ seriously as a vector.

## The equation

What kind of object is $\psi$? Dirac needed columns of four complex numbers. That is eight
real numbers, and the even part of the algebra of spacetime has eight as well: a number, six
areas and the volume. This is no coincidence. As in Chapter 13, one can apply all elements
of the algebra to a fixed column, and the even ones are enough to get every other column
exactly once. In this form, the equation of Dirac reads

$$
\nabla\psi\thinspace  I\sigma_3 - eA\thinspace \psi = m\thinspace \psi\thinspace \gamma_0
$$

Here $A$ is the potential of Chapter 11, and $e$ is the charge of the particle with its
sign. $\sigma_3 = \gamma_3\gamma_0$ is the direction called $\mathbf{e}_3$ in Chapter 13,
and $I\sigma_3 = \gamma_2\gamma_1$ is the plane across it. Let us go through the parts:

- $\nabla\psi$ is a vector times an even element, so it is odd. So is $A\psi$. For the
  equation to make sense, the right side has to be odd as well, and this is what the
  $\gamma_0$ is for.
- $I\sigma_3$ squares to $-1$. It takes the place of $i$, as in Chapter 13.
- $\gamma_0$ and $\sigma_3$ on the right look as if one direction of time and one of space
  were special. They are not. If we choose others, $\gamma_0' = U\gamma_0\widetilde U$ and
  so on, then $\psi' = \psi\widetilde U$ solves the new equation. They are the reference
  from which $\psi$ turns, like $\mathbf{e}_3$ for a spin.

The library has the three elements on the right side of a state:

```rust
/// The plane that takes the place of the imaginary unit: `Iσ3 = γ2 γ1`.
pub fn phase_plane() -> Spacetime {
    Spacetime::basis(2) * Spacetime::basis(1)
}

/// The phase factor `e^(φ Iσ3)`. It belongs on the right side of a state.
pub fn phase(angle: f64) -> Spacetime {
    let (sin, cos) = angle.sin_cos();
    phase_plane() * sin + Spacetime::from(cos)
}

/// The flow of the probability, `ψ γ0 ψ̃`.
pub fn flow(state: Spacetime) -> Spacetime {
    state * Spacetime::basis(0) * state.reverse()
}
```

Is this really Dirac's equation? The section "At work" translates between the two, with a
program that checks the dictionary.

## A free electron

Without a field, try a wave with a constant amplitude $\psi_0$:

$$
\psi = \psi_0\thinspace e^{-I\sigma_3\thinspace p\cdot x}
$$

The derivative brings down $p$ on the left and $-I\sigma_3$ on the right. In the equation,
the two $I\sigma_3$ give $+1$, and what remains is algebra:

$$
p\thinspace \psi_0 = m\thinspace \psi_0\thinspace \gamma_0
$$

If $\psi_0$ has an inverse, this says $p = m\thinspace \psi_0\gamma_0\psi_0^{-1}$. We need something
that turns $m\gamma_0$, the momentum of an electron at rest, into $p$. In Chapter 9 this was
the job of a boost $L$. So $\psi_0 = L$ is a solution, and $\psi_0 = LR$ is another one,
with any rotation $R$ of space, because $R$ does not change $\gamma_0$. The boost says how
the electron moves, and the rotation where its spin points.

The program tries it. An electron moves with 0.6 of the speed of light along $\mathbf{e}_1$,
and at rest its spin was turned to $\mathbf{e}_1$ too:

```rust
// An electron with 0.6 of the speed of light along e1. At rest, its spin was turned
// from e3 to e1.
let boost = Versor::<Sta>::boost(Vector3::E1 * 0.6_f64.atanh());
let turn = Rotor3::exp(Bivector3::E31 * FRAC_PI_2);
let electron = Spacetime::from(boost * turn.into());
let momentum = boost.velocity() * MASS;
```

It inserts the wave into the equation, with the exact derivatives of Volume 1, Chapter 21,
and prints what is left:

```rust
/// The size of `∇ψ Iσ3 - m ψ γ0` at a point, for the wave `ψ = ψ0 e^(±Iσ3 p·x)`.
fn rest(amplitude: Spacetime, momentum: Spacetime, sign: f64, at: Spacetime) -> f64 {
    let (plane, g0) = (phase_plane(), Spacetime::basis(0));
    let wave = |x: Multivector<Sta, Dual>| {
        let angle = constant(momentum * sign).scalar_product(x);
        constant(amplitude) * (constant(plane) * angle.sin() + angle.cos().into())
    };
    let rest = vector_derivative(wave, at) * plane - value_at(wave, at) * g0 * MASS;
    rest.terms().map(|(_, x)| x * x).sum::<f64>().sqrt()
}
```

```text
momentum       1.25  0.75  0.00  0.00
flow ψ γ0 ψ̃    1.25  0.75  0.00  0.00
spin ψ γ3 ψ̃    0.75  1.25  0.00  0.00

amplitude   phase -p·x   phase +p·x
L                0.000        2.236
L I              2.236        0.000
```

The first zero is our solution. The last one comes a little later.

And the phase? For an electron at rest, $p\cdot x = mt$. The wave is a clock, with the
frequency $m$, everywhere in step. For a moving electron, $p\cdot x = m\thinspace v\cdot x$, and
$v\cdot x$ is the time *of the electron*. So the lines of equal phase are the lines of what
is simultaneous for the electron:

![Lines of equal phase for an electron at rest and for a moving electron.](../images/ch15-phases.svg)

We, who are not moving, cut through these lines at one time of our own. We find different
phases at different places: a wave, with the wavelength
$\lambda = 2\pi/\lvert\mathbf{p}\rvert$. This is how Louis de Broglie discovered in 1923
that matter has a wavelength. The wave of an electron is a clock, seen by somebody for whom
its "now" is tilted.

## What can be observed

From $\psi$ we can form vectors with a sandwich. Two of them have a direct meaning:

$$
J = \psi\thinspace \gamma_0\thinspace \widetilde\psi, \qquad s = \psi\thinspace \gamma_3\thinspace \widetilde\psi
$$

The first is the flow of the probability. Its time part $J\cdot\gamma_0$ is the density,
which is a sum of eight squares and therefore never negative. This was Dirac's first goal.
From the equation follows $\nabla\cdot J = 0$, so the probability is conserved (Exercise 2).
The second vector is the spin. In the table above, the momentum and the flow have the same
direction, and the spin is perpendicular to them, in the sense of spacetime.

In general, an even element with $\psi\widetilde\psi \neq 0$ can be written as

$$
\psi = \sqrt{\rho}\enspace e^{I\beta/2}\thinspace R
$$

because $\psi\widetilde\psi$ contains only a number and a volume. $\rho$ is the density as
the electron sees it, and $R$ is a rotor of spacetime with its six parameters. It turns the
fixed frame of the $\gamma _\mu$ into a frame at each point: the velocity
$R\gamma_0\widetilde R$, the spin direction $R\gamma_3\widetilde R$, and two more vectors
across both, whose angle is the phase. In Chapter 12, a rotor $L(\tau)$ described the frame
of a charge along its way. Now we have a frame at *every* event. That is the difference
between a particle and a field.

What about $\beta$? For the plane waves of electrons it is zero, and in the wave function of
a hydrogen atom it is not. Its meaning is still under discussion, and we do not claim to
know it.

## Negative energies

There was a second zero in the table. The volume $I$ anticommutes with vectors, so
$\psi_0 = LI$ satisfies the equation with the opposite sign, $p\psi_0 = -m\psi_0\gamma_0$,
and the wave needs the phase $+p\cdot x$. Compared with the first solution, its frequency
goes backward. If the frequency is the energy, then this electron has the energy $-E$.

![The energies that belong to each momentum, and the gap between them.](../images/ch15-energies.svg)

One cannot simply forget these solutions. A narrow packet or a strong field needs both
kinds. And if an electron can have any negative energy, why does it not fall down forever,
giving off light? Dirac's answer was bold: all these states are already occupied, and we
notice only what is missing. A hole in this sea would look like an electron with a positive
charge. In 1932 Carl Anderson found this particle in the cosmic radiation, the *positron*.
Today hospitals use it: a substance that emits positrons shows where a tumor consumes sugar,
because each positron finds an electron, and the two disappear into two flashes of light in
opposite directions.

The sea is no longer needed. In quantum field theory, the second kind of wave belongs to the
positron, with positive energy. But that theory has a variable number of particles, and it
is beyond this book. So keep in mind that the equation for *one* electron is an
approximation. It is excellent as long as there is not enough energy to create pairs, which
takes $2m$, the gap in the picture.

## What the mass does

Let us watch the equation at work, in one direction of space. Multiply it by $\gamma_0$ from
the left, without a field, and solve for the change in time:

$$
\dot\psi = -\sigma_1\thinspace \partial_x\psi - m\thinspace \gamma_0\psi\gamma_0\thinspace I\sigma_3
$$

First take $m = 0$. Split $\psi$ into two halves,
$\psi _\pm = \frac12(\psi \pm \sigma_1\psi)$, for which $\sigma_1$ acts like $+1$ and $-1$.
Then $\dot\psi _+ = -\partial_x\psi _+$. This half moves to the right without changing its
shape, at the speed of light. The other half moves to the left, also at the speed of light.

Now the mass term. $\sigma_1$ anticommutes with the $\gamma_0$ on the left, so the term
takes something from one half and puts it into the other. It is a rotation: applied twice,
the expression $\gamma_0\psi\gamma_0\thinspace I\sigma_3$ gives $-\psi$. After the time $dt$, $\psi$
has become $\psi\cos(m\thinspace dt) - \gamma_0\psi\gamma_0\thinspace I\sigma_3\sin(m\thinspace dt)$.

This gives a program that is almost too simple. Divide the line into cells, and choose the
time step so that light crosses one cell. Then nothing has to be approximated in space. One
half moves one cell to the right, the other half moves one cell to the left, and in between,
the mass mixes them:

```rust
impl Electron {
    fn step(&mut self) {
        self.mix(STEP / 2.0);
        self.fly();
        self.mix(STEP / 2.0);
    }

    /// One half moves a cell to the right, the other half a cell to the left.
    fn fly(&mut self) {
        let s1 = in_spacetime(Vector3::E1);
        let half = |sign: f64| {
            let part = |&psi: &Spacetime| (psi + s1 * psi * sign) * 0.5;
            self.cells.iter().map(part).collect::<Vec<_>>()
        };
        let [mut right, mut left] = [1.0, -1.0].map(half);
        right.rotate_right(1);
        left.rotate_left(1);
        self.cells = right.into_iter().zip(left).map(|(a, b)| a + b).collect();
    }

    /// The mass turns each half into the other.
    fn mix(&mut self, dt: f64) {
        let g0 = Spacetime::basis(0);
        let (sin, cos) = (self.mass * dt).sin_cos();
        for psi in &mut self.cells {
            *psi = *psi * cos - g0 * *psi * g0 * phase_plane() * sin;
        }
    }
}
```

The start is a packet made of many plane waves with similar momenta. Each has the amplitude
of a free electron, a boost:

```rust
impl Electron {
    /// Many plane waves with momenta around a mean value, each with its own amplitude.
    /// At the time zero they are in step in the middle, and nowhere else.
    fn packet(mass: f64, momentum: f64, amplitude: impl Fn(f64) -> Spacetime) -> Self {
        // These waves fit into the ring. A width of 3 needs a range of momenta of 1/6.
        let waves = (-40..=40).map(|n| TAU * f64::from(n) / (CELLS as f64 * STEP));
        let waves = waves.map(|k| {
            let weight = (-9.0 * (k - momentum).powi(2)).exp();
            (k, amplitude(k) * weight)
        });
        let waves: Vec<_> = waves.collect();
        let state = |x: f64| waves.iter().map(|&(k, wave)| wave * phase(k * x)).sum();
        let cells = (0..CELLS).map(place).map(state).collect();
        Self { mass, cells }
    }
}
```

```rust
// The energy is positive if the amplitude is a boost to the velocity of the wave.
let boost = |k: f64| Versor::<Sta>::boost(Vector3::E1 * k.asinh()).into();
let to_the_right = Spacetime::from(1.0) + in_spacetime(Vector3::E1);
let mut electrons = [
    Electron::packet(1.0, 0.0, boost),
    Electron::packet(1.0, 0.75, boost),
    Electron::packet(0.0, 0.75, |_| to_the_right),
];
```

```text
        at rest        momentum 0.75   without mass
time   place width     place width     place width
   0     0.00  3.00      0.00  3.01      0.00  3.00
   5     0.00  3.11      2.98  3.04      5.00  3.00
  10     0.00  3.41      5.96  3.13     10.00  3.00
  15     0.00  3.86      8.94  3.28     15.00  3.00
  20     0.00  4.42     11.92  3.47     20.00  3.00
  25     0.00  5.05     14.90  3.71     25.00  3.00
```

In each step, everything moves at the speed of light. Nevertheless the electron in the first
column stays where it is, and the second one, with the momentum 0.75 and the energy 1.25,
moves with $0.75/1.25 = 0.6$. (The packet also contains slower and faster waves. Their mean
is 0.596, which explains the 14.90 at the end.) The third one, without mass, moves with the
speed of light and keeps its shape. *The mass is what prevents a wave from running away.* It
turns the right half into the left half and back, and what remains on average is slow.

![Left: a way of many steps at the speed of light. Right: the density of a packet at six times.](../images/ch15-packet.svg)

Richard Feynman made a picture of this. The electron goes in zigzag, always at the speed of
light, like a bishop on a board of space and time. At each corner, the amplitude is
multiplied by a number proportional to the mass. The sum over all ways gives the wave.

The widths in the table show two more things. Packets spread, since a narrow packet needs a
range of momenta and hence of velocities. And the moving packet spreads more slowly than the
one at rest. Near the speed of light, more momentum hardly makes a particle faster:
$dv/dp = 1/\gamma^3$, which is about one half here.

### Trembling

What happens if we start with one half only, the one that moves to the right?

```rust
let mut electron = Electron::packet(1.0, 0.0, |_| to_the_right);
println!("\nstarted to the right, with mass\ntime   place   velocity");
for half in 0..=12 {
    let [x, _, velocity] = electron.observe();
    println!("{:4.1}  {x:6.2}     {velocity:5.2}", f64::from(half) / 2.0);
    for _ in 0..10 {
        electron.step();
    }
}
```

```text
started to the right, with mass
time   place   velocity
 0.0    0.00      1.00
 0.5    0.42      0.54
 1.0    0.46     -0.40
 1.5    0.09     -0.94
 2.0   -0.33     -0.57
 2.5   -0.39      0.36
 3.0   -0.02      0.97
 3.5    0.43      0.69
 4.0    0.57     -0.21
 4.5    0.26     -0.89
 5.0   -0.18     -0.71
 5.5   -0.33      0.16
 6.0   -0.04      0.90
```

The electron starts with the speed of light, turns around, and comes back. It swings with
the frequency $2m$ over a distance of about $1/m$. Erwin Schrödinger found this *trembling
motion* in 1930 and called it *Zitterbewegung*. It appears only if a packet contains waves
with positive *and* negative energies: the two frequencies $m$ and $-m$ beat with $2m$. The
packets of the first table, made of positive energies only, do not tremble. For a real
electron, the frequency would be $2.5 \times 10^{20}$ per second and the distance
$4 \times 10^{-13}$ meters, and nobody has seen it directly. It has been seen in systems
that imitate the Dirac equation, for example with a single ion in a trap in 2010.

## The magnetic moment

In Chapter 12 we took $g = 2$ from the experiment. The spin of an electron precesses twice
as fast as one would expect from a rotating charge. Dirac's equation knows this number.

Take a slow electron. Most of its phase is $e^{-I\sigma_3 mt}$, the clock of its rest mass.
We split it off, and divide the rest into a part that commutes with $\gamma_0$ and a part
that anticommutes:

$$
\psi = (\varphi + \chi)\thinspace e^{-I\sigma_3 mt}
$$

$\varphi$ consists of a number and the areas $I\sigma_k$. It is a state of Chapter 13. The
other part $\chi$ is small. Multiplying the equation by $\gamma_0$ from the left and sorting
gives two equations, one for each part. With a magnetic field only, and the abbreviation
$D\varphi = \vec\nabla\varphi\thinspace I\sigma_3 + e\mathbf{A}\varphi$, they are

$$
\dot\varphi\thinspace I\sigma_3 = -D\chi, \qquad 2m\thinspace \chi \approx -D\varphi
$$

In the second one, $\dot\chi$ was left out, because it is small compared with $2m\chi$.
Insert it into the first one:

$$
\dot\varphi\thinspace I\sigma_3 = \frac{1}{2m}\thinspace D^2\varphi
$$

This is Schrödinger's equation, the kinetic energy $\mathbf{p}^2/2m$. But $D$ is a vector,
and it does not commute with itself, because the derivative in it also acts on the
$\mathbf{A}$ next to it. In $D^2$ there is the term
$e\thinspace (\vec\nabla\mathbf{A})\varphi\thinspace I\sigma_3$. The geometric product of the derivative with
the potential contains the area $\vec\nabla\wedge\mathbf{A} = I\mathbf{B}$. Remove
$I\sigma_3$ on both sides, and the contribution of this term is

$$
\dot\varphi = \frac{e}{2m}\thinspace I\mathbf{B}\thinspace \varphi
$$

Compare it with the equation of Chapter 14, $\dot\psi = \frac12\kappa\thinspace I\mathbf{B}\thinspace \psi$.
The gyromagnetic ratio is $\kappa = e/m$, twice the value $e/2m$ of a rotating charge. So
$g = 2$.

The number does not come from relativity as such. It comes from the step from $\mathbf{p}^2$
to the square of a *vector* $\mathbf{p}$. As long as the parts of $\mathbf{p}$ commute, both
are the same. In a magnetic field they do not, and the difference is the magnetism of the
spin. With matrices, the calculation is the same, line by line.

The measured value is not 2 but 2.002319…, and Chapter 20 deals with the rest. It is a
success of quantum field theory, and no way of writing Dirac's equation explains it.

## Settled, and not settled

*Settled* is the equation, and with it the energies of the hydrogen atom including their
fine structure, the magnetic moment, and the scattering of electrons and light at high
energies. Also settled is the equivalence of the two forms. The even element and the column
contain the same eight numbers.

*A proposal* is Hestenes' reading of the parts. In his view, the phase is a real rotation in
the plane $I\sigma_3$, turned along with the electron, and the spin is the angular momentum
of a circular motion at the speed of light, the trembling of the last section. The picture
is attractive, and the algebra suggests it. But the equation does not force it upon us, it
is held by a minority, and there is no experiment that supports it against the usual
reading. The mathematics in this chapter does not depend on it.

*No help* can be expected from the new form for several electrons or for the creation of
pairs. There, physicists work with matrices and with the methods of quantum field theory.

## At work: reading a paper

Nearly everything that has been written about electrons is written with columns and
matrices. To use it, one has to translate, and here is a trap that has cost many people an
afternoon.

The matrices $\hat\gamma^\mu$ in the books have an *upper* index. The basis vectors of this
volume have a *lower* one. For the directions of space, the two differ by a sign:

```rust
/// Four complex numbers, as in the books.
type Column = [Even2; 4];

/// The unit imaginary.
const I: Even2 = Even2::new(0.0, 1.0);

/// Dirac's matrices with an upper index, in the usual form.
const UPPER: [fn(Column) -> Column; 4] = [
    |[a, b, c, d]| [a, b, -c, -d],
    |[a, b, c, d]| [d, c, -b, -a],
    |[a, b, c, d]| [d * -I, c * I, b * I, a * -I],
    |[a, b, c, d]| [c, -d, -a, b],
];

/// The matrix of the *vector* `γ_k`. For the directions of space, the sign changes.
fn vector(k: usize, column: Column) -> Column {
    let image = UPPER[k](column);
    if k == 0 { image } else { image.map(|z| -z) }
}
```

With this in place, an even element becomes a column if its matrix is applied to the first
column of all, which has a one at the top and three zeros:

```rust
/// The column of an even element: its matrix, applied to the first column of all.
fn column(state: Spacetime) -> Column {
    let first = [1.0, 0.0, 0.0, 0.0].map(Even2::from);
    let mut sum = [0.0; 4].map(Even2::from);
    for (blade, x) in state.terms() {
        // The matrix that stands on the right acts first.
        let factors: Vec<_> = blade.factors().collect();
        let image = factors
            .iter()
            .rev()
            .fold(first, |c, &k| vector(k as usize, c));
        for (total, z) in sum.iter_mut().zip(image) {
            *total += z * x;
        }
    }
    sum
}
```

And this is the dictionary, tested with a thousand random states:

```text
of 1000   columns                       even elements
   1000   matrix of γ_k times column    γ_k ψ γ0
   1000   i times column                ψ γ2 γ1
   1000   four numbers ψ̄ γ^k ψ          flow ψ γ0 ψ̃
   1000   the number ψ̄ ψ                number in ψ ψ̃
```

Now translate the equation of the books,
$i\hat\gamma^\mu\partial _\mu\lvert\psi\rangle = m\lvert\psi\rangle$. By the first line,
$\hat\gamma^\mu\partial _\mu$ becomes $\nabla\psi\gamma_0$. The second line appends
$I\sigma_3$, which commutes with $\gamma_0$. So we have
$\nabla\psi\thinspace I\sigma_3\thinspace \gamma_0 = m\psi$, and one more $\gamma_0$ on the right gives the
equation of this chapter. Appendix B has more lines.

When should you use which form? If you compute how electrons scatter, use matrices: the
tables, the programs and the tricks with traces exist. If you want to see what a state *is*,
how it moves and where its spin points, translate it into an even element and look at the
frame.

## Common confusions

**"Four components, so $\psi$ is a vector in spacetime."** It has four *complex* components,
and it is multiplied by a rotor on one side only. A full turn changes its sign. It is a
spinor, and the vectors are $J$ and $s$.

**"The electron really moves at the speed of light, in zigzag."** The zigzag is a way to
organize a sum of amplitudes. If you measure the way closely enough to see the corners, you
need an energy that creates pairs.

**"The state of a particle with negative energy is unphysical, so I delete it."** Then the
remaining waves cannot form a packet that is narrower than about $1/m$. The solutions belong
together.

**"Geometric algebra derives $g = 2$."** Dirac did, in 1928, with matrices. We have only
seen where in the calculation it happens: in the outer part of a product of two vectors.

## Summary

- The vector derivative is the root of the wave operator. A wave equation of first order is
  $\nabla\psi\thinspace I\sigma_3 - eA\psi = m\psi\gamma_0$, with an even $\psi$ of eight numbers.
- For a free electron, $\psi$ is a boost, a rotation for the spin, and a phase
  $e^{-I\sigma_3\thinspace p\cdot x}$. The phase is the clock of the electron.
- $\psi\gamma_0\widetilde\psi$ is the conserved flow of the probability, and
  $\psi\gamma_3\widetilde\psi$ the spin.
- A second kind of solution, with the phase $+p\cdot x$, leads to the positron.
- Without mass, two halves of the state run apart at the speed of light. The mass turns one
  into the other.
- For small speeds, Pauli's equation follows, with $g = 2$, from the area
  $\vec\nabla\wedge\mathbf{A}$ in a product of vectors.
- The even element and Dirac's column are equivalent.

## Exercises

1. Show that every solution of the free Dirac equation satisfies the Klein–Gordon equation.
   *Hint:* apply $\nabla$ from the left to $\nabla\psi\thinspace I\sigma_3 = m\psi\gamma_0$, and use
   that $I\sigma_3$ and $\gamma_0$ commute.

2. Show that $\nabla\cdot J = 0$ for a free electron. *Hint:* $\nabla\cdot J$ is the number
   in $(\nabla\psi)\gamma_0\widetilde\psi$, times two. From the equation,
   $\nabla\psi\thinspace \gamma_0 = -m\psi\thinspace I\sigma_3$, and $\psi\thinspace I\sigma_3\widetilde\psi$ contains
   no number, since it equals minus its reverse.

3. Check with rapidities that a slow electron has the wavelength $2\pi/mv$. How large is it
   for an electron with 100 eV, in meters? *Hint:* restore $\hbar$ and $c$ with
   $\hbar c = 197.3$ MeV fm, and use $E = \mathbf{p}^2/2m$ with $m = 0.511$ MeV. Compare
   with the size of an atom.

4. In `ch15_electron`, change the size of the cells to half, with twice as many. Make twice
   as many steps between two lines of the tables, since a step lasts as long as a cell is
   wide. Which numbers change? Then double the mass. *Hint:* the program is exact for
   $m = 0$. The error of the mixing goes with the square of the step.

5. Add a potential to the simulation: multiply each cell in each step by
   `phase(-e * V(x) * dt)`. Let the packet run against a smooth step that is higher than its
   kinetic energy, but lower than $2m$. *Hint:* the state is multiplied on the right. Put
   the step at $x = 10$, with a width of about 1. The electron must turn around.

6. Which plane waves with the momentum $p$ have the spin along the motion, and how does $s$
   look when the speed approaches that of light? Compare with $J$. *Hint:* the example
   `ch15_plane_waves` shows one case. Write $s$ and $J$ with $\cosh\alpha$ and
   $\sinh\alpha$.
