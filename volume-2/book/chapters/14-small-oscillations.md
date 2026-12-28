# Chapter 14 · Small Oscillations

A bridge in the wind, a carbon dioxide molecule in infrared light, a building in an
earthquake: each is a complicated system near a position of rest, disturbed a little. Near
rest, every smooth potential looks like a parabola, and all these systems obey the same
equations.

Their motion is a superposition of a few simple patterns, the *normal modes*, in which all
parts swing with one frequency. Finding them is a problem of linear algebra. Geometric
algebra plays a supporting role here, and the chapter is in this volume because mechanics is
not complete without it.

**In this chapter you will learn:**

- how to approximate a system near a position of rest;
- what normal modes are, and why they are independent of each other;
- how to find them by turning in coordinate planes;
- how energy wanders between coupled systems;
- how to compute the frequencies with which a molecule vibrates.

## Near a position of rest

A system with the coordinates $q_1, \ldots, q_n$ is at rest where the potential energy $V$
has no slope. We count the coordinates from there. The first terms of the series of $V$ that
matter are the quadratic ones:

$$
V \approx \tfrac12\sum_{i,j} K_{ij}\thinspace q_i\thinspace q_j, \qquad K_{ij} = \frac{\partial^2V}{\partial q_i\thinspace \partial q_j}
$$

The numbers $K _{ij}$ form a symmetric matrix, the **stiffness**. The diagonal says how
strongly each coordinate is pulled back to its place, and the other entries say how the
coordinates are coupled. If the kinetic energy is $\frac12\sum m_i\dot q_i^2$, the
Euler–Lagrange equation gives

$$
m_i\thinspace \ddot q_i = -\sum_j K_{ij}\thinspace q_j
$$

This is a system of linear equations. The approximation is good for small deviations, and it
says nothing about large ones.

## Modes

We look for a motion in which all coordinates swing in step, with the same frequency:

$$
q_i(t) = u_i\cos\omega t
$$

Inserted into the equation, the cosine cancels, and a condition for the numbers $u_i$ is
left: $\sum K _{ij}u_j = \omega^2m_iu_i$. If all masses were equal, this would say that the
stiffness, as a linear map, stretches the direction $u$ by the factor $m\omega^2$. This is
the question of the principal axes from Volume 1, Chapter 15.

Different masses are no obstacle. We measure each coordinate in its own unit,
$x_i = \sqrt{m_i}\thinspace q_i$. Then the kinetic energy is $\frac12\sum\dot x_i^2$, half of the
squared length of a velocity in a space with $n$ dimensions, and the stiffness becomes

$$
S_{ij} = \frac{K_{ij}}{\sqrt{m_i\thinspace m_j}}
$$

A symmetric map has $n$ perpendicular axes on which it only stretches. Each axis is a **mode**,
and the factor of the stretch is $\omega^2$. In these directions the system falls apart into
$n$ oscillators that know nothing of each other. *Every* small motion of the system is a sum
of modes, each with its own amplitude and phase.

The geometry is the whole point here. The state of a molecule with a hundred atoms is one
vector in a space with 300 dimensions. The potential is a parabolic valley in this space.
Rotate the axes until they coincide with the axes of the valley, and the problem is solved.

## Finding modes by turning

How does one find the axes? In Volume 1, Chapter 15 we used the method that Jacobi published
in 1846. An entry $S _{pq}$ couples the coordinates $p$ and $q$. We rotate the axes in the
plane of these two coordinates, by the angle that makes the entry zero. This disturbs other
entries, but altogether the couplings get smaller. Do this for all pairs, again and again,
until nothing is left:

```rust
/// Turns the matrix by a rotation in the plane of the coordinates `p` and `q`, so that
/// the entry that couples them disappears. `axes` collects all rotations.
fn uncouple<const N: usize>(
    matrix: &mut [[f64; N]; N],
    axes: &mut [[f64; N]; N],
    p: usize,
    q: usize,
) {
    let angle = 0.5 * (2.0 * matrix[p][q]).atan2(matrix[p][p] - matrix[q][q]);
    let (sin, cos) = angle.sin_cos();
    let turn = |a: f64, b: f64| (cos * a + sin * b, cos * b - sin * a);
    for row in matrix.iter_mut() {
        (row[p], row[q]) = turn(row[p], row[q]);
    }
    for rows in [matrix, axes] {
        for i in 0..N {
            (rows[p][i], rows[q][i]) = turn(rows[p][i], rows[q][i]);
        }
    }
}

/// The directions in which a symmetric matrix is only a stretch, and the factors, with
/// the smallest first: Jacobi's method.
pub fn principal_directions<const N: usize>(
    mut matrix: [[f64; N]; N],
) -> [(f64, [f64; N]); N] {
    let mut axes = array::from_fn(|i| array::from_fn(|j| f64::from(u8::from(i == j))));
    // Each sweep squares the size of the rest, once it is small.
    for _ in 0..30 {
        for p in 0..N {
            for q in p + 1..N {
                uncouple(&mut matrix, &mut axes, p, q);
            }
        }
    }
    let mut found = array::from_fn(|i| (matrix[i][i], axes[i]));
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}
```

Each step is a rotation in one coordinate plane of a space with many dimensions. With
rotors, we would write $R = R_kR _{k-1}\cdots R_1$, and the product of all of them would
carry the coordinate axes to the modes. This is a good picture. But for a program, it would
be a bad idea. The algebra of a space with $n$ dimensions has $2^n$ components, and the
rotation of a hundred atoms does not fit into any computer in this form. The matrix has
$n^2$ entries.

The function for a mechanical system takes the potential as a function of the coordinates
and leaves the second derivatives to nested dual numbers:

```rust
/// A pattern of motion in which all coordinates swing with the same frequency.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode<const N: usize> {
    /// The square of the frequency in radians per unit of time. Negative if the system
    /// falls away from the position instead of swinging around it.
    pub square: f64,
    /// How far each coordinate swings, up to a common factor.
    pub shape: [f64; N],
}

/// The modes of a system at a position of rest, with the slowest first.
pub fn modes<const N: usize>(
    masses: [f64; N],
    potential: impl Fn([Dual<Dual>; N]) -> Dual<Dual>,
    rest: [f64; N],
) -> [Mode<N>; N] {
    let stiffness = second_partials(potential, rest);
    let root = masses.map(f64::sqrt);
    let scaled = |i: usize, j: usize| stiffness[i][j] / (root[i] * root[j]);
    let matrix = array::from_fn(|i| array::from_fn(|j| scaled(i, j)));
    principal_directions(matrix).map(|(square, direction)| Mode {
        square,
        shape: array::from_fn(|i| direction[i] / root[i]),
    })
}
```

If a `square` is *negative*, the position is no position of rest that lasts. The solution is
then an exponential instead of a cosine, and the system falls away from it, like a pencil on
its tip.

## Two pendulums and a spring

Two equal pendulums hang side by side, joined by a weak spring:

```rust
/// The potential energy for small angles, divided by the square of the length: two rods
/// of 1 m with weights of 1 kg, and a spring between the weights.
fn potential<T: Real>([a, b]: [T; 2]) -> T {
    let gravity = T::from(9.81);
    let spring = T::from(1.0);
    let heights = (T::ONE - a.cos()) + (T::ONE - b.cos());
    let stretch = b.sin() - a.sin();
    gravity * heights + spring * stretch * stretch / T::from(2.0)
}
```

There are two modes, and one can guess them. Either both swing together, and the spring is
never stretched. Or they swing against each other, and the spring helps to pull them back,
so that the frequency is a little higher:

```text
ω² = 9.81, period 2.006 s: together
ω² = 11.81, period 1.828 s: against each other
```

Now pull only the first pendulum aside, and let go. This start is neither of the two modes.
It is half the sum of both. In the beginning, the two modes add up for the first pendulum
and cancel for the second. But their frequencies differ, and after some time it is the other
way round. The first pendulum stands still, and the second one swings:

![The first pendulum passes its swing to the second one and gets it back, again and again.](../images/ch14-beats.svg)

```text
time    first    second   (largest angle within one swing)
   0    5.00°    1.11°
   5    3.21°    4.06°
  10    0.91°    5.00°
  15    3.93°    3.37°
  20    4.99°    0.71°
  25    3.58°    3.80°
time for one exchange: 10.3 s
```

Such **beats** occur wherever two systems with nearly equal frequencies are weakly coupled:
in two strings of a piano, in two electric circuits, in two molecules that exchange energy.
The weaker the coupling, the longer an exchange takes. But it is always complete, if the two
systems are equal.

## Motions with the frequency zero

A free molecule can move through space without any force that pulls it back. It can turn as
well. Neither changes the potential energy, so these motions belong to $\omega^2 = 0$.

For a body in space, there are six of them: three translations and three rotations. In the
language of Chapter 8, they are the six components of a screw. A molecule whose atoms lie on
a line has only five, since turning around the line moves nothing. All others are
vibrations. A molecule with $N$ atoms has $3N$ coordinates, and therefore $3N - 6$
vibrations, or $3N - 5$ if it is straight.

For a program, this is a welcome test. Count the zeros. If one of them is missing, the
potential depends on the position in space or on the direction, and there is a mistake in
it.

## At work: molecules in infrared light

Molecules vibrate, and light of the same frequency can make them vibrate more. That is how
greenhouse gases absorb the infrared light of the Earth. The frequencies are measured with
high precision, in the unit of *waves per centimeter*: how many wavelengths of the light fit
into a centimeter.

**Carbon dioxide** is straight, O–C–O. We consider only motions along the line, three
coordinates. The model consists of two equal springs:

```rust
/// Three atoms on a line, joined by two equal springs.
fn dioxide<T: Real>(stiffness: f64, [a, b, c]: [T; 3]) -> T {
    let spring = |distance: T| {
        let stretch = distance - T::from(1.16);
        T::from(0.5 * stiffness) * stretch * stretch
    };
    spring(b - a) + spring(c - b)
}
```

The stiffness is unknown. One measured frequency is needed to find it, and then the other
one is a prediction:

```rust
let rest = [-1.16, 0.0, 1.16];
let masses = [OXYGEN, CARBON, OXYGEN];
// The slower vibration fixes the stiffness: 1333 waves per centimeter.
let soft = modes(masses, |x: [Dual<Dual>; 3]| dioxide(1.0, x), rest);
let stiffness = (1333.0 / wave_number(soft[1].square)).powi(2);
println!("carbon dioxide, stiffness {stiffness:.0} N/m");
for mode in modes(masses, |x| dioxide(stiffness, x), rest) {
    println!("{:6.0}   {}", wave_number(mode.square), pattern(mode));
}
```

```text
carbon dioxide, stiffness 1675 N/m
     0   moves or turns as a whole
  1333    1.00  0.00 -1.00
  2552   -0.38  1.00 -0.38
```

The first line is the translation. In the second line, both oxygen atoms move outward while
the carbon atom stands still. This is the frequency that we put in. In the third line, the
carbon atom moves against both oxygen atoms. The prediction is 2552, and the measured value
is 2349, so the model is 9% off. (The measured values here are from the tables of
Shimanouchi, 1972.)

Infrared light does not excite the vibration in the second line, because the charges move
symmetrically. Its frequency is measured with scattered light. Carbon dioxide absorbs with
the third pattern, and with a bending that our model on a line leaves out.

For two springs this is not bad, and still it is an error that no better calculation will
remove, because it lies in the model. When one bond gets longer, the electrons rearrange,
and the other bond becomes a little stiffer or softer. The two springs know of each other. A
third term in the potential, proportional to the product of both stretches, repairs it.

**Water** is bent, with an angle of 104.5 degrees. We describe the three atoms in their
plane by six coordinates. There are two equal springs for the bonds, and one more for the
angle:

```rust
/// Three atoms in a plane: springs for the two bonds, and one for the angle between
/// them.
///
/// The coordinates are those of the oxygen atom and of both hydrogen atoms.
fn water<T: Real>([bond, bend]: [f64; 2], x: [T; 6]) -> T {
    let [ox, oy, ax, ay, bx, by] = x;
    let half = T::from(0.5);
    let (a, b) = ([ax - ox, ay - oy], [bx - ox, by - oy]);
    let dot = |a: [T; 2], b: [T; 2]| a[0] * b[0] + a[1] * b[1];
    let [r, s] = [a, b].map(|v| dot(v, v).sqrt());
    let stretches = [r, s].map(|r| r - T::from(LENGTH));
    // Near rest, the cosine changes by the sine times the change of the angle.
    let angle = (dot(a, b) / (r * s) - T::from(ANGLE.cos())) / T::from(ANGLE.sin());
    let bonds = dot(stretches, stretches) * half * T::from(bond);
    bonds + angle * angle * half * T::from(bend * LENGTH * LENGTH)
}

const LENGTH: f64 = 0.9572;
/// 104.5 degrees.
const ANGLE: f64 = 104.5 * std::f64::consts::PI / 180.0;
```

With 776 and 69 newtons per meter, two values from the textbooks of spectroscopy, the
program finds:

```text
water
     0   moves or turns as a whole
     0   moves or turns as a whole
     0   moves or turns as a whole
  1580    0.00  0.13  0.89 -1.00 -0.89 -1.00
  3700    0.00 -0.10  1.00  0.79 -1.00  0.79
  3754   -0.13  0.00  1.00  0.77  1.00 -0.77
```

Three zeros, as expected in a plane: two translations and one rotation. (Rounding leaves no
exact zeros, and any mixture of the three is as good as any other. So the program does not
print their shapes.) And three vibrations. The measured frequencies are 1595, 3657 and 3756.
Two numbers in the model reproduce three measured ones up to about one percent.

![The three vibrations of the water molecule: bending, symmetric stretching and asymmetric stretching.](../images/ch14-water.svg)

The arrows in the figure are the numbers of the table, with those of the oxygen atom
enlarged. In the first pattern, the angle opens and closes. In the second one, both bonds
stretch at the same time, and in the third one, they take turns.

**For computer science:** the same few lines are behind the design of buildings that must
survive earthquakes, behind the vibrations of phone cases, and behind *principal component
analysis*, where the symmetric matrix describes the scatter of data. There the "stiffest"
directions are the ones in which the data vary most. For large matrices, one does not use
Jacobi's method. It needs on the order of $n^3$ operations per sweep, and there are faster
ways. For small ones it is hard to beat, because it is short and very accurate.

## Common confusions

**"In a mode, all parts have the same amplitude."** They have the same *frequency*. The
amplitudes are given by the shape, and some parts may stand still.

**"A system swings with one of its frequencies."** Only if it is started in one of its
modes. In general it swings with all of them at once, and the motion need not even be
periodic.

**"Beats need two different pendulums."** The two pendulums are the same. The two *modes*
have different frequencies.

**"Small oscillations are only an approximation, so the frequencies are wrong."** They
become exact when the amplitude goes to zero. For real amplitudes, the frequency changes a
little. Musicians know this: a plucked string is slightly sharp at first.

## Summary

- Near rest, a system is described by its masses and by the stiffness, the second
  derivatives of the potential energy.
- In coordinates that are scaled with the roots of the masses, the modes are the
  perpendicular axes of a symmetric map, and the factors are $\omega^2$.
- Jacobi's method finds them by rotations in coordinate planes.
- Two modes with nearly equal frequencies give beats.
- Motions of the system as a whole have the frequency zero. Counting them tests a model.

## Exercises

1. Derive the two frequencies of the coupled pendulums by hand.
   *Hint:* for small angles $K = \begin{pmatrix} g + k & -k \cr  -k & g + k \end{pmatrix}$,
   with length and mass 1. Try $(1, 1)$ and $(1, -1)$.

2. For the model of carbon dioxide, show that $\omega_1^2 = k/m$ and
   $\omega_2^2 = \frac km\left(1 + \frac{2m}{M}\right)$ with the masses $m$ of oxygen and
   $M$ of carbon.
   *Hint:* use the shapes from the program. The center of mass must stand still.

3. How does the time for one exchange of energy between the pendulums change if the spring
   is four times as weak?
   *Hint:* $\pi$ divided by the difference of the frequencies.

4. Replace hydrogen by deuterium, with the mass 2.014, in the water molecule. Which
   frequencies do you predict? The measured ones are 1178, 2671 and 2788.
   *Hint:* the stiffnesses belong to the electrons and do not change.

5. Find the modes of the double pendulum of Chapter 9 near its lowest position. The kinetic
   energy is not of the form $\frac12\sum m_i\dot q_i^2$. What helps?
   *Hint:* use the positions of the lower ends as coordinates. For small angles, $x_1 = a$
   and $x_2 = a + b$.

6. Use `principal_directions` on the matrix of a book's spread of mass (Chapter 7). Compare
   with `Inertia::of_points`.
   *Hint:* eight points at the corners are enough for a first try.
