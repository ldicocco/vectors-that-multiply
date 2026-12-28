# Chapter 19 · Order, Chaos and Waves

The motions of the first chapters were orderly: swings, orbits, precession. For a long time
physicists believed that this is the normal case, and that systems which cannot be solved
are merely difficult. Around 1890, Henri Poincaré found that three bodies attracting each
other can move in a way that no useful formula captures, although every step is determined
by the one before.

This chapter visits both sides. Orderly systems have coordinates in which nothing happens
except that angles grow steadily. Chaotic ones forget their initial state. And from the most
orderly description of all, a road leads out of classical mechanics altogether: to waves.

Geometric algebra contributes little here. Areas carry some of the arguments, and the rest
is ordinary functions of ordinary numbers.

**In this chapter you will learn:**

- how to look at a motion in four dimensions through a slice;
- how to measure how fast a system forgets, and what this means for simulations;
- why the area in phase space is the right measure of an oscillation;
- how paths become rays, and why rays hint at waves.

## A slice through phase space

In 1964 the astronomers Michel Hénon and Carl Heiles asked a simple question. A star moves
in the field of a galaxy. The energy is conserved. Is there another conserved quantity, or
not? To find out, they simplified the field as far as possible: two equal springs, and a
small disturbance of third order.

```rust
type State = Motion<Vector2>;

/// Two equal springs, and a disturbance of third order.
fn potential(Vector2 { x, y }: Vector2) -> f64 {
    (x * x + y * y) / 2.0 + x * x * y - y * y * y / 3.0
}

fn force(Vector2 { x, y }: Vector2) -> Vector2 {
    Vector2::new(-x - 2.0 * x * y, y * y - y - x * x)
}

/// The state with `x = 0` and this energy, moving toward positive `x`. `None` if the
/// energy is too small to be there.
fn at_slice(energy: f64, y: f64, speed: f64) -> Option<State> {
    let position = Vector2::new(0.0, y);
    let rest = 2.0 * (energy - potential(position)) - speed * speed;
    (rest >= 0.0).then(|| Motion {
        position,
        velocity: Vector2::new(rest.sqrt(), speed),
    })
}
```

The state has four coordinates. The energy is constant, so three are free. If there were a
second conserved quantity, only two would be left, and the motion would take place on a
surface. How can one see that?

Poincaré's idea is to cut. We do not watch the whole motion, but mark a point only when the
star passes through $x = 0$ in the positive direction. At this moment, two numbers describe
the state, $y$ and its rate $\dot y$. (The rate of $x$ follows from the energy.) So each
passage is a point in a plane. If the motion takes place on a surface, the marks lie on the
curve in which the surface is cut. If not, they are scattered.

```rust
/// The marks that a motion leaves in the slice `x = 0`: the values of `y` and its rate.
fn marks(start: State) -> impl Iterator<Item = Vector2> {
    let step = |state: &State| Some(state.leapfrog(0.05, force));
    let states = std::iter::successors(Some(start), step);
    let pairs = states.clone().zip(states.skip(1));
    pairs.filter_map(|(a, b)| {
        let crosses = a.position.x < 0.0 && b.position.x >= 0.0;
        // The place between the two states where the line through both hits the slice.
        let share = a.position.x / (a.position.x - b.position.x);
        let mark = a + (b + a * -1.0) * share;
        crosses.then(|| Vector2::new(mark.position.y, mark.velocity.y))
    })
}
```

![At low energy all marks lie on closed curves. At higher energy some curves dissolve into scattered points, and near the energy of escape hardly any curve is left.](../images/ch19-section.svg)

Each picture shows several stars with the same energy, in different colors. On the left, at
a low energy, everything is in order. Each star draws its own curve, as if there were a
second conserved quantity. In the middle, there are islands of order, and between them
points that belong to one single star, scattered over a region. On the right, almost the
entire area belongs to such stars.

So the answer to the question is: yes and no. It depends on where one starts.

By Chapter 16, the map from one mark to the next preserves area. (The area of $J$ is
conserved, and on the slice only one pair of coordinates counts.) That is why the curves
cannot shrink to points, and the scattered points cannot gather anywhere. Nothing attracts
anything. Order and chaos in mechanics live side by side, as islands and sea.

## Forgetting

What is the difference between a star on a curve and a star in the sea? Start a second star
right next to it. On a curve, both stay together, and their distance grows slowly. In the
sea, the distance grows exponentially:

```rust
/// Does a tiny difference grow by a factor of a million within 1500 units of time?
fn forgets(start: State) -> bool {
    let nearby = Motion {
        position: start.position + Vector2::E2 * 1e-10,
        ..start
    };
    let steps = |pair: &[State; 2]| Some(pair.map(|state| state.leapfrog(0.05, force)));
    std::iter::successors(Some([start, nearby]), steps)
        .take(30_000)
        .any(|[a, b]| (a.position - b.position).length() > 1e-4)
}
```

This makes it possible to count. For each energy, the example takes a grid of points in the
slice:

```text
energy    starts    chaotic
1/12          54          0
1/10          65          4
1/8           83         41
1/7          100         86
1/6.1        116        109
```

Between the energies $\frac1{12}$ and $\frac16$, order turns into chaos. (Above $\frac16$,
the star can escape.)

For the double pendulum of Chapter 9, we follow the difference itself. Two copies start with
angles that differ by a billionth, once gently and once from high up:

```text
time    start at 0.3    start at 2.5
   0            1e-9            1e-9
  10            1e-9            1e-7
  20            1e-9            5e-4
  30            1e-9            3e-2
  40            1e-9            1e-1
  50            2e-9             6e0
  60            2e-9             2e1
```

The gentle pair stays together. The wild pair separates, until after some fifty units of
time they have nothing to do with each other. The growth rate is called the **Lyapunov
exponent**:

```text
growth rate 0.5: ten times larger in 5 units
```

Every five units of time, one digit is lost. This has a consequence that everybody who
simulates should know.

> [!WARNING]
> An `f64` has 16 digits. After $16 \cdot 5 = 80$ units of time, the rounding error of the *first*
> step has grown to the size of the motion. No method, however accurate, can compute the
> path of this pendulum beyond that. With 32 digits, one gets twice as far, and not a
> million times as far.

What does the computer show, then, after 1000 units of time? It is not the path of the
pendulum that was started. But it is, in good cases, close to the path of *another*
pendulum, one that was started a tiny bit differently. Averages, the energy and the shape of
the sea can still be right. This is also the situation of weather and climate. The weather
cannot be predicted beyond two weeks or so. The climate is an average.

The planets are chaotic, too. Their Lyapunov time, in which a difference grows by the factor
$e$, is about five million years. The simulations over billions of years that Chapter 17
mentioned therefore do not predict where the Earth will be. They give *probabilities*, from
thousands of runs with slightly different starting values.

## Action and angle

Back to order. For a system with one degree of freedom, the state goes around on a closed
curve in the phase plane. The curve encloses an area $A(E)$ that grows with the energy. In
Chapter 15, an exercise showed that the period is the derivative of this area, $T = dA/dE$.
We turn this around. The quantity $A/2\pi$ is called the **action variable**, and with it,

$$
\omega = \frac{dE}{d(A/2\pi)}
$$

The angular frequency is the slope of the energy. For the weight on a spring, the curves are
ellipses, $A/2\pi = E/\omega$, and the frequency is the same for all of them. For the
pendulum it decreases with the amplitude, and becomes zero at the separatrix.

If a system with more degrees of freedom is orderly, there is such an area for each of them,
and an angle that grows evenly belongs to each area. In these coordinates the whole motion
is trivial. The surfaces that we cut in the slices are then given by constant actions. The
art of the astronomers of the 19th century was to find such coordinates for the planets,
approximately, on paper.

### A pendulum whose string is pulled in

The area has a remarkable property. Pull in the string of a swinging pendulum, slowly.
Energy flows in, because the string is under tension, so the energy is not conserved. What
happens to it?

The example takes 200 oscillators that start with the same energy and all possible phases.
Then the square of the frequency grows from 1 to 4, quickly or slowly:

```text
duration   area / 2π   energy, least and largest   energy / frequency
     0.1      0.4999         0.502       1.995       0.251  0.997
       1      0.4999         0.622       1.608       0.311  0.804
      10      0.4999         0.940       1.064       0.470  0.532
     100      0.4999         0.992       1.008       0.496  0.504
```

The area enclosed by the 200 states is constant in every case, by Liouville's theorem. But
if the change is sudden, the states have no time to move, and the circle is still almost a
circle. In the new system, a circle is not a line of equal energy. The energies then lie
between 0.5 and 2, depending on the phase in which the change found the oscillator. If the
change is slow, the circle becomes an ellipse of the *new* system, and all energies are
nearly equal. The last two columns show what they have in common: $E/\omega = 0.5$, the area
of the orbit divided by $2\pi$, the same as at the beginning.

So the area is conserved under slow changes, although the energy is not. It is called an **adiabatic
invariant**. In the early days of quantum theory, this was a decisive hint. If something in
an atom comes in whole portions, it must be something that does not change continuously when
a field is slowly switched on. The portions are not portions of energy, but of area in phase
space, and the size of one portion is Planck's constant.

## From paths to waves

In Chapter 9 we compared paths between two fixed ends. Now we look only at *true* paths, and
change the end. Let $S(\mathbf{x}, t)$ be the action of the true path from a fixed starting
point to the place $\mathbf{x}$ at the time $t$. How does it depend on $\mathbf{x}$ and $t$?

When the end is moved, the path between the ends changes, too. But the path is stationary,
so to first order this has no effect. Only the end itself counts. In the sum of Chapter 9,
the last point occurs only in the last term, and its slope there is the momentum. So

$$
\nabla S = \mathbf{p}, \qquad \frac{\partial S}{\partial t} = -H
$$

The second equation follows from the first: along the path, $\dot S = L$, and this is
$\frac{\partial S}{\partial t} + \mathbf{p}\cdot\dot{\mathbf{x}}$. The two equations
together are one equation for the function $S$:

$$
\frac{\partial S}{\partial t} + H(\mathbf{x}, \nabla S) = 0
$$

This is the **Hamilton–Jacobi equation**. It is a strange achievement. A single function of
position and time contains all paths that start at a point.

The first equation has a picture. The gradient of a function is perpendicular to its
surfaces of constant value. So the paths cross the surfaces of constant $S$ at right angles.
In the figure, all paths have the same energy $E$. Then $S$ splits into a part
$W(\mathbf{x})$ that depends on the place and the part $-Et$, and the curves show the values
of $W$:

![Balls thrown from one point with the same speed in all directions, and curves of equal action. The paths cross the curves at right angles.](../images/ch19-fronts.svg)

Anyone who knows optics recognizes this. Light rays are perpendicular to the wave fronts, in
the same way. Hamilton had come to mechanics from optics, and he knew in the 1830s that both
obey the same equations. Rays of light in a glass with varying density bend like the paths
of balls. He took it as an analogy.

Optics, however, has a second half. Rays are only an approximation, good as long as
everything is much larger than the wavelength. Behind them are waves, with interference and
diffraction. Could mechanics be the approximation of a theory of waves? In 1926 Erwin
Schrödinger asked this question, encouraged by Louis de Broglie. He looked for a wave whose
phase is the action,

$$
\psi = a\thinspace e^{iS/\hbar}
$$

and found his equation. For small $\hbar$ it turns into the Hamilton–Jacobi equation, and
the wave fronts are the curves in our picture.

This also gives a second answer to a question of Chapter 9: how does a ball know which path
is stationary? The wave takes *all* paths. Where the action changes from path to path, the
waves have different phases and cancel each other. Where the action is stationary,
neighboring paths have the same phase, and the waves add up. There we find the ball. Volume
3 will take up the thread.

## At work: what to trust

Before you publish the result of a long simulation, ask what kind of statement it is.

| Statement | Can be trusted |
|---|---|
| "At time 1000, the angle is 0.7312." | only if the system is orderly, or the time is short |
| "The energy fluctuates by 1%." | with a symplectic method |
| "The motion is chaotic." | if the exponent does not change with the step and with the method |
| "It spends 30% of the time on the left side." | if the result is the same for many starting values |

**For computer science:** a chaotic program is hard to test. The same source code gives
other results after a compiler update, on another processor, or if a sum is computed in
another order. This does not mean that something is broken. Test short runs exactly, and
long runs through their statistics. The examples of this chapter follow this rule. The
formulas of `ch19_section` contain only additions, multiplications, divisions and square
roots, which are the same on every computer.

## Common confusions

**"Chaotic means random."** The equations contain no chance. The same start gives the same
motion, always. What is missing is not the law but the knowledge of the start.

**"Chaos comes from many parts."** Two rods are enough.

**"Chaotic motion goes anywhere."** The energy is still conserved, and so is everything that
follows from a symmetry. The sea has shores.

**"A smaller step helps against chaos."** It makes the error of each step smaller, and this
buys time in proportion to the *logarithm*. A thousand times more work gives a few more
units of time.

**"Schrödinger derived his equation from mechanics."** One cannot derive the finer theory
from the coarser one. The analogy told him where to look, and the spectrum of hydrogen told
him that he was right.

## Summary

- A slice reduces a motion in four dimensions to marks in a plane. Orderly motions draw
  curves, and chaotic ones fill areas.
- In a chaotic system, small differences grow exponentially. Long paths cannot be computed.
  Averages can.
- The area enclosed in the phase plane, divided by $2\pi$, is the action variable. It is
  conserved when the system changes slowly.
- The action as a function of the end point has the slopes $\mathbf{p}$ and $-H$. Paths
  cross its surfaces at right angles, like rays cross wave fronts.
- This was the road from mechanics to quantum mechanics.

## Exercises

1. Print more marks with `ch19_section` for the energy $\frac1{12}$, and plot them. Which
   starting values belong to the small islands?
   *Hint:* start at $y = 0$ with a rate of 0.18.

2. Find the largest angle of the double pendulum in `ch19_lyapunov` for which the distance
   does not grow exponentially.
   *Hint:* try 0.5, 1.0, 1.5. The limit is not sharp.

3. How many units of time does one gain in the simulation of the wild pendulum if one uses
   numbers with 32 digits?
   *Hint:* one digit is lost every five units.

4. A ball bounces between two walls that slowly approach each other. What happens to its
   speed? What is the adiabatic invariant?
   *Hint:* the orbit in the phase plane is a rectangle with the sides $L$ and $2mv$.

5. Calculate $S(\mathbf{x}, t)$ for a free particle that starts at the origin. Check the
   Hamilton–Jacobi equation.
   *Hint:* the speed is constant, $\lVert\mathbf{x}\rVert/t$.

6. For an oscillator, compare the area of the curve with the energy $E$ with the rule
   $A = 2\pi\hbar\thinspace (n + \frac12)$. Which energies are allowed?
   *Hint:* $A = 2\pi E/\omega$. You have found the energy levels of quantum mechanics.
