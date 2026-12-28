# Chapter 17 · Integrators That Keep the Area

Chapter 3 ended with a mystery. The leapfrog method is less accurate than Runge–Kutta at
every step, and still its energy error stays bounded for as long as anyone has cared to
compute, while the better method slowly drifts away.

The solution is a change of perspective. Leapfrog is not a good approximation of the given
problem that happens to behave well. It is an (almost) *exact* solution of a slightly
different problem, with a slightly different energy, and that energy it conserves.

**In this chapter you will learn:**

- why kicks and drifts preserve areas exactly;
- how to join steps to methods of higher order, and why one of the steps goes backward;
- what a shadow energy is and how to measure it;
- what you lose when you change the length of the step;
- how to follow the outer planets for a hundred thousand years.

## Two shears

Let the energy be a sum of two parts, one that depends only on the momenta and one that
depends only on the positions:

$$
H = T(p) + V(q)
$$

As a whole, the motion is complicated. But each part *alone* is trivial. If there were only
$V$, the positions would stand still, since $\dot q = \partial V/\partial p = 0$, and the
momenta would change at a constant rate. That is a kick. If there were only $T$, the momenta
would be constant, and the positions would move evenly. That is a drift.

So a leapfrog step is not a clumsy approximation of a flow. It is a chain of *exact* flows:
the exact motion under $\frac12V$, then under $T$, then under $\frac12V$, each for the time
$h$. Every exact motion of a Hamiltonian system is symplectic, as we have seen in Chapter 16.
It preserves $J$, the sum of the areas. If each link of a chain preserves $J$, the chain
does. In the phase plane of a single degree of freedom you can see it with your eyes: kicks
and drifts are shears, and a shear does not change areas.

This holds for every length of the step, large or small. Accuracy is another matter.

## The same idea for a body

The splitting does not have to be into $T$ and $V$. In Chapter 11 the energy of a rigid body
was a sum of three parts, one for each principal plane, and the motion under each part alone
was a plain rotation. `free_step` chains five of them. In Chapter 8, the energy of a body
that turns and flies was a sum of four parts.

The recipe is always the same. *Split the energy into parts whose motions you can solve
exactly, and chain them.* The result inherits everything that all of the partial motions
have in common: they preserve $J$, they preserve the angular momentum if each of them does,
and they keep a rotor a rotor.

## Symmetric chains

The simplest chain is one kick and one drift. It is symplectic, and its order is 1, like
Euler's. Half a kick, a drift and half a kick have the order 2. Why does the symmetry
matter?

The second chain is a palindrome. If we go one step forward and then one step with $-h$
backward, each link cancels its mirror image, and we are back at the start, exactly. The
error of a step can be written as a series in $h$, beginning with $h^2, h^3, \ldots$ for a
general method of order 1. In a method that undoes itself, the terms with even powers must
vanish, because they would have the same sign in both directions and could not cancel. So
the first error of a symmetric step is a term with $h^3$, and the method has the order 2.

In 1990 Haruo Yoshida found a simple way to go on. Take three leapfrog steps of different
lengths, $w_1h$, $w_0h$ and $w_1h$. The chain is again a palindrome. The three lengths must
add up to $h$, and the errors with $h^3$ must cancel:

$$
2w_1 + w_0 = 1, \qquad 2w_1^3 + w_0^3 = 0
$$

The solution is

$$
w_1 = \frac{1}{2 - \sqrt[3]{2}} \approx 1.3512, \qquad w_0 = 1 - 2w_1 \approx -1.7024
$$

and since the terms with $h^4$ vanish by symmetry, the method has the order 4:

```rust
/// Three steps of a symmetric second-order method that make one of fourth order
/// (Yoshida 1990). The middle step goes backward in time.
pub fn fourth_order_step<S>(state: S, dt: f64, step: impl Fn(S, f64) -> S) -> S {
    let outer = 1.0 / (2.0 - 2.0_f64.cbrt());
    let inner = 1.0 - 2.0 * outer;
    [outer, inner, outer]
        .into_iter()
        .fold(state, |state, part| step(state, part * dt))
}
```

The middle step is negative. The method goes forward, back in time, and forward again. That
looks absurd, but it cannot be avoided: the second equation has no solution with three
positive numbers. One can prove that every method of this kind with an order above 2 has to
step backward somewhere.

The function takes the second-order step as an argument, so it works for planets, for
`RigidBody::free_step`, and for everything else that is symmetric.

## The shadow

Now we know that the area is preserved. But why does the *energy* not drift?

Let us look at the simplest case, a weight on a spring, $H = \frac12(p^2 + q^2)$. One
leapfrog step is a linear map, and for it everything can be calculated. The result (Exercise 2)
is that the quantity

$$
p^2 + \left(1 - \frac{h^2}{4}\right)q^2
$$

does not change at all. No approximation is involved. The state moves on an ellipse instead
of a circle, and it stays on this ellipse forever:

![The states of a weight on a spring, computed by leapfrog with large steps, lie on an ellipse. The exact motion follows a circle.](../images/ch17-shadow.svg)

The method conserves an energy. It is not the energy of our spring, but that of a slightly
softer one. If one measures the wrong one, it appears to oscillate. That is what we saw in
Chapter 3: an error that goes up and down, and does not grow. For $h > 2$ the factor becomes
negative, the ellipse opens to a hyperbola, and the method explodes.

For other systems there is a similar quantity, the **shadow energy**. For $T = \frac12p^2$
and a leapfrog step with half kick, drift, half kick,

$$
\widetilde H = H + h^2\left(\frac{p^2\thinspace V''(q)}{12} - \frac{V'(q)^2}{24}\right) + \ldots
$$

where the dots stand for terms with $h^4$ and higher powers. We can test it with a pendulum:

```rust
/// The state of a pendulum: its angle and the rate of the angle.
type State = Motion<f64>;

fn acceleration(angle: f64) -> f64 {
    -angle.sin()
}

fn energy(state: State) -> f64 {
    state.velocity.powi(2) / 2.0 - state.position.cos()
}

/// The energy that a leapfrog step of the length `h` conserves, up to terms with `h⁴`.
fn shadow(state: State, h: f64) -> f64 {
    let (sin, cos) = state.position.sin_cos();
    let correction = state.velocity.powi(2) * cos / 12.0 - sin * sin / 24.0;
    energy(state) + h * h * correction
}
```

```text
step    change of the energy    change of the shadow energy
0.4                   4.4e-2                         1.5e-3
0.2                   1.1e-2                         9.2e-5
0.1                   2.7e-3                         5.7e-6
0.05                  6.8e-4                         3.6e-7
```

If the step is halved, the change of the true energy becomes 4 times smaller, as expected
for a method of order 2. The change of the shadow energy becomes 16 times smaller. Our
formula for $\widetilde H$ stops at $h^2$, and what we see is the missing term with $h^4$.

Where do the corrections come from? They are Poisson brackets of $T$ and $V$. You know the
same effect from rotations: the product of two rotors, $e^Ae^B$, is not $e^{A+B}$. In the
first order, the difference is the commutator of $A$ and $B$. Here, flows take the place of
rotors and brackets take the place of commutators. If the flows of $T$ and $V$ commuted, the
splitting would be exact.

> [!NOTE]
> Does the series for $\widetilde H$ go on forever? In general it does not converge. If one
> stops at the best place, a tiny drift remains, which is smaller than any power of $h$. It
> has been proved that the energy error stays bounded for times that grow exponentially with
> $1/h$. For practical purposes this is forever. For chaotic motion and large steps it is
> not, and Chapter 19 shows such cases.

## Steps of different length

A comet is slow for years and fast for days. Everybody has the idea to make the steps longer
where little happens. For Runge–Kutta this is standard. With leapfrog, this is the result
for the pendulum, once with equal steps, and once with steps that are shorter when the
pendulum is fast:

```rust
/// Follows the pendulum with steps whose length depends on the state.
fn after(time: f64, length: impl Fn(State) -> f64) -> State {
    let (mut state, mut now) = (START, 0.0);
    while now < time {
        let h = length(state);
        state = state.leapfrog(h, acceleration);
        now += h;
    }
    state
}
```

```text
error of the energy   equal steps   steps that depend on the state
after    100                 2e-5          1e-2
after   1000                 6e-4          1e-1
after  10000                 4e-4           1e0
```

The protection is gone. The reason is the shadow: it depends on $h$. If $h$ changes with the
state, there is a different shadow at each step, and nothing keeps them together. Each step
still preserves its own area, if $h$ is taken as fixed. But the map as a whole, with $h$ as
a function of the state, does not.

There are remedies, and all of them follow the same principle: the *rule* must have a
structure, not only the step.

- Change the clock, as in Chapter 6. The steps are equal in the new time $s$ and unequal in
  $t$.
- Use different but *fixed* steps for different parts of the force. In a molecule, stiff
  bonds get a small step and slow forces between distant atoms a large one.
- Choose the length of the step in a way that is symmetric in time, for example from the
  states before *and* after the step.

## Rounding

A simulation over millions of steps has another enemy. Each addition cuts off the digits
that do not fit. In Chapter 3, ten million additions of 0.1 were wrong in the fourth
decimal.

The lost part can be computed, and added the next time:

```rust
/// A sum that remembers what rounding has cut off.
#[derive(Clone, Copy, Debug, Default)]
struct Compensated {
    sum: f64,
    lost: f64,
}

impl Compensated {
    fn add(self, x: f64) -> Self {
        let x = x + self.lost;
        let sum = self.sum + x;
        // What of `x` has arrived in the sum? The rest is kept for the next time.
        Self {
            sum,
            lost: x - (sum - self.sum),
        }
    }
}
```

```text
ten million times 0.1: 999999.999839, compensated 1000000.000000
```

This **compensated summation**, found by William Kahan, costs three more additions. In
programs for the solar system over billions of years, it is used for the positions and
velocities. For our examples the error of the method is much larger than that of the
rounding, and it is not worth the trouble.

> [!WARNING]
> Mathematically, the variable `lost` is always zero. A compiler that is allowed to reorder
> additions would remove it. In Rust it is safe. In other languages, look for an option
> called "fast math" and switch it off.

## At work: the outer planets

Is the solar system stable? Newton doubted it, and thought that God had to correct the
orbits now and then. We put the Sun and the four large planets into a program, with real
data:

```rust
/// Distances in astronomical units, times in days, masses relative to the Sun.
const GRAVITY: f64 = 2.959_122_082_86e-4;

/// Mass, position and velocity on September 5, 1994, from Hairer, Lubich and Wanner,
/// "Geometric Numerical Integration", Section I.2. The mass of the Sun includes the
/// inner planets.
const BODIES: [(f64, [f64; 3], [f64; 3]); 5] = [
    (1.000_005_976_82, [0.0; 3], [0.0; 3]),
    (
        0.000_954_786_104_043,
        [-3.502_365_3, -3.816_984_7, -1.550_796_3],
        [0.005_654_29, -0.004_124_90, -0.001_905_89],
    ),
    (
        0.000_285_583_733_151,
        [9.075_531_4, -3.045_835_3, -1.648_370_8],
        [0.001_683_18, 0.004_835_25, 0.001_924_62],
    ),
    (
        0.000_043_727_316_454_6,
        [8.310_142_0, -16.290_108_6, -7.252_127_8],
        [0.003_541_78, 0.001_371_02, 0.000_550_29],
    ),
    (
        0.000_051_775_913_844_9,
        [11.470_766_6, -25.729_482_9, -10.816_945_6],
        [0.002_889_30, 0.001_145_27, 0.000_396_77],
    ),
];
const NAMES: [&str; 5] = ["Sun", "Jupiter", "Saturn", "Uranus", "Neptune"];
```

One should never trust copied numbers. A first check calculates the half axes of the orbits,
with the formula of Chapter 5. They should be 5.2, 9.5, 19.2 and 30.1 times the distance of
the Earth from the Sun:

```text
half axes at the start
Jupiter    5.20
Saturn     9.54
Uranus    19.27
Neptune   30.21
```

(The numbers differ slightly from those in tables, since the planets disturb each other and
the Sun moves as well.) Now three methods, each with 96 evaluations of the forces in 2000
days. For leapfrog this means a step of three weeks, for the fourth-order method two months,
and for Runge–Kutta twelve weeks. (Leapfrog can use the force at the end of a step again at
the beginning of the next one, so we count one per step. Our function calculates it twice,
for simplicity.)

```rust
fn leapfrog(state: State, dt: f64) -> State {
    state.leapfrog(dt, attraction)
}

fn rate(state: State) -> State {
    Motion {
        position: state.velocity,
        velocity: attraction(state.position),
    }
}

/// A method with its name, and a function that calculates the next 2000 days.
type Method = (&'static str, fn(State) -> State);

/// Each needs 96 forces for this, if the last one of a leapfrog step is used again.
const METHODS: [Method; 3] = [
    ("leapfrog", |state| {
        (0..96).fold(state, |s, _| leapfrog(s, 2_000.0 / 96.0))
    }),
    ("fourth order", |state| {
        (0..32).fold(state, |s, _| fourth_order_step(s, 2_000.0 / 32.0, leapfrog))
    }),
    ("Runge-Kutta 4", |state| {
        (0..24).fold(state, |s, _| rk4_step(s, 2_000.0 / 24.0, rate))
    }),
];
```

```text
largest relative error of the energy within a number of years
method           100    1000   10000   100000    half axis of Jupiter
leapfrog        4e-5    4e-5    4e-5    4e-5     5.20
fourth order    6e-6    6e-6    6e-6    7e-6     5.20
Runge-Kutta 4   3e-5    3e-4    4e-3    4e-2     4.94
```

The first century decides nothing. All methods have small errors, and Runge–Kutta is even a
little better than leapfrog. After a thousand years it is ten times worse, and from then on,
its error grows in proportion to the time. After a hundred thousand years, Jupiter has come
closer to the Sun by a quarter of the distance between Earth and Sun. That is not physics.
It is the method.

The two others have the same error after a century and after a thousand centuries. The one
of order 4 wins, by a factor of 6.

Simulations of this kind, over billions of years, have shown that the large planets are
stable and the small ones not quite. Mercury has a chance of about one percent to be thrown
off its orbit within the next five billion years. That can only be found with methods whose
own errors do not grow.

**For computer science:** an integrator is an approximation, and there are always several
things that one can approximate. Runge–Kutta approximates the *solution* as well as
possible. Leapfrog approximates the solution worse and preserves the *structure* exactly.
This choice exists in many places. An image filter can be accurate, or preserve the total
brightness. A simplification of a triangle mesh can stay close to the shape, or keep it
closed. Ask which property a later step depends on, and make this one exact.

## Common confusions

**"Symplectic methods are more accurate."** They are not. For a short time, a good method of
order 4 is better. Symplectic methods have errors that do not accumulate in the energy. The
position along the orbit still gets an error that grows in proportion to the time.

**"They conserve the energy."** They conserve another one, nearly. And that is better than
conserving the right energy by force while disturbing the areas.

**"Any method that conserves areas has a shadow."** For one step size, yes. As soon as the
step depends on the state, no.

**"Friction can be added as an extra kick."** It can, and leapfrog remains a reasonable
method. But with friction, areas shrink in nature as well, and the special virtue has lost
its object.

## Summary

- Kick and drift are exact motions under parts of the energy. Every chain of exact motions
  preserves $J$.
- Symmetric chains have even order. Three leapfrog steps, the middle one backward, give
  order 4.
- Leapfrog follows a shadow energy $\widetilde H$ that differs from $H$ by terms with $h^2$.
  That is why the error of the energy stays bounded.
- If the length of the step depends on the state, the shadow is lost.
- Compensated summation removes rounding errors in long sums.
- For a hundred thousand years of the solar system, a simple symplectic method beats
  Runge–Kutta by a factor of a thousand.

## Exercises

1. Write the leapfrog step for the spring, $V = \frac12q^2$, as a linear map of $(q, p)$.
   Show that its determinant is 1.
   *Hint:* multiply the three shears.

2. Show that this map conserves $p^2 + (1 - h^2/4)\thinspace q^2$.
   *Hint:* insert $q' = (1 - \frac{h^2}{2})q + hp$ and
   $p' = (1 - \frac{h^2}{2})p - h(1 - \frac{h^2}{4})q$.

3. Exchange kicks and drifts: half a drift, a kick, half a drift. What is the conserved
   quantity for the spring now?
   *Hint:* exchange the roles of $q$ and $p$.

4. Test the order of `fourth_order_step` with the program `ch03_order`. How does its error
   compare with Runge–Kutta for the same number of forces?
   *Hint:* it is larger, by a factor of about ten. The large steps inside have a price.

5. Construct a method of order 6 from three steps of order 4.
   *Hint:* now the terms with $h^5$ have to cancel: $2w_1^5 + w_0^5 = 0$.

6. Give Jupiter ten times its mass in `ch17_outer_planets`, and follow Saturn's half axis.
   How large may the mass be until Saturn leaves the system within ten thousand years?
   *Hint:* print `half_axis(state, 2)`. A negative value means that the planet is no longer
   bound.
