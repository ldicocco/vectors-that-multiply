# Chapter 15 · Phase Space Is a Plane

A photograph of a pendulum does not tell you what it will do next. It hangs a little to the
right: is it on its way up or down? You need two numbers, where it is and how fast it moves.
Take these two numbers as the coordinates of a point in a plane. The point says everything
about the present, and the laws of mechanics tell it where to go.

This plane is called **phase space**, and it was the great idea of William Rowan Hamilton to
do mechanics there. That is the same Hamilton whose quaternions we met in Volume 1. As far
as we know, he never connected the two. We can: in a plane, there is an element $I$ that
turns vectors by a right angle, and Hamilton's equations say that the state moves at a right
angle to the slope of the energy.

This is the second of the two tests on which this volume was planned. It needs only the
plane, that is Part I of Volume 1.

**In this chapter you will learn:**

- how to write Hamilton's equations as $\dot{\mathbf{x}} = I\thinspace \nabla H$, and why the energy
  is constant;
- how to read a pendulum's whole behavior from one picture;
- how a program gets the motion from the energy alone;
- why areas in phase space never change, and what the Poisson bracket measures;
- which numerical methods respect this, and why it matters for long simulations;
- what the algebra does *not* know about phase space.

## Hamilton's equations

Start with a mass $m$ on a line, with the position $q$ and the momentum $p = m\dot q$. Its
energy is a function of these two:

$$
H(q, p) = \frac{p^2}{2m} + V(q)
$$

We know two facts. The velocity is $\dot q = p/m$, which is the slope of $H$ in the
direction of $p$. The force is $\dot p = -V'(q)$, which is *minus* the slope of $H$ in the
direction of $q$. So

$$
\dot q = \frac{\partial H}{\partial p}, \qquad \dot p = -\frac{\partial H}{\partial q}
$$

These are **Hamilton's equations**. They hold for much more than a mass on a line, but let
us stay with it.

The minus sign breaks the symmetry between the two. It becomes natural in the plane. Combine
the state into a vector and the two slopes into the **gradient**, the vector that points in
the direction in which $H$ grows fastest:

$$
\mathbf{x} = q\thinspace \mathbf{e}_1 + p\thinspace \mathbf{e}_2, \qquad \nabla H = \frac{\partial H}{\partial q}\thinspace \mathbf{e}_1 + \frac{\partial H}{\partial p}\thinspace \mathbf{e}_2
$$

From the left, $I = \mathbf{e} _{12}$ turns a vector clockwise by a right angle:
$I\mathbf{e}_1 = -\mathbf{e}_2$ and $I\mathbf{e}_2 = \mathbf{e}_1$. So

$$
I\thinspace \nabla H = \frac{\partial H}{\partial p}\thinspace \mathbf{e}_1 - \frac{\partial H}{\partial q}\thinspace \mathbf{e}_2
$$

which is exactly what Hamilton's equations ask for:

$$
\dot{\mathbf{x}} = I\thinspace \nabla H
$$

Two equations have become one, and the minus sign has a meaning. Think of $H$ as the height
of a landscape above the phase plane. Water would run down, against the gradient. The state
does something else. It walks along the slope, always at the same height, with the higher
ground on its left.

That it stays at the same height is the **conservation of energy**, and it needs no
calculation. The height changes at the rate
$\nabla H \cdot \dot{\mathbf{x}} = \nabla H \cdot (I\thinspace \nabla H)$, and a vector is
perpendicular to its own quarter turn. The steeper the slope, the faster the walk.

### The simplest landscape

For a mass on a spring one can choose the units so that
$H = \frac{\omega}{2}(q^2 + p^2) = \frac{\omega}{2}\mathbf{x}^2$, a round bowl. Its gradient
is $\omega\mathbf{x}$, and the equation is

$$
\dot{\mathbf{x}} = \omega I\thinspace \mathbf{x}, \qquad \mathbf{x}(t) = e^{I\omega t}\thinspace \mathbf{x}_0
$$

This is the uniform rotation of Volume 1, Chapter 5. The oscillation that we see is the
shadow of a rotation in the phase plane. Every oscillator is a clock hand, and it runs
clockwise.

## The portrait of a pendulum

For a pendulum of length 1 and mass 1, in units in which gravity is 1, the energy is

$$
H(q, p) = \frac{p^2}{2} + 1 - \cos q
$$

with the angle $q$. The state moves along the lines of equal height, so we need only draw
these lines to know every possible motion:

![In the phase plane of a pendulum, closed curves are swings, wavy lines are full turns, and the curve between them leads to the upright position.](../images/ch15-phase-portrait.svg)

- In the **center** the pendulum hangs at rest. The slope is zero there, so nothing moves.
- The **closed curves** around it are the swings. Small ones are nearly circles, as for the
  spring.
- The **wavy lines** above and below belong to a pendulum with so much energy that it turns
  over and over, in one direction or the other.
- Between them runs a special curve, the **separatrix**. It belongs to exactly the energy at
  which the pendulum could stand upright. A state on this curve approaches the upright
  position, more and more slowly, and never arrives.

No equation has been solved for this. The picture also shows what formulas hide: near the
separatrix, two almost equal states can have entirely different futures.

## Write the energy, get the motion

The program should do what we have just done: take the energy, and nothing else. The
gradient can be calculated exactly with the dual numbers of Volume 1, Chapter 20. For now it
is enough to know that a dual number carries its derivative along. If a function is written
for *any* type of real numbers,

```rust
/// The energy of a pendulum of length 1 and mass 1, in units where `g = 1`.
fn energy<T: Real>(angle: T, momentum: T) -> T {
    momentum * momentum / T::from(2.0) + T::ONE - angle.cos()
}
```

then calling it with `f64` gives the energy, and calling it with `Dual` gives its slopes
too. Hamilton's equations are then one line in the library:

```rust
/// Hamilton's equations in the phase plane: `ẋ = I ∇H`, with `x = q e1 + p e2`.
pub fn hamilton_flow(hamiltonian: impl Fn(Dual, Dual) -> Dual, at: Vector2) -> Vector2 {
    Bivector2::I * gradient(hamiltonian, at)
}
```

`Bivector2::I * …` is the $I$ of the formula. The function works for every energy that you
can write down. The program `code/examples/ch15_pendulum.rs` lets the pendulum go at four
different angles, follows it for half a swing with the Runge–Kutta method of Chapter 3, and
doubles the time:

```rust
let at_rest = |angle: f64| Vector2::new(angle, 0.0);
let hamiltonian = energy::<Dual>;
println!(
    "flow at angle 1: {:.4}",
    hamilton_flow(hamiltonian, at_rest(1.0))
);

println!("release   period   energy drift below 1e-9");
for release in [0.1, 1.0, 2.0, 3.0] {
    let (dt, start) = (0.001, at_rest(release));
    let mut state = start;
    let mut steps = 1_u32;
    // Half a period ends when the momentum is back at zero, on the other side.
    loop {
        let next = rk4_step(state, dt, |x| hamilton_flow(hamiltonian, x));
        if state.y < 0.0 && next.y >= 0.0 {
            break;
        }
        state = next;
        steps += 1;
    }
    let drift = energy(state.x, state.y) - energy(start.x, start.y);
    println!(
        "{release:.1}       {:.2}     {}",
        2.0 * f64::from(steps) * dt,
        drift.abs() < 1e-9
    );
}
```

```text
flow at angle 1: -0.8415 e2
release   period   energy drift below 1e-9
0.1       6.29     true
1.0       6.70     true
2.0       8.35     true
3.0       16.16     true
```

The first line can be checked by hand. At the angle 1 and at rest, the velocity is 0 and the
force is $-\sin 1 = -0.8415$.

For a small swing the period is close to $2\pi \approx 6.283$, the value from school. That
formula is an approximation for small angles. At 1 radian the period is 7% longer. At 3
radians, almost upright, it is more than twice as long, because the state passes close to
the point on the separatrix where time stands still.

## Areas never change

One state is one point. If we know the state only approximately, we have a patch of points,
all the states that are possible. What happens to the patch as time goes on?

It is carried along and deformed, since different points move at different speeds. But its *area*
stays the same. This is **Liouville's theorem**, and here is why.

Imagine the flow $\dot{\mathbf{x}} = \mathbf{f}(\mathbf{x})$ as a fluid that covers the
plane, and take a small rectangle with the sides $a$ and $b$. In a short time $dt$, its
right side moves a little faster or slower than its left one, and so does the upper compared
to the lower. The width grows by $a\thinspace \frac{\partial f_1}{\partial q}\thinspace dt$ and the height by
$b\thinspace \frac{\partial f_2}{\partial p}\thinspace dt$. The area therefore grows at the rate

$$
\frac{1}{ab}\thinspace \frac{d(ab)}{dt} = \frac{\partial f_1}{\partial q} + \frac{\partial f_2}{\partial p}
$$

The right side is called the **divergence** of the flow. For Hamilton's equations,
$f_1 = \partial H/\partial p$ and $f_2 = -\partial H/\partial q$:

$$
\frac{\partial}{\partial q}\frac{\partial H}{\partial p} - \frac{\partial}{\partial p}\frac{\partial H}{\partial q} = 0
$$

because it does not matter in which order one differentiates. The fluid of states cannot be
compressed. It holds for every energy function, no matter how complicated.

The consequences reach far. A mechanical system without friction can never settle down,
since that would shrink a patch of states to a point. The uncertainty about a state can
change its shape, but it cannot disappear. In statistical physics, equal areas of phase
space are given equal probability, and Liouville's theorem is the reason that this makes
sense. In quantum mechanics the area gets a unit: one state needs an area of Planck's
constant $h$.

## The Poisson bracket is an area

How fast does some quantity $f(q, p)$ change along the motion? The chain rule says
$\dot f = \nabla f \cdot \dot{\mathbf{x}}$, so

$$
\dot f = \nabla f \cdot (I\thinspace \nabla H) = \frac{\partial f}{\partial q}\frac{\partial H}{\partial p} - \frac{\partial f}{\partial p}\frac{\partial H}{\partial q}
$$

Physicists call the right side the **Poisson bracket** $\lbrace f, H \rbrace$. You have seen
this pattern of two products with a minus sign before. It is a determinant, the area between
two vectors:

$$
\lbrace f, g \rbrace\thinspace I = \nabla f \wedge \nabla g
$$

So the rules of the bracket need no memorizing.
$\lbrace f, g \rbrace = -\lbrace g, f \rbrace$ and $\lbrace f, f \rbrace = 0$ are the rules
of the outer product. A quantity is conserved if its gradient is parallel to that of $H$,
which means that both have the same lines of equal height. And $\lbrace q, p \rbrace = 1$
says that $\mathbf{e}_1$ and $\mathbf{e}_2$ span a unit square.

## At work: simulations that last

A computer replaces the flow by many small jumps. Does a jump preserve areas? For a single
step this question can be answered with a determinant.

**Euler's method** goes straight on from the current state, $\mathbf{x} + h\thinspace I\thinspace \nabla H$.
For $H = \frac{p^2}{2} + V(q)$, the small vectors $\mathbf{e}_1$ and $\mathbf{e}_2$ become
$\mathbf{e}_1 - hV''\mathbf{e}_2$ and $\mathbf{e}_2 + h\mathbf{e}_1$. Their outer product is

$$
(\mathbf{e}_1 - hV''\thinspace \mathbf{e}_2) \wedge (h\thinspace \mathbf{e}_1 + \mathbf{e}_2) = (1 + h^2 V'')\thinspace \mathbf{e}_{12}
$$

Near a stable position, $V''$ is positive, and every step increases the area. The factor is
close to 1, but there are many steps, and the errors do not cancel.

**The leapfrog method** takes turns. It changes only $p$, then only $q$, then only $p$
again:

```rust
/// One leapfrog step for `H = T(p) + V(q)`: half a kick, a drift, half a kick.
pub fn leapfrog_step(
    state: Vector2,
    dt: f64,
    velocity: impl Fn(f64) -> f64,
    force: impl Fn(f64) -> f64,
) -> Vector2 {
    let Vector2 { x: q, y: p } = state;
    let p = p + force(q) * (dt / 2.0);
    let q = q + velocity(p) * dt;
    Vector2::new(q, p + force(q) * (dt / 2.0))
}
```

Look at the first line. Each point moves vertically, by an amount that depends only on its
horizontal position. That is a shear, like pushing a deck of cards sideways, and Chapter 3
of Volume 1 showed that a shear does not change areas. The second line is a shear in the
other direction, and the third is like the first. So the whole step preserves the area *exactly*,
for a step of any size.

The program `code/examples/ch15_phase_area.rs` takes a round patch of 2000 states of the
pendulum, moves each of them with three methods, and measures the area with the polygon
formula from the land survey in Volume 1:

```rust
/// One step of an integrator: from a state, over a time, to the next state.
type Step = fn(Vector2, f64) -> Vector2;

/// The pendulum's flow in the phase plane: `(p, -sin q)`.
fn flow(state: Vector2) -> Vector2 {
    Vector2::new(state.y, -state.x.sin())
}

fn euler(state: Vector2, dt: f64) -> Vector2 {
    state + flow(state) * dt
}

fn runge_kutta(state: Vector2, dt: f64) -> Vector2 {
    rk4_step(state, dt, flow)
}

fn leapfrog(state: Vector2, dt: f64) -> Vector2 {
    leapfrog_step(state, dt, |p| p, |q| -q.sin())
}
```

```rust
let steps: [(&str, Step); 3] = [
    ("Euler", euler),
    ("Runge-Kutta 4", runge_kutta),
    ("leapfrog", leapfrog),
];
let dt = 0.4;
println!("area of the patch     t = 0    t = 20    t = 40    t = 80");
for (name, step) in steps {
    let mut outline = patch();
    let mut areas = vec![polygon_area(&outline).xy];
    for count in 1..=200 {
        for state in &mut outline {
            *state = step(*state, dt);
        }
        if [50, 100, 200].contains(&count) {
            areas.push(polygon_area(&outline).xy);
        }
    }
    let cells: String = areas.iter().map(|area| format!("{area:10.5}")).collect();
    println!("{name:<18}{cells}");
}
```

The step of 0.4 is deliberately large, about a sixteenth of a period:

```text
area of the patch     t = 0    t = 20    t = 40    t = 80
Euler                0.50265   9.18034  -8.94252 -27.73419
Runge-Kutta 4        0.50265   0.50185   0.50107   0.49947
leapfrog             0.50265   0.50265   0.50265   0.50264
```

![Leapfrog deforms a patch of states but keeps its area, while Euler's method makes it grow.](../images/ch15-phase-areas.svg)

With Euler's method the area is 18 times as large at $t = 20$. After that the number has
lost its meaning: the states have spiraled out across the separatrix, the outline crosses
itself, and parts of it count as negative.

Runge–Kutta is far more accurate, and still the area shrinks, slowly and always in the same
direction. The loss is 0.6% at $t = 80$. For a short simulation this is nothing. For the
solar system over millions of years it adds up.

Leapfrog keeps the area. The last digit of its row comes from measuring a curved patch with
a polygon of 2000 corners.

That does not make leapfrog more *accurate*. For a while, Runge–Kutta is even closer to the
true state. But leapfrog's errors behave as if it calculated the exact motion of a slightly
different pendulum, and so it cannot lose or gain energy in the long run. Chapter 17
explains this remarkable statement. Which method is better depends on the question: where
exactly is the planet next year, or is the system still stable in a million years?

> [!NOTE]
> The same property is used far from physics. *Hamiltonian Monte Carlo*, a method of
> statistics for drawing samples from complicated probability distributions, treats the
> probability as a landscape and lets a fictitious particle glide through it. It uses
> leapfrog steps because they preserve the area in phase space, and otherwise the samples
> would be distorted.

## What the algebra does not know

Time for the difficult question. We have used the algebra of the plane, where vectors have
lengths and angles. What is the length of $q\thinspace \mathbf{e}_1 + p\thinspace \mathbf{e}_2$? By Pythagoras
it would be the root of a squared angle plus a squared momentum, which is nonsense: the
units do not agree. In phase space there are no lengths and no angles between directions. A
circle is a circle only because we have chosen a scale for the drawing.

What survives is the **area**. The product of $q$ and $p$ has a clear unit, energy times
time. Describe the position by a number that is twice as large, $q' = 2q$. The momentum that
belongs to it is the derivative of $L$ with respect to $\dot q'$, and that is half as large,
$p' = \frac12 p$. The area remains the same.

How can $\dot{\mathbf{x}} = I\thinspace \nabla H$ be right, when it contains the gradient and the
quarter turn, both of which depend on lengths and angles? Because the two dependencies
cancel. Stretch the axis of $q$ by a factor and shrink that of $p$ by the same one: the
gradient changes, the quarter turn changes, and the product of both is again the correct
velocity.

So the equation is a correct and useful way to calculate, but it contains more structure
than the physics. Mathematicians prefer a formulation that contains only the area, called
symplectic geometry, in which the gradient is not a vector but something that waits for a
vector. For one degree of freedom the difference is a matter of taste. For many degrees of
freedom, Chapter 16 finds an algebra that has no superfluous metric.

## What the test has shown

- **In favor.** Hamilton's two equations are one, and the minus sign is a quarter turn.
  Conservation of energy, Liouville's theorem and the Poisson bracket are statements about
  perpendicular vectors and areas, which can be seen. The program is one line.
- **Neutral.** The matrix with the entries $0, 1, -1, 0$ in ordinary textbooks does the same
  as $I$ here. For one degree of freedom, the algebra is mainly a better picture.
- **Against.** The algebra brings a metric that phase space does not have. One must know
  which results depend on it. None of the above do, but the notation does not warn you.

## Common confusions

**"Is phase space a real space?"** The pendulum does not move in it. It is a map of possible
states, as a price chart is not a landscape. Areas and curves in it still have consequences
that can be measured.

**"Does the area theorem say that the patch keeps its shape?"** No. The patch can be drawn
out into a long thin thread that winds through the whole region. Then its area is still the
same, but for a coarse observer it seems to fill everything. In this way statistical physics
can have both: a constant area and an approach to equilibrium.

**"With friction?"** Friction cannot be described by an energy function $H(q, p)$ of this
kind. The areas shrink, and all states end up at rest. Liouville's theorem is a statement
about systems *without* friction.

**"Why momentum, and not velocity?"** With a constant mass it is only a factor. In general,
for example in polar coordinates or in a magnetic field, only the momentum that is derived
from the Lagrangian gives equations of this simple form.

## Summary

- The state of a system with one degree of freedom is a vector
  $\mathbf{x} = q\thinspace \mathbf{e}_1 + p\thinspace \mathbf{e}_2$, and it moves by
  $\dot{\mathbf{x}} = I\thinspace \nabla H$, perpendicular to the slope of the energy.
- The lines of equal energy show all motions at once.
- With dual numbers, the energy as a generic function is all that a program needs.
- Areas in phase space are constant. The Poisson bracket is the area between two gradients.
- Euler's method increases areas, Runge–Kutta changes them slowly, leapfrog preserves them
  exactly.
- Phase space has areas, but no lengths and no angles.

## Exercises

1. Draw the phase portrait of a ball that is thrown straight up, with
   $H = \frac{p^2}{2m} + mgq$. Show that a square patch of states becomes a parallelogram of
   the same area.
   *Hint:* $p$ decreases at the same rate for all states, and $q$ depends linearly on $p$.

2. Find the period of a mass on a spring from the area. The curve with the energy $E$ is an
   ellipse. Show that its area is $A(E) = 2\pi E/\omega$ and that $dA/dE$ is the period.
   *Hint:* the half axes are the largest $q$ and the largest $p$. That $dA/dE$ is the period
   holds for every closed curve.

3. Write the energy of a particle in the double well $V(q) = \frac14 q^4 - \frac12 q^2$, and
   adapt `ch15_pendulum.rs`. Where are the points at rest? Which is unstable?
   *Hint:* `gradient` is zero at rest. The energy of the separatrix is that of the point in
   the middle.

4. Show that the symplectic Euler method, $p' = p + hF(q)$, then $q' = q + hp'$, preserves
   areas. How does it differ from the leapfrog method?
   *Hint:* two shears. Apply half a kick at the beginning and take it away at the end.

5. Compute $\lbrace f, g \rbrace$ for $f = \frac12(q^2 + p^2)$ and $g = qp$, and check that
   $\lbrace f, g \rbrace\thinspace I = \nabla f \wedge \nabla g$ with a program.
   *Hint:* `gradient(f, at).wedge(gradient(g, at))`. By hand, the result is $q^2 - p^2$.
