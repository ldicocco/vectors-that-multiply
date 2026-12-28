# Chapter 16 · Lagrangians for Fields

Hang a hundred small masses on a row of springs. Volume 2 tells you what to do: write
kinetic minus potential energy, one term per mass and per spring, and ask for the motion
that makes the action stationary. Now use a thousand masses, a million. The index that
counts them becomes a position, the sum becomes an integral, and what was a list of
coordinates is a field. Nothing else changes.

That is the content of this chapter, and the rest is harvest. Maxwell's equation and Dirac's
equation each follow from one line. A program will test the principle, as in Volume 2: near
a solution, the action hardly notices a disturbance.

**In this chapter you will learn:**

- how the Lagrangian of a chain becomes a Lagrangian density;
- the Euler–Lagrange equation for a field, and where the boundary terms go;
- Maxwell's equation from a density with two terms;
- the density behind the Dirac equation, and where the current comes from;
- how a program can test that a field makes an action stationary;
- why many simulations start from the action and not from the equation.

## From beads to a string

Take $n$ beads with the mass $m$, connected by springs with the strength $k$. The bead
number $j$ is lifted by $u_j$. Its neighbors pull it back if it is higher than they are. The
Lagrangian is

$$
L = \sum_j \left(\tfrac12 m\thinspace \dot{u}_j^2 - \tfrac12 k\thinspace (u_{j+1} - u_j)^2\right)
$$

![Five beads, seventeen beads, and a string.](../images/ch16-chain.svg)

Now put more and more beads on the same length, and make them lighter, so that the total
mass stays the same. The springs become shorter and therefore stiffer. If $a$ is the
distance of two beads, $m/a$ and $k\thinspace a$ stay constant, and we choose units in which both are 1.
The difference $u _{j+1} - u_j$ is about $a\thinspace \partial u/\partial x$, and a sum over beads
with the distance $a$ becomes an integral:

$$
L = \int \mathcal{L}\thinspace dx, \qquad
\mathcal{L} = \tfrac12\left(\frac{\partial u}{\partial t}\right)^2 - \tfrac12\left(\frac{\partial u}{\partial x}\right)^2
$$

$\mathcal{L}$ is the **Lagrangian density**. How many beads make a string? The frequencies
of the tones tell it. For a chain they can be calculated with the methods of Volume 2,
Chapter 14:

```rust
/// The frequency of a tone of a chain of beads, with the length, the mass and the
/// tension 1. The lowest tone has the number 1.
fn tone(beads: u32, number: u32) -> f64 {
    let springs = f64::from(beads + 1);
    2.0 * springs * (PI * f64::from(number) / (2.0 * springs)).sin()
}
```

```text
tone    9 beads   99 beads  999 beads    string
   1     3.1287     3.1415     3.1416    3.1416
   2     6.1803     6.2822     6.2832    6.2832
   3     9.0798     9.4213     9.4247    9.4248
   9    19.7538    28.1802    28.2734   28.2743
```

For the lowest tone, nine beads are nearly a string. But the ninth tone of nine beads is far
off, because its waves are as short as the distance of the beads. This is the error that we
met in Chapter 7, where light of short wavelengths was too slow on the grid. A grid *is* a
chain of beads. And matter is one too. The sound in a crystal is slower at very high
frequencies, for the same reason.

## Space and time in one number

The action is the integral of $L$ over time, so it is an integral over time and space:

$$
S = \int \mathcal{L}\enspace dt\thinspace dx
$$

Two things have changed compared with mechanics. First, $x$ is not a coordinate of the
system any more. It is a label, as $j$ was. The coordinates are the values $u$, one for each
place. Second, time and place now stand side by side. In Chapter 8 we learned to be
suspicious if they do. Write the density with the derivative of spacetime:

$$
\mathcal{L} = \tfrac12(\nabla u)^2
$$

since $\gamma_0^2 = 1$ and $\gamma_1^2 = -1$. The minus sign between kinetic and potential
energy, which looked like a strange rule in Volume 2, is the minus sign of spacetime. All
observers agree on this number, and also on the size of a piece of spacetime. So they agree
on the action, and therefore on the equation that follows from it.

This turns into a tool. If you look for the law of a new field, you do not have to guess an
equation. You write down numbers that all observers share and that contain at most first
derivatives. There are not many.

## Varying a field

When is $S$ stationary? As in Volume 2, Chapter 9, we disturb the field by something small,
$u + \varepsilon h$, where $h$ is zero at the boundary of the region: at the ends of the
string, at the beginning and at the end. The action must not change in first order.

![A motion of a string is a surface over place and time. A disturbance is a bump on it.](../images/ch16-sheet.svg)

In first order, the density changes by $h\thinspace \frac{\partial\mathcal{L}}{\partial u}$ and by
$(\nabla h)\cdot\frac{\partial\mathcal{L}}{\partial(\nabla u)}$. The last expression is a
derivative by a vector, from Volume 2, Chapter 10. We want to have $h$ and not $\nabla h$,
so we use the product rule:

$$
(\nabla h)\cdot\Pi = \nabla\cdot(h\thinspace \Pi) - h\thinspace \nabla\cdot\Pi,
\qquad \Pi = \frac{\partial\mathcal{L}}{\partial(\nabla u)}
$$

By the fundamental theorem of Chapter 2, the integral of $\nabla\cdot(h\Pi)$ is an integral
over the boundary, where $h$ is zero. What is left has the factor $h$ everywhere. Since $h$
is arbitrary, the rest must vanish at each event:

$$
\nabla\cdot\frac{\partial\mathcal{L}}{\partial(\nabla u)} = \frac{\partial\mathcal{L}}{\partial u}
$$

This is the *Euler–Lagrange equation* of a field. In mechanics there was $\frac{d}{dt}$ on
the left, and a momentum $\partial L/\partial\dot u$. Now there is $\nabla\cdot$, and the
momentum has become a vector of spacetime with one part for each direction. For the string,
$\Pi = \nabla u$, and the equation is $\nabla^2 u = 0$: the wave equation. Add
$-\frac12 m^2u^2$ to the density, and it becomes $\nabla^2 u = -m^2 u$, the Klein–Gordon
equation of Chapter 15. In the picture of the beads, each of them has an additional spring
to the ground.

## Testing the principle

Is a computed motion stationary? A program can find out. The action of a string is a sum
over beads and time steps, and one can read the two sums from the formula:

```rust
/// The heights of all beads at all times. The first index counts the time.
type Motion = Vec<Vec<f64>>;

/// Kinetic minus potential energy, summed over all beads, all springs and all steps.
fn action(u: &Motion) -> f64 {
    let kinetic = |rows: &[Vec<f64>]| {
        let speeds = rows[0].iter().zip(&rows[1]).map(|(a, b)| (b - a) / DT);
        speeds.map(|v| v * v / 2.0).sum::<f64>()
    };
    let potential = |row: &Vec<f64>| {
        let slopes = row.windows(2).map(|ends| (ends[1] - ends[0]) / DX);
        slopes.map(|s| s * s / 2.0).sum::<f64>()
    };
    let kinetic: f64 = u.windows(2).map(kinetic).sum();
    let potential: f64 = u.iter().map(potential).sum();
    (kinetic - potential) * DX * DT
}
```

The motion is that of a string that is plucked at three tenths of its length:

```rust
/// The motion of a plucked string. `speed` is the speed of the waves, which should be
/// 1.
fn plucked(speed: f64) -> Motion {
    let place = |k: usize| k as f64 * DX;
    let start: Vec<f64> = (0..=SPRINGS)
        .map(place)
        .map(|x| (x / 0.3).min((1.0 - x) / 0.7) * 0.1)
        .collect();
    let ratio = (speed * DT / DX).powi(2);
    let mut rows = vec![start.clone(), start];
    for _ in 1..SPRINGS * 2 {
        let [before, now] = [&rows[rows.len() - 2], &rows[rows.len() - 1]];
        let mut next = now.clone();
        for k in 1..SPRINGS {
            let bend = now[k - 1] - 2.0 * now[k] + now[k + 1];
            next[k] = 2.0 * now[k] - before[k] + ratio * bend;
        }
        rows.push(next);
    }
    rows
}
```

Now we add disturbances with different sizes and shapes, and print how much the action
changes. To make it easier to read, the change is divided by the square of the size. If the
motion is stationary, the first order is missing, and the column must be constant:

```rust
let (right, wrong) = (plucked(1.0), plucked(0.9));
println!("\nchange of the action, divided by the square of the disturbance");
println!("size    speed 1, 3 arcs   speed 1, 1 arc   speed 0.9, 1 arc");
for size in [0.1, 0.01, 0.001] {
    let change = |u: &Motion, arcs| {
        (action(&disturb(u, size, arcs)) - action(u)) / (size * size)
    };
    let a = change(&right, [2.0, 3.0]);
    let b = change(&right, [2.0, 1.0]);
    let c = change(&wrong, [2.0, 1.0]);
    println!("{size:5}   {a:15.3}   {b:14.3}   {c:16.3}");
}
```

```text
change of the action, divided by the square of the disturbance
size    speed 1, 3 arcs   speed 1, 1 arc   speed 0.9, 1 arc
  0.1            -6.161            3.701              3.416
 0.01            -6.161            3.701              0.854
0.001            -6.161            3.701            -24.765
```

The first two columns are constant to all digits. The third belongs to a string whose waves
are 10 percent too slow. For a small disturbance, its quotient grows without limit. This
motion is not stationary, and the action finds out without knowing the wave equation.

Look at the signs, too. A disturbance with three arcs along the string *lowers* the action,
and one with a single arc raises it. The motion is no minimum and no maximum. It is a
saddle. For a field this is always so, since a bump with short waves costs potential energy,
and a quick one brings kinetic energy. "Least action" would be wrong here from the first
moment.

There is a detail in the first program that is easy to miss. The columns are constant even
though the string has only 100 beads. Why is there no error of the grid? If you set the
derivative of the *sum* by a single value $u$ to zero, you get exactly the rule by which the
program moves the string, with `bend` and `ratio`. The stepping rule of Chapter 7 is the
Euler–Lagrange equation of a discrete action. We come back to this at the end.

## The electromagnetic field

Which numbers can we form from the electromagnetic field? By Chapter 11, there are two that
all observers share, and both are in $F^2$: the number
$\langle F^2\rangle = \mathbf{E}^2 - \mathbf{B}^2$, and the volume part with
$\mathbf{E}\cdot\mathbf{B}$, which changes its sign in a mirror. We take the first. The
coordinates of the field are the values of the potential $A$, since $F = \nabla\wedge A$
contains its derivatives, as $\dot u$ contains the derivative of $u$. And a charge should
feel the potential. The simplest number for this is $A\cdot J$:

$$
\mathcal{L} = \tfrac12\langle F^2\rangle - A\cdot J, \qquad F = \nabla\wedge A
$$

Vary it. For $A + \varepsilon h$, the field changes by $\varepsilon\nabla\wedge h$, and the
first order of the density is

$$
\langle(\nabla\wedge h)F\rangle - h\cdot J
$$

The first term can be written as $\langle(\nabla h)F\rangle$, because the rest of $\nabla h$
is a number and gives nothing with an area. Now the product rule again. Up to a boundary
term, the derivative moves from $h$ to $F$ and changes the sign. With attention to the order
of the factors (Exercise 3), the term becomes $h\cdot(\nabla\cdot F)$. The density is
stationary for all $h$ if

$$
\nabla\cdot F = J
$$

This is one half of Maxwell's equation, with charges and currents. And the other half? We
did not have to demand it. $\nabla\wedge F = \nabla\wedge\nabla\wedge A = 0$ holds for every
potential, before anything is varied. The two halves of $\nabla F = J$ have different
origins. One says how the field moves, and the other that it has a potential. The compact
form is beautiful, and it hides this.

The second program tests it, with the exact derivatives of `calculus` and with potentials
instead of a simulation. The density is a direct translation:

```rust
/// The density `½⟨F²⟩ - A·J` at an event.
fn density(
    potential: impl Fn(Moving) -> Moving,
    current: Spacetime,
    at: Spacetime,
) -> f64 {
    let field = vector_derivative(&potential, at).grade(2);
    let a = value_at(&potential, at);
    (field * field).scalar() / 2.0 - (a * current).scalar()
}
```

The region is a box in spacetime, one second long. We test two potentials. One is light, and
the other the field of sheets in which a current flows up and down:

```rust
/// Light that moves along `e3` and swings along `e1`.
fn light(x: Moving) -> Moving {
    let phase = (coordinate(x, 0) - coordinate(x, 3)) * TAU.into();
    constant(Spacetime::basis(1)) * phase.cos()
}

/// The field of sheets of current that flow up and down along `e2`.
fn sheets(x: Moving) -> Moving {
    constant(Spacetime::basis(2)) * (coordinate(x, 1) * TAU.into()).cos()
}
```

```text
change of the action, divided by the square of the disturbance
size      light     sheets   current 10% off    gauge
  0.1     -0.148     -0.148             1.085    0.000
 0.01     -0.148     -0.148            12.189    0.000
0.001     -0.148     -0.148           123.222    0.000
```

Again the columns with solutions are constant. If the current is 10 percent smaller than the
one that belongs to the field, the change is of first order. The last column is a special
disturbance, the gradient of a function. It does not change the action at all, not even in
second order. We know it from Chapter 4: it is the freedom to choose the potential. The
field does not notice it, and $A\cdot J$ does not either, provided that the current is
conserved. This is a hint. A freedom that leaves an action unchanged is a symmetry, and the
next chapter asks what follows from it.

### Particles and fields together

In Chapter 12, a charged particle had the action $-\int(m + qA\cdot v)\thinspace d\tau$. The second
part is the same as $-\int A\cdot J$, for a current that is concentrated on one worldline.
So there is *one* action for everything:

$$
S = -\int m\thinspace d\tau \enspace -\enspace  q\int A\cdot v\thinspace d\tau \enspace +\enspace  \int\tfrac12\langle F^2\rangle\thinspace d^4x
$$

Vary the worldline, and the particle feels the Lorentz force. Vary the potential, and the
field gets its source. The term in the middle works in both directions. That a charge which
is pushed by a field also produces a field is not an additional law. It is the same term,
seen from the other side.

## The electron

For the electron, the coordinates are the eight numbers in $\psi$. The density should have
one derivative, since the equation has one, and it must be a number for all observers:

$$
\mathcal{L} = \langle\thinspace \nabla\psi\thinspace I\gamma_3\thinspace \widetilde\psi - eA\thinspace \psi\gamma_0\widetilde\psi - m\thinspace \psi\widetilde\psi\thinspace \rangle
$$

Each term is a sandwich of $\psi$. Vary $\psi$. In mechanics, the derivative of
$\frac12 x^2$ is $x$, and the two factors contribute equally. Here also, $\widetilde\psi$
and $\psi$ contribute equally, up to a boundary term. So we may vary only the
$\widetilde\psi$ on the right and take everything twice. This gives

$$
\nabla\psi\thinspace I\gamma_3 - eA\thinspace \psi\gamma_0 - m\psi = 0
$$

Multiply by $\gamma_0$ from the right. With $I\gamma_3\gamma_0 = I\sigma_3$, this is the
equation of Chapter 15. (The factors on the right look different in the density because each
term there must contain a number, and a number needs an even element.)

Two remarks. If $\psi$ solves the equation, the bracket is $\psi$'s equation times
$\widetilde\psi$, and so the density is *zero* for every solution. The action of a real
electron is zero. This is not a contradiction. Only the neighbors matter for a stationary
point, not the value.

And now add the density $\frac12\langle F^2\rangle$ of the field, and vary $A$. In the
density of the electron, $A$ appears once, multiplied by $e\psi\gamma_0\widetilde\psi$. This
takes the place of $J$:

$$
\nabla\cdot F = e\thinspace \psi\gamma_0\widetilde\psi
$$

The flow of the probability, times the charge, is the current that produces the field. We
did not put this in. Whoever writes that the electron feels a potential has already said
that it is a source.

This is as far as we go. The two densities together are the starting point of *quantum
electrodynamics*, which in addition treats both fields as quantum objects. Its predictions
agree with experiments to more than ten digits.

## At work: discretize the action

An engineer calculates the vibrations of a bridge, a loudspeaker or a turbine blade. There
are two ways to bring such a problem onto a computer. The first starts with the differential
equation and replaces the derivatives by differences. The second starts with the *action*,
replaces the integral by a sum over small pieces, and lets the principle do the rest, as we
have just seen with the string.

The second way is behind most programs for structures. In the *method of finite elements*,
one divides the body into small pieces with simple shapes, writes down the energy of each
piece, and adds them. Pieces of different sizes, corners, a beam that is fixed to a plate:
none of this requires an idea how to write a second derivative at such a place. One only has
to add energies.

There is a deeper advantage. As Volume 2, Chapter 17 showed, a method that comes from an
action inherits its structure. It preserves the area in phase space, its energy does not
drift, and for each symmetry of the sum there is a conserved number. The leapfrog scheme for
light in Chapter 7 is of this kind. If you write $\frac12(\mathbf{E}^2 - \mathbf{B}^2)$ as a
sum over the places of the grid and vary the potential on the edges, you get the scheme of
Yee.

Particle physicists do the same with the strong force. They divide spacetime into a lattice,
write the action of quarks and their field as a sum, and calculate the mass of the proton on
some of the largest computers. Their field lives on the edges of the lattice, as rotors in a
space of colors. Chapter 19 explains why it has to be the edges.

## Common confusions

**"In a field theory, x is a coordinate that depends on time."** No, $x$ and $t$ are both
labels of events. What depends on them, and what is varied, is the field.

**"The Lagrangian density is unique."** One can add $\nabla\cdot K$ with any vector field
$K$ that depends on the fields. Its integral is a boundary term, and the equations remain
the same. This freedom will matter in the next chapter.

**"The action is a trick to derive known equations."** For known equations, it does look
like that. Its power shows if the equations are not known. Symmetries can be read off,
several fields can be combined by adding terms, and a consistent interaction follows from
one term instead of two.

**"Since the action is zero for solutions, the density of the electron is useless."** It is
zero for solutions and not for their neighbors. The function $x^2$ is zero at its minimum,
too.

## Summary

- The Lagrangian of a chain of beads becomes an integral over a density. The value of the
  field at each place is a coordinate, and $x$ is a label.
- $\mathcal{L} = \frac12(\nabla u)^2$ is the density of a string. The minus sign between
  kinetic and potential energy is that of spacetime.
- A field is stationary if
  $\nabla\cdot\frac{\partial\mathcal{L}}{\partial(\nabla u)} = \frac{\partial\mathcal{L}}{\partial u}$.
  The boundary terms vanish with the disturbance.
- $\frac12\langle F^2\rangle - A\cdot J$ gives $\nabla\cdot F = J$. The other half of
  Maxwell's equation holds because $F$ has a potential.
- The density of the electron gives Dirac's equation, and its variation by $A$ gives the
  current.
- A simulation that starts from a discrete action inherits its structure.

## Exercises

1. Find the equation of motion for $\mathcal{L} = \frac12(\nabla u)^2 + \cos u$. Which
   mechanical system is it, if you think of beads? *Hint:* the derivative of $\cos u$ is
   $-\sin u$. A pendulum has the potential energy $-\cos u$. Chapter 18 will simulate it.

2. Show that the derivative of the discrete action by one value $u$ gives the step in
   `plucked`. *Hint:* the value appears in two speeds and in two slopes.

3. Fill the gap in the derivation of $\nabla\cdot F = J$. *Hint:* the number
   $\langle(\nabla h)F\rangle$ is $\langle(\partial _\mu h)F\gamma^\mu\rangle$, because
   factors may be moved around in a circle. Then use that the vector part of
   $(\partial _\mu F)\gamma^\mu$ is $-\nabla\cdot F$.

4. Add the term $\frac12\mu^2A^2$ to the density of the electromagnetic field. What is the
   equation now, and which potential does a charge at rest have? What happens to the last
   column of the table? *Hint:* a photon with a mass. For a static potential,
   $\vec\nabla^2\phi = \mu^2\phi$ outside of the charge, and $e^{-\mu r}/r$ is a solution.

5. In `ch16_string`, start with a field that is random in space and time instead of a
   motion. Use the method of Volume 2, Chapter 9 to walk to a point where the action is
   stationary. *Hint:* walking downhill does not work at a saddle. Use Newton's method, or
   solve the linear equations directly for a string with ten beads and ten steps.

6. A field without any derivative in its density, $\mathcal{L} = \frac12u^2 - uf$ with a
   given $f$, has an "equation of motion", too. What does it say? Where in this chapter did
   a component of a field behave like this? *Hint:* the density of the electromagnetic field
   contains no $\partial_t\phi$.
