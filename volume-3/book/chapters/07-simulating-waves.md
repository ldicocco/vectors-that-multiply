# Chapter 7 · Simulating Waves

In 1966, Kane Yee published a short paper about solving Maxwell's equations with a computer.
He placed the components of the fields at different points of a grid, half a step apart, the
electric ones on the edges of small cubes and the magnetic ones on the faces. And he let the
two take turns in time. The paper was hardly noticed for years. Today its method simulates
phone antennas, stealth aircraft, optical chips, and the head of a person who holds a phone.

At first sight, Yee's arrangement looks like a clever trick. After Chapter 3, it is the only
one that comes to mind. A vector belongs on edges and an area on faces. The equation of
Chapter 5 connects them by $\nabla$, and our grid already has a $\nabla$ that keeps its laws
exactly. All that is missing is the time.

**In this chapter you will learn:**

- how Maxwell's equation becomes two lines that take turns;
- why no magnetic charge appears in the simulation, not even after thousands of steps;
- how large a time step may be, and what a step that is too large looks like;
- why short waves on a grid are too slow;
- how to simulate metal, glass, and an open end;
- why nothing gets through a narrow metal channel, and what two slits do to light.

## Two fields that take turns

In empty space, the equation is $\partial_t F = -\nabla F$. The grade of $\mathbf{E}$ is 1
and that of $I\mathbf{B}$ is 2. Since $\nabla$ changes the grade by one, each of the two
gets its change from the other:

$$
\frac{\partial\mathbf{E}}{\partial t} = -\nabla\cdot(I\mathbf{B}), \qquad
\frac{\partial(I\mathbf{B})}{\partial t} = -\nabla\wedge\mathbf{E}
$$

You know such a pair from mechanics. The position changes with the momentum, and the
momentum with the position. Volume 2, Chapters 3 and 17 have shown how to simulate it. Move
one with the current value of the other, then the other with the *new* value of the first,
and so on. The two leap over each other, and errors do not add up over long times. For the
fields we do the same, and here is the complete method:

```rust
impl<const D: usize> GridField<f64, D> {
    /// Moves the part of one grade on by the time `dt`, with `∂F/∂t = -∇F`.
    ///
    /// The other grades stay as they are. Take turns with two neighboring grades, and
    /// each one always sees the newest values of the other.
    pub fn leap(&mut self, grade: u32, dt: f64) {
        let change = self.nabla().grade(grade);
        self.add_scaled(&change, -dt);
    }
}
```

One step of a simulation is `leap(1, dt)` followed by `leap(2, dt)`. In time, the magnetic
field is always half a step beside the electric one, as in space it is half a cell beside
it.

The function does not know that it simulates light. It works for any two neighboring grades.
Take a number on the points and a vector on the edges, and it simulates sound: the pressure
changes with the divergence of the velocity, and the velocity with the gradient of the
pressure.

## What stays exact

The first test starts with a wild field in three dimensions. Every edge gets a random
number. The magnetic field starts as $\nabla\wedge\mathbf{A}$ with another random field, so
that it has no magnetic charge. Then the program takes 2000 steps:

```rust
let mut field = random_field(&mut Random::new(71));
let electric_charge = field.inner().grade(0);
for _ in 0..2000 {
    field.leap(1, 0.5);
    field.leap(2, 0.5);
}
let mut change = field.inner().grade(0);
change.add_scaled(&electric_charge, -1.0);
let magnetic_charge = field.outer().grade(3);
println!("after 2000 steps");
println!(
    "  largest component of the field      {:.0}",
    largest(&field)
);
println!(
    "  magnetic charge   below 1e-11: {}",
    largest(&magnetic_charge) < 1e-11
);
println!(
    "  change of charge  below 1e-11: {}",
    largest(&change) < 1e-11
);
```

```text
after 2000 steps
  largest component of the field      4
  magnetic charge   below 1e-11: true
  change of charge  below 1e-11: true
```

What we call magnetic charge is $\nabla\wedge(I\mathbf{B})$, the sum over the six faces of a
cell. In each step, it changes by $-dt\thinspace \nabla\wedge\nabla\wedge\mathbf{E}$, and on our grid
this is zero for *any* field, smooth or not. What remains is the rounding of the computer.
For the same reason, the electric charge $\nabla\cdot\mathbf{E}$ stays what it was at the
start, because $\nabla\cdot\nabla\cdot(I\mathbf{B}) = 0$.

Compare this with a program that stores everything at the points and calculates slopes in
some other way. There, small magnetic charges appear by themselves, they are not removed by
anything, and after a long time they pull on the plasma or the electrons in the simulation.
Whole papers have been written on how to clean them up. With the fields in the right places,
there is nothing to clean.

## What does not

### The largest step

How large may `dt` be? In one step, a value can only influence its neighbors. Light travels
a distance of `dt` in the same time. If it gets further than the neighbors, the program
cannot follow it. One expects a limit, and it is easy to calculate. Take a standing wave,
and let $K^2$ be the number by which $-\nabla\nabla$ multiplies it. After one step, the wave
has the size

$$
\cos(\omega\thinspace dt) = 1 - \tfrac12 K^2\thinspace dt^2
$$

A cosine cannot be smaller than $-1$. If the right side is smaller, there is no swing with
any frequency, and the pattern grows instead. The largest $K^2$ belongs to a checkerboard,
where all neighbors have the opposite sign: 4 for each direction. In $D$ dimensions, this
gives

$$
dt \le \frac{1}{\sqrt{D}}
$$

In space the limit is 0.577. The program tries four steps around it:

```text
largest component after   50 steps   100 steps   200 steps
  dt = 0.50                       5           5           4
  dt = 0.57                       7           6           7
  dt = 0.58                     6e3         8e7        2e16
  dt = 0.60                    2e11        3e23        5e47
```

At 0.57, nothing remarkable happens. At 0.58, only half a percent above the limit, the field
grows by a factor of more than a hundred million within the second hundred steps. This is
not a loss of accuracy but an explosion. If your simulation ever shows a checkerboard that
grows, you know where to look.

### Slow short waves

A wave on the grid is a little too slow. The same formula tells how much. A test with
standing waves gives the speed, which should be 1, for waves along the grid and along the
diagonal:

```rust
/// The speed of a wave on a square grid, with `cells` points per wavelength.
fn speed(cells: usize, diagonal: bool) -> f64 {
    let dt = 0.5;
    let rate = TAU / cells as f64;
    let wave = |_, [i, j]: [usize; 2]| {
        let phase = if diagonal { i + j } else { i };
        (rate * phase as f64).cos()
    };
    let start = GridField::from_fn([cells; 2], [Blade::SCALAR], wave);
    // A standing wave. After one step, it has the size `cos(ω dt)`.
    let mut field = start.clone();
    field.leap(1, dt / 2.0);
    field.leap(0, dt);
    let frequency = (field.dot(&start) / start.dot(&start)).acos() / dt;
    let along = if diagonal { rate * 2f64.sqrt() } else { rate };
    frequency / along
}
```

```text
speed of a wave   along the grid   diagonal
  4 cells long             0.9202     0.9428
  8 cells long             0.9805     0.9868
 16 cells long             0.9952     0.9968
 32 cells long             0.9988     0.9992
 64 cells long             0.9997     0.9998
```

With 8 points per wavelength, the error is 2 percent, and it depends on the direction. With
twice as many points it is four times smaller. This is a truncation error in the sense of
Chapter 3. You can make it as small as you like, if you can pay for the points. Half a
percent does not sound bad. But after 100 wavelengths, the wave is half a wavelength behind,
and where two waves should cancel, they add up. So the usual rule says at least 20 points
for the shortest wave.

## Glass

In glass, the electric field answers more slowly, by the factor $1/n^2$ with the refractive
index $n$. The magnetic field is not affected. (This is the equation of Chapter 6 for
$G = n\mathbf{E} + I\mathbf{B}$, solved for $\mathbf{E}$.) So the program multiplies the
change of $\mathbf{E}$ by a number that depends on the place:

```rust
/// One step of the time 1/2. In glass, the electric field answers more slowly.
fn step(field: &mut Line, softness: &Line) {
    let dt = 0.5;
    field.leap(1, dt);
    let change = field.nabla().grade(0).times(softness);
    field.add_scaled(&change, -dt);
}
```

A flash of light runs along a line of 1200 points. Between two print lines pass 120 units of
time. At the point 600, a thick piece of glass with the index 1.5 begins:

```text
time   highest point   lowest point
   0    1.000 at  300
 120    1.000 at  420
 240    1.000 at  540  -0.010 at  509
 360    0.799 at  640  -0.201 at  539
 480    0.801 at  720  -0.200 at  419
 600    0.800 at  799  -0.200 at  299
reflected by the formula: -0.200
transmitted:              0.800
```

The pulse needs 120 units for 120 points, so its speed is 1. (At the time 240, a small dent
has appeared behind it. The pulse contains some short waves, too, and on the grid they are a
little too slow.) At the glass, it splits into two pulses. One runs to the right with the
speed $80/120 = 1/1.5$ and has the size 0.8. The other runs back, upside down, with the size 0.2.
The last two lines are the formulas of Fresnel for light that arrives at a right angle.
Nobody has told the program these formulas. They follow from the slower answer of the field
in the glass.

## Metal and open ends

*Metal* is simple. Inside of it, there is no electric field, and at its surface there is
none along the surface. So after each step, the program sets the electric field to zero on
all points or edges that belong to metal.

*An open end* is hard. The wave should leave the grid and not come back. But a grid has an
edge, and an edge reflects. We surround the interesting region by a layer that swallows the
wave. After each step, both fields are multiplied by a number a little smaller than 1. If
the loss begins suddenly, the layer itself reflects, so it must begin gently. In the
following program, the function `walls` combines both, metal and loss:

```rust
/// What a step leaves of the field: no electric field in the metal, everything in the
/// channel, and a little less of both fields toward the two ends.
fn walls() -> Plane {
    let [length, _] = SIZE;
    let all = [E, Blade::vector(0), Blade::vector(1)];
    Plane::from_fn(SIZE, all, |blade, [i, j]| {
        let to_end = i.min(length - 1 - i) as f64;
        let depth = (1.0 - to_end / 100.0).max(0.0);
        if blade == E && j == 0 {
            0.0
        } else {
            1.0 - 0.1 * depth * depth
        }
    })
}
```

Professional programs use a more refined absorber, called a perfectly matched layer. The
principle is the same.

## At work: the metal channel

**Engineering.** Radar waves are strong, and a cable would get hot. They are sent through
metal tubes instead, with a rectangular cross section. How wide must such a tube be?

We look at the channel from above. The electric field is perpendicular to the drawing and
does not change in this direction. Then everything happens in the plane of the grid. The
field $\mathbf{E}$ is a single number, and it lives on the points. The magnetic area
contains the direction of $\mathbf{E}$, and what remains of it in the plane is a vector on
the edges. So these waves use the grades 0 and 1, like sound.

An antenna across the channel sends a wave with a fixed frequency. The electric field is
zero at both walls, so the simplest pattern across the channel is half a sine. The frequency
in the table is a multiple of the one whose half wavelength is equal to the width:

```rust
/// The electric field in the channel, driven with one frequency for a long time.
///
/// The frequency is given as a multiple of the one whose half wave fits into the
/// channel. The result is two snapshots, about a quarter of a period apart.
fn run(frequency: f64) -> Snapshots {
    let width = SIZE[1] as f64;
    let rate = frequency * PI / width;
    let antenna = Plane::from_fn(SIZE, [E], |_, [i, j]| {
        if i == 110 {
            (PI * j as f64 / width).sin()
        } else {
            0.0
        }
    });
    let walls = walls();
    let mut field = Plane::zero(SIZE);
    let mut run_until = |steps: Range<u32>| {
        for time in steps.map(|k| f64::from(k) * DT) {
            field.leap(1, DT);
            field.leap(0, DT);
            // Switched on smoothly, so that only one frequency is left in the end.
            let strength = (PI / 2.0 * (time / 4000.0).min(1.0)).sin().powi(2);
            field.add_scaled(&antenna, strength * (rate * time).sin() * DT);
            field = field.times(&walls);
        }
        field.grade(0)
    };
    let quarter = (PI / 2.0 / rate / DT).round() as u32;
    Snapshots {
        first: run_until(0..9000),
        second: run_until(9000..9000 + quarter),
        turn: rate * f64::from(quarter) * DT,
    }
}
```

```text
frequency   after 30 points   60 points   what the formula says
   0.50             0.006       0.000   0.006   0.000
   0.80             0.030       0.001   0.029   0.001
   0.95             0.162       0.026   0.159   0.025
   1.10             0.981       0.984   a wave of the length 70
   1.30             1.001       1.000   a wave of the length 39
   2.00             1.000       1.000   a wave of the length 18
```

![Snapshots of the electric field in the channel. Above, with 1.5 times the limiting frequency, the wave passes. Below, with 0.8 times this frequency, the field dies out behind the antenna on the left.](../images/ch07-channel.svg)

Above the frequency 1, the wave runs through the channel and loses nothing. Below it, the
field falls by the same factor in each piece of the channel, and soon nothing is left. No
energy is absorbed there. All of it is sent back. *A channel narrower than half a wavelength
is closed*, although you could look through it.

The formulas come from Maxwell's equation without a simulation. The half sine across the
channel uses up a part of $\omega^2$. For the width $a$, what remains for the wave along the
channel is

$$
k^2 = \omega^2 - \left(\frac{\pi}{a}\right)^2
$$

If this is positive, the length of the wave is $2\pi/k$. If it is negative, there is no
wave, and the field dies out at the rate $\sqrt{-k^2}$ per meter. The simulation and the
formula agree within a few percent. The rest is due to the 16 points across the channel and
the finite time.

You have a proof of this in your kitchen. The waves in a microwave oven have a length of 12
cm. The holes in the metal sheet of the door are 1 or 2 mm wide. For light, with its
wavelength of half a thousandth of a millimeter, they are wide open, and you can watch your
soup. For the microwaves they are closed.

## At work: two slits

**Physics.** Chapter 6 owes you an experiment. A flat wave hits a metal wall with two narrow
slits, two wavelengths apart. (Each slit is narrower than half a wavelength. But the wall is
only one point thick, and in so short a channel the field has no room to die out.) We
measure the brightness behind the wall, at a distance of 100 points from the middle, in
several directions. First only one slit is open, then only the other, then both:

```text
direction   one slit   the other   both together
       0°       1.00        1.00            4.04
       7°       0.95        1.04            2.18
    14.5°       0.82        0.98            0.02
      22°       0.76        0.99            1.53
      30°       0.52        0.78            2.81
      40°       0.41        0.68            0.97
    48.6°       0.29        0.52            0.04
```

![A wave comes from the left and passes through two slits. Behind them, there are three beams. In the dashed directions it is dark.](../images/ch07-slits.svg)

One slit alone sends light in all directions. So does the other. With both open, it is four
times as bright straight ahead, not twice, and in the direction of $14.5°$ it is *dark*.
Open a second slit, and a bright place becomes dark. In this direction, the way from one
slit is half a wavelength longer than from the other. When one field points up, the other
points down, and the sum is zero. At $30°$, the difference is a whole wavelength, and it is
bright again. In between, the brightness is not the sum of the two single ones, because the
fields are added, and the brightness is the square of the sum.

Remember this experiment. In Chapter 19, electrons will take the place of light.

## What a computer does here

**Computer science.** Each new value depends only on its neighbors. Such a calculation is
called a *stencil*. Weather models, image filters and the game of life are other examples.
It has three properties that are worth knowing.

First, it is *all about memory*. The processor needs only a few additions and
multiplications per value, but it must fetch every value from memory. Our lists for the
single blades are stored one after the other, and each one is read from the beginning to the
end. That is the order that memory is good at.

Second, it can be *divided*. Cut the grid into strips and give each to another processor.
They have to exchange only the values along the cuts. For a strip, the inside grows faster
than its edge, so large simulations can be divided among thousands of machines.

Third, it is *expensive in three dimensions*. If you want twice the resolution, you need
eight times as many points and, because of the limit for `dt`, twice as many steps. That is
sixteen times the work. This simple calculation decides which simulations exist and which do
not.

Our program is written for reading, not for speed. It creates a new field for every step and
could be made several times faster without changing its mathematics.

## Common confusions

**"Magnetic charge stays zero, so the magnetic field is accurate."** It means that one law
is kept. A wave can have the wrong speed and still satisfy this law perfectly. Structure and
accuracy are different virtues, and you need both.

**"A smaller time step makes the simulation better."** Not necessarily. The table with the
speeds was made with `dt = 0.5`. With a very small step, the errors from space and time no
longer compensate for each other, and the waves become slower still. Along a single line,
the largest permitted step, `dt = 1`, gives the exact speed.

**"The wave below the limiting frequency is absorbed by the metal."** Our metal is perfect
and absorbs nothing. The antenna finds that it cannot get rid of its energy, and the energy
goes back into it.

**"In the dark directions, the energy of the light is lost."** It is somewhere else.
Straight ahead it is four times as bright instead of twice.

## Summary

- Maxwell's equation on a grid is a leapfrog: $\mathbf{E}$ on the edges and $I\mathbf{B}$ on
  the faces take turns, each with the newest values of the other.
- Magnetic charge stays zero and electric charge stays what it is, for any field, because
  $\nabla\wedge\nabla\wedge$ and $\nabla\cdot\nabla\cdot$ are exactly zero on the grid.
- The time step must not exceed $1/\sqrt{D}$ in units of the grid. Beyond the limit, a
  checkerboard explodes.
- Short waves are too slow on the grid. The error falls with the square of the distance
  between the points.
- Metal means no electric field, glass means a slower answer, and an open end needs a layer
  that absorbs gently.
- A long channel that is narrower than half a wavelength lets nothing through.
- Fields are added, and brightness is the square of the sum. So light plus light can be
  darkness.

## Exercises

1. Show that in one dimension with `dt = 1`, a pulse moves by exactly one point per step,
   without any change of shape. *Hint:* insert $K^2 = 4\sin^2(k/2)$ into the formula for
   $\cos(\omega\thinspace dt)$.
2. Simulate a glass plate of finite thickness in `ch07_pulse`, and count the pulses that
   come back. For which thickness does a long wave of a fixed length pass without any
   reflection? *Hint:* the pulse at the back is not reversed. Compare with Exercise 5 of
   Chapter 6.
3. A waveguide for radar is 22.86 mm wide. Which is the lowest frequency that it transmits?
   What about the highest one, if only one pattern across the channel is wanted? *Hint:*
   light travels 299.8 mm in a billionth of a second. The second pattern is a full sine.
4. In `ch07_slits`, close the lower slit with a piece of glass that delays the light by half
   a period. What happens to the pattern? *Hint:* where is the difference between the two
   ways a whole wavelength now?
5. Divide the loop over the grid among several threads, with `std::thread::scope` and
   `chunks_mut` from the standard library. Begin with a grid in the plane and a function
   that calculates the change of one grade. How many threads still help? *Hint:* the changes
   can be calculated in parallel, because they only read the old field. Measure for a grid
   that fits into the cache of the processor and for one that does not.
