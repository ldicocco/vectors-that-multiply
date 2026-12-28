# Chapter 18 · Hamiltonian Fields

In 1834 John Scott Russell followed a single hump of water on horseback along a canal near
Edinburgh. It moved for more than a mile and hardly spread or faded. To see such a wave on a
computer, one needs a simulation that does not spread or fade things by itself, and Volume 2
has taught what that takes: an integrator that respects the area in phase space.

A field has a phase space too. It has one plane for every point of the grid. That sounds
frightening, a space with thousands of dimensions, but almost nothing has to be learned for
it. The types of Volume 2 will simulate a string and a row of a thousand pendulums without a
change.

**In this chapter you will learn:**

- the momentum of a field, and its Hamiltonian;
- phase space with thousands of planes;
- why the leapfrog scheme for light is a symplectic integrator;
- solitons, and what makes them different from ordinary waves;
- a conserved number that does not come from a symmetry;
- what the choice of a time direction costs.

## From density to Hamiltonian

Take a field of numbers with the density

$$
\mathcal{L} = \tfrac12\dot u^2 - \tfrac12u'^2 - V(u)
$$

where $u'$ is the derivative along $x$. In Volume 2, Chapter 15, the momentum was
$p = \partial L/\partial\dot x$. Here, each place has its own coordinate $u$ and so its own
momentum:

$$
\pi = \frac{\partial\mathcal{L}}{\partial\dot u} = \dot u
$$

and the Hamiltonian is the sum of $\pi\dot u - \mathcal{L}$ over all places, an integral:

$$
H = \int\left(\tfrac12\pi^2 + \tfrac12u'^2 + V(u)\right)dx
$$

This is the energy of Chapter 17. On a grid, the integral is a sum, and each point $n$ has a
pair $(u_n, \pi_n)$. That is Volume 2, Chapter 16, with as many degrees of freedom as there
are points. There, one bivector $J$ stood for all planes, and Hamilton's equations came from
it. Written out for one point, they are

$$
\dot u_n = \pi_n, \qquad \dot\pi_n = \frac{u_{n+1} - 2u_n + u_{n-1}}{a^2} - V'(u_n)
$$

Each value moves in its own phase plane, and the force on it depends on its neighbors.
Nothing here is new, except the number of dimensions. The bracket of two quantities is the
sum of the areas in all planes, and if the grid becomes finer, this sum becomes an integral
over $x$.

In the library, a point of this space is a `Many`, the type that Volume 2 used for the
planets, and a state is a `Motion` of it. For a string with 99 beads:

```rust
/// The heights of all beads: one point in a space with 99 dimensions.
type Heights = Many<f64, BEADS>;

/// The height next to a bead, or zero at the ends of the string.
fn neighbor(u: &Heights, k: usize, step: isize) -> f64 {
    let place = k.checked_add_signed(step);
    place.and_then(|k| u.0.get(k)).copied().unwrap_or(0.0)
}

/// The acceleration `∂²u/∂x²` of every bead.
fn pull(u: Heights) -> Heights {
    Many(std::array::from_fn(|k| {
        (neighbor(&u, k, -1) - 2.0 * u.0[k] + neighbor(&u, k, 1)) / (DX * DX)
    }))
}

/// Hamilton's function: a sum over the beads, and one over the pieces between them.
fn energy(string: &Motion<Heights>) -> f64 {
    let kinetic: f64 = string.velocity.0.iter().map(|p| p * p / 2.0).sum();
    let first = string.position.0[0];
    let slopes =
        (0..BEADS).map(|k| neighbor(&string.position, k, 1) - string.position.0[k]);
    let slopes = slopes.chain([first]).map(|s| (s / DX).powi(2) / 2.0);
    (kinetic + slopes.sum::<f64>()) * DX
}
```

`leapfrog` and `rk4_step` accept it without any change. They never asked how many dimensions
there are.

## A field algorithm for free

The Hamiltonian has a part with only $\pi$ and a part with only $u$. So the leapfrog step
works: a kick, a drift, a kick. By Volume 2, Chapter 17, it preserves the area in phase
space, and it follows a "shadow" Hamiltonian that lies close to the true one: exactly for a
linear system like our string, and up to a tiny rest for others. So the energy does not
drift. The program plucks the string and lets it swing for a thousand periods, which takes
400 000 steps. For comparison it uses the method of Runge and Kutta, which is more accurate
in each step and four times as expensive:

```rust
let plucked = |k: usize| {
    let x = (k + 1) as f64 * DX;
    (x / 0.3).min((1.0 - x) / 0.7) * 0.1
};
let start = Motion {
    position: Many(std::array::from_fn(plucked)),
    velocity: Many([0.0; BEADS]),
};
// In one period, every wave runs to both ends and back.
let (period, dt) = (2.0, DX / 2.0);
let steps = (period / dt).round() as u32;
let rate = |s: Motion<Heights>| Motion {
    position: s.velocity,
    velocity: pull(s.position),
};
let [mut a, mut b] = [start; 2];
println!("periods   leapfrog   Runge-Kutta");
let mut done = 0;
for periods in [0, 1, 10, 100, 1000] {
    for _ in done..periods * steps {
        a = a.leapfrog(dt, pull);
        b = rk4_step(b, dt, rate);
    }
    done = periods * steps;
    let [a, b] = [a, b].map(|s| energy(&s) / energy(&start));
    println!("{periods:7}   {a:8.4}   {b:11.4}");
}
```

```text
periods   leapfrog   Runge-Kutta
      0     1.0000        1.0000
      1     0.9985        0.9920
     10     0.9985        0.9853
    100     0.9985        0.9768
   1000     0.9985        0.9649
```

The leapfrog loses 0.15 percent in the first period and then nothing more. (It has not lost
anything even then. The energy swings a little, because the shadow is what stays constant.)
The other method loses energy all the time. It takes it from the shortest waves first, so
the sharp corner of the plucked string becomes round. A real string does the same, but for
other reasons. If you want to study those reasons, you should not have an integrator that
imitates them.

And what about light? In Chapter 7, we let the electric and the magnetic field take turns,
and called it leapfrog because it looked like it. Now we can say more. Take the potential
$\mathbf{A}$ as the coordinate, with the gauge in which $\phi = 0$. Then
$\mathbf{E} = -\dot{\mathbf{A}}$, and from the density
$\frac12(\mathbf{E}^2 - \mathbf{B}^2)$ we get the momentum $\dot{\mathbf{A}} = -\mathbf{E}$.
So $(\mathbf{A}, -\mathbf{E})$ is the pair, and the Hamiltonian is

$$
H = \int\left(\tfrac12\mathbf{E}^2 + \tfrac12(\vec\nabla\times\mathbf{A})^2\right)d^3x
$$

The first term contains only the momenta and the second only the coordinates. The kick
changes $\mathbf{E}$, and the drift changes $\mathbf{A}$ and with it $\mathbf{B}$. This is
exactly the scheme of Yee, and it explains the good behavior over long times that we saw in
Chapter 7.

What about the rest of Maxwell's equation, Gauss's law $\vec\nabla\cdot\mathbf{E} = \rho$?
In the gauge $\phi = 0$ it does not follow from the Hamiltonian. It is a condition on the
start. Taking the divergence of the kick, one finds that it then holds forever, and on the
grid of Chapter 3 the same is true, up to rounding, because there the divergence of a curl
is exactly zero.

## A row of pendulums

So far, the waves did not notice each other. They were added, and each one went its way. For
something new, the equation must not be linear. Hang pendulums on a long rubber band, close
to each other. Each of them feels its weight, and if two neighbors have different angles,
the rubber band is twisted and pulls them together. With $V(u) = 1 - \cos u$ this is

$$
\ddot u - u'' + \sin u = 0
$$

known as the *sine-Gordon equation*. (The name is a joke about the Klein–Gordon equation.)
For small angles $\sin u \approx u$, and the equation is the one of Klein and Gordon with
the mass 1. Its waves spread, as the packets of Chapter 15 did.

But there is another kind of state. Turn the right half of the row once completely around.
Far to the left and far to the right, all pendulums hang down, and in between there is a
twist:

![A twist in a row of pendulums.](../images/ch18-pendulums.svg)

The weight wants to make the twist as narrow as possible, because each pendulum that is not
down costs energy. The rubber band wants to make it wide. In between there is a balance, and
one can write it down, even for a twist that moves:

$$
u(t, x) = 4\arctan e^{\gamma(x - vt)}, \qquad \gamma = \frac{1}{\sqrt{1 - v^2}}
$$

The factor $\gamma$ is not a coincidence. The density is $\frac12(\nabla u)^2 - V(u)$, which
looks the same for all observers of spacetime, although here "light" is a wave in a rubber
band. So from a twist at rest, a boost makes a moving one. It is shorter, exactly as Chapter
9 says. The program starts twists with different speeds and measures them:

```rust
/// The acceleration of every pendulum: the twist of its neighbors, and its weight.
fn force(u: Angles) -> Angles {
    let last = PENDULUMS - 1;
    Many(std::array::from_fn(|k| {
        // The two ends of the row are free: there is no neighbor who pulls.
        let twist = u.0[k.saturating_sub(1)] - 2.0 * u.0[k] + u.0[(k + 1).min(last)];
        twist / (DX * DX) - u.0[k].sin()
    }))
}
```

```text
speed   way in 30   30 × speed   width   times γ
    0        0.00         0.00   1.763     1.763
  0.3        9.00         9.00   1.681     1.762
  0.6       17.99        18.00   1.411     1.764
  0.9       26.95        27.00   0.767     1.759
```

They move as far as they should and do not change their shape. The last column shows that
the width is contracted by $\gamma$. A row of pendulums knows special relativity. (The small
deviations at 0.9 come from the grid. The twist is then only eight pendulums wide.)

### Two twists meet

What happens when two of them collide? For a linear equation, the answer would be easy. Here
it is not, since where they overlap, the sum of two solutions is no solution. The program
starts one from the left and one from the right:

```rust
// The angles of both twists are added: the row has two full turns.
let mut row = twist(-15.0, 0.6) + twist(15.0, -0.6);
println!("\ntime   first turn   second turn   alone, to the right   turns");
for time in (0..=50).step_by(10) {
    let [a, b] = [find(&row, PI), find(&row, 3.0 * PI)].map(|x| x.ok_or(lost));
    let turns = (row.position.0[PENDULUMS - 1] - row.position.0[0]) / TAU;
    let alone = -15.0 + 0.6 * f64::from(time);
    println!(
        "{time:4}   {:10.2}   {:11.2}   {alone:19.2}   {turns:5.2}",
        a?, b?
    );
    row = later(row, 10.0);
}
```

```text
time   first turn   second turn   alone, to the right   turns
   0       -15.00         15.00                -15.00    2.00
  10        -9.00          9.00                 -9.00    2.00
  20        -3.01          3.01                 -3.00    2.00
  30        -3.81          3.81                  3.00    2.00
  40        -9.80          9.80                  9.00    2.00
  50       -15.80         15.80                 15.00    2.00
```

![The ways of two twists. The dashed lines continue the ways before the meeting. On the right, the row at three times.](../images/ch18-meeting.svg)

After the collision, two twists leave with the same speed and the same shape as before. At
time 30 there is one at 3.81, where a single twist would be at 3.00. So the only trace of
the meeting is a jump of 0.81 forward. The exact solution gives
$\frac2\gamma\ln\frac1v = 0.82$.

Waves that meet like this are called **solitons**. Did they pass through each other, or did
they bounce off? The table counts the turns from the left, and in this view the first turn
comes from the left and goes back to the left. But the twists are equal, and nothing in the
row distinguishes the two stories.

Solitons are more than a curiosity. Light in a glass fiber can form them, when the spreading
of the pulse and the nonlinearity of the glass cancel each other. In long molecules, in
magnets and in superconductors there are twists like ours. And the wave of Russell belongs
to a different equation with the same property, that of Korteweg and de Vries.

## Counting turns

The last column of the table says that there are two turns, at all times. This number is
conserved, and it is conserved differently from the energy. We did not need a symmetry for
it. The pendulums far away hang down, and so $u$ is a multiple of $2\pi$ at both ends. If
the row moves continuously, the number of turns between the ends cannot jump. To get rid of
a turn, one would have to lift all the pendulums on one side over the top.

Such numbers are called *topological*. The density of turns is $u'/2\pi$, and its flow
$-\dot u/2\pi$. In spacetime, this flow is $I\nabla u$ up to a factor, with the volume $I$
of the plane of $t$ and $x$. Its divergence vanishes because $\nabla\wedge\nabla u = 0$, for *every*
function $u$, whether it solves an equation or not. So there are two kinds of conservation
laws. One kind follows from the equation of motion, through a symmetry. The other follows
from $\nabla\wedge\nabla = 0$. We know an example of each from electromagnetism: the
conservation of charge, and the second half of Maxwell's equation, $\nabla\wedge F = 0$.

There are also twists in the opposite direction. A twist and an opposite twist have the
number zero together, and they can annihilate if they lose energy. From far away, this looks
like the electron and the positron of Chapter 15. Physicists have often tried to understand
particles as solitons of a field. It has not worked for the electron, but it is a good
picture for the possibility.

## What the Hamiltonian view costs

There is a price. $\pi$ is the derivative by *time*, and $H$ is a sum over all of space *at
one moment*. We had to choose an observer. In Chapter 16, all observers read the same
density. Now one of them holds the clock, and it is no longer visible that the others would
get the same physics. They do. But for each formula one has to prove it.

In Chapter 16, the momentum of the field was a vector $\Pi = \nabla u$, with one part for
each direction of spacetime. The Hamiltonian view uses only its time part. There is another
version, by Théophile De Donder and Hermann Weyl, that keeps the entire vector and treats
all directions alike, and geometric algebra is a natural language for it. It is elegant. For
simulations it is little used, since a computer has to go forward in some direction, and for
quantum theory it is an open field. If you want to follow this road, look for the words *multisymplectic*
and *covariant Hamiltonian*.

## At work: which view for which task

Part V has shown three ways to describe the same field. They are tools, and each has its
place.

**Start from the action** if you look for the equations, if several fields act on each
other, if the body has a complicated shape, or if you want to know what is conserved.
Symmetries are visible, and a sum over pieces gives a scheme.

**Use the Hamiltonian** if you simulate a field over a long time. A splitting into kick and
drift costs one evaluation of the force per step, and no energy drifts. The same is true for
the motion of atoms in a protein, for the stars of a galaxy, and for light in a chip. If the
Hamiltonian cannot be split, there are other symplectic methods, which are more expensive.

**Use the equation itself** if something is lost on purpose: friction, heat, absorption at
the edge of the grid. Then there is no Hamiltonian to respect. For a problem that runs only
briefly and has to be very accurate, methods of high order are better than the leapfrog. In
Chapter 17, we simply added a line for the current to the leapfrog step, and that is what
most programs do.

What does geometric algebra contribute here? For a field of numbers, almost nothing. In the
programs of this chapter there is not a single product of vectors. The advantage appears
where the field itself is geometric, as for $F$ and $\psi$, and where time and space are to
be treated alike.

## Common confusions

**"Phase space with a thousand dimensions cannot be imagined."** Nobody can. It is not
necessary. Each point of the grid has its own plane, and the method treats all of them in
the same way.

**"The leapfrog conserves the energy."** It conserves the energy of a slightly different
system. For the true energy, this means that it swings a little but does not run away.

**"A soliton is a wave that does not spread."** Light in empty space does not spread either,
and nobody calls it a soliton. The word is used for waves of a *nonlinear* equation that
survive a collision.

**"The number of turns is conserved in the simulation, so the program is correct."** It
would be conserved with a wrong force as well. A topological number tests only that the row
does not tear.

## Summary

- The momentum of a field is a field, $\pi = \partial\mathcal{L}/\partial\dot u$. The
  Hamiltonian is the integral of the energy density.
- On a grid, each point has its own phase plane. The methods of Volume 2 work without a
  change.
- The leapfrog scheme for light belongs to the pair $(\mathbf{A}, -\mathbf{E})$. It respects
  the area in phase space, so its energy does not drift.
- A twist in a row of pendulums keeps its shape, is contracted by $\gamma$, and survives
  collisions with a shift.
- The number of turns is conserved for topological reasons and not because of a symmetry.
- The Hamiltonian view needs one observer who holds the clock.

## Exercises

1. Show that $4\arctan e^x$ solves $u'' = \sin u$. *Hint:* show first that
   $u' = 2\sin\frac u2$, and differentiate once more.

2. Calculate the energy of a twist at rest, and of a moving one. *Hint:* by Exercise 1,
   $\frac12u'^2 = 1 - \cos u$, so the energy is
   $\int u'^2dx = \int_0^{2\pi}2\sin\frac u2\thinspace du$. For the moving twist, no integral is
   needed. The twist has a mass.

3. Let a twist meet an opposite one in `ch18_soliton`. Start with `twist(-15.0, 0.6)` plus
   `twist(15.0, -0.6) * -1.0`. What has changed when they part? *Hint:* the angle at both
   ends is zero now. Look at the angle between the twists before and after the meeting.

4. Add friction, a force $-0.02\thinspace \dot u$, and repeat Exercise 3. *Hint:* the leapfrog needs
   the force at a moment when only half of the kick is done. Use `rk4_step` for this
   exercise, and explain why that is allowed here.

5. How fast must a twist be so that it is only three pendulums wide? What happens to it on
   the grid? *Hint:* a narrow twist feels the single pendulums, like a ball on a washboard,
   and it loses energy by sending out waves.

6. Check that Gauss's law holds in the leapfrog scheme for light with charges that move.
   *Hint:* take the inner derivative of the kick $\dot{\mathbf{E}} = \dots - \mathbf{J}$.
   What must be true for the current on the edges and the charge on the points?
