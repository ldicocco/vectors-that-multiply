# Chapter 12 · Symmetry and Conservation

Energy, momentum and angular momentum are conserved. In Newton's mechanics these are three
separate discoveries, each with its own proof. In 1918 Emmy Noether showed that they are
one. Whenever the action does not change under a continuous family of transformations,
something is conserved, and there is a recipe for finding out what.

The laws of physics are the same here as over there: momentum. The same in every direction:
angular momentum. The same today as tomorrow: energy. This chapter gives the recipe and uses
it with vectors and bivectors as parameters, so that a whole conserved vector or a whole
conserved plane comes out of a single calculation.

**In this chapter you will learn:**

- Noether's theorem for mechanics, with its proof;
- why translations give a vector and rotations a bivector;
- the two different symmetries of a spinning body;
- what remains of a conservation law when the symmetry is slightly broken;
- how much of a conservation law survives in a simulation, and why.

## The theorem

A transformation moves every position a little,
$\delta\mathbf{x} = \varepsilon\thinspace \mathbf{k}(\mathbf{x})$, where $\varepsilon$ is a small
number and $\mathbf{k}$ says in which direction. The velocities change accordingly, by
$\varepsilon\thinspace \dot{\mathbf{k}}$. If $L$ keeps its value to first order, for all positions
and velocities, we call the transformation a **symmetry** of the system.

> [!IMPORTANT]
> **Noether's theorem.** If $\delta\mathbf{x} = \varepsilon\thinspace \mathbf{k}(\mathbf{x})$ is a
> symmetry, then along every actual motion the number
> $\mathbf{p}\cdot\mathbf{k}(\mathbf{x})$ is constant, with the momentum
> $\mathbf{p} = \partial L/\partial\dot{\mathbf{x}}$.

The proof fits in one line. We differentiate by the time, and use the Euler–Lagrange
equation $\dot{\mathbf{p}} = \partial L/\partial\mathbf{x}$ in the first term:

$$
\frac{d}{dt}\thinspace (\mathbf{p}\cdot\mathbf{k}) = \frac{\partial L}{\partial\mathbf{x}}\cdot\mathbf{k} + \frac{\partial L}{\partial\dot{\mathbf{x}}}\cdot\dot{\mathbf{k}} = \frac{\delta L}{\varepsilon} = 0
$$

The two terms in the middle are exactly the change of $L$ under the transformation. If there
are several particles, there is a sum over all of them on both sides.

That is a short proof for a theorem of this fame. Noether's paper goes much further. It
covers fields, and transformations with functions as parameters, and that is where its
difficulty lies.

## Translations

Move everything by a constant vector: $\mathbf{k} = \mathbf{a}$. Velocities do not change,
and if the forces depend only on the distances between the particles, the potential energy
does not change either. So

$$
\sum_i \mathbf{p}_i\cdot\mathbf{a} = \mathbf{P}\cdot\mathbf{a}
$$

is constant. This holds for *every* $\mathbf{a}$. Then the vector $\mathbf{P}$ itself is
constant, the total momentum.

If the system is symmetric only for some directions, only the corresponding components
survive. Near the ground, moving everything sideways changes nothing, but moving it up costs
energy. The horizontal momentum of a ball is constant, and the vertical is not.

## Rotations

Turn everything in the plane $B$, a bivector. By Volume 1, Chapter 8, a small rotation moves
$\mathbf{x}$ by $\varepsilon\thinspace \mathbf{x}\rfloor B$. The conserved quantity is

$$
\mathbf{p}\cdot(\mathbf{x}\rfloor B) = B\cdot(\mathbf{x}\wedge\mathbf{p})
$$

On the right, we have moved the factors so that $B$ stands alone. (The dot between two
bivectors is again the positive product, `Bivector3::inner`.) If this is constant for every
plane $B$, then the bivector $\mathbf{x}\wedge\mathbf{p}$ is constant, the angular momentum.

Look at the pattern. The parameter of a translation is a vector, and the conserved quantity
is a vector. The parameter of a rotation is a bivector, and the conserved quantity is a
bivector. In general:

$$
\text{conserved number} = \text{parameter} \cdot \text{conserved quantity}
$$

Angular momentum is a plane *because* rotations happen in planes. This was the second claim
of Chapter 1. If one describes rotations by axes, the conserved quantity is an axis, too,
and the connection is still there. But in the plane, or in four dimensions, only the version
with bivectors works.

## Time

Moving in time is a little different, since the positions change along the motion itself:
$\mathbf{k} = \dot{\mathbf{x}}$. This does change $L$. If $L$ does not mention the time
explicitly, its change is just its own derivative, $\delta L = \varepsilon\thinspace \dot L$. The
line above then says

$$
\frac{d}{dt}\thinspace (\mathbf{p}\cdot\dot{\mathbf{x}}) = \dot L
$$

and so $\mathbf{p}\cdot\dot{\mathbf{x}} - L$ is constant. For $L = T - V$, this is $T + V$,
the energy. Chapter 15 calls it $H$.

> [!NOTE]
> The same trick helps with other transformations that change $L$ by the derivative of
> something. An example is going over to a moving observer, $\mathbf{k} = \mathbf{a}\thinspace t$.
> The conserved quantity is $\mathbf{P}\thinspace t - M\mathbf{X}$ with the total mass $M$ and the
> center of mass $\mathbf{X}$. That it is constant means that the center of mass moves in a
> straight line at constant speed.

## A body has two symmetries

A rotor can be multiplied from two sides, and for a rigid body these are two different
things.

**From the left**, $R \to e^{-\varepsilon B/2}R$, the rotation acts last, in space. The
whole body is turned, as if one looked at it from another side. Without outside forces, no
direction in space is special, and this is a symmetry for *every* body. The conserved
bivector is the angular momentum in space, $R\thinspace M\widetilde{R}$.

**From the right**, $R \to R\thinspace e^{-\varepsilon B/2}$, the rotation acts first, in the body's
own frame. The body is turned relative to itself, before it is put into its attitude. This
changes nothing only if the body looks the same afterwards. A wheel does when it is turned
about its axle, and a book does not. If two moments of inertia are equal, the rotation in
the plane $\mathbf{e} _{12}$ of the body is a symmetry, and the component of $M$ in this
plane is conserved. In Chapter 7 we found this component, $C\omega_3$, from Euler's
equations.

So a free body has three conserved components in space, whatever its shape. A symmetric body
has one more, in its own frame. With angles, both kinds of symmetry are shifts of some
angle, and which is which has to be remembered. With rotors, one can see it from the side on
which the factor stands.

## The hidden symmetry of an orbit

The eccentricity vector of Chapter 5 is conserved as well. Which symmetry does it belong to?
If we rotate an ellipse or move it, we do not find anything new.

The square root of Chapter 6 makes it visible. There, the orbit is an oscillator,
$U'' = -\omega^2U$ with $\omega^2 = -E/2$. For an oscillator, the energy
$U'\widetilde{U}' + \omega^2\thinspace U\widetilde{U}$ is constant. (The prime is the derivative by
the slow clock.) But more is true. Put *any* constant element $A$ in the middle:

$$
K_A = U'A\thinspace \widetilde{U}' + \omega^2\thinspace U A\thinspace \widetilde{U}
$$

The derivative is zero for the same reason as before, because $U''$ is a multiple of $U$. An
oscillator that swings with the same frequency in all four directions of its space has many
conserved quantities, one for each $A$. With $A = 1$ and the formulas of Chapter 6, one
finds $K_1 = \frac k2$. And with $A = \mathbf{e}_1$ (Exercise 4):

$$
K_{\mathbf{e}_1} = -\frac{k}{2}\thinspace \mathbf{e}
$$

The eccentricity vector is a kind of energy of the oscillator, measured in a direction. The
symmetry behind it exchanges the four directions of $U$ and mixes positions with velocities.
It is no transformation of positions alone, and so the theorem in the form above cannot find
it. Chapter 16 has the tools for transformations of this kind.

## Symmetry in a program

A simulation replaces the motion by steps. Do the conservation laws survive? The next
example lets three bodies attract each other. Two of them form a close pair, and the third
goes around both:

```rust
type Places = Many<Vector3, 3>;
type State = Motion<Places>;

const MASSES: [f64; 3] = [1.0, 0.8, 0.6];

/// The pairs of the three bodies.
const PAIRS: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];

/// The accelerations by mutual attraction.
fn attraction(Many(x): Places) -> Places {
    let mut acceleration = [Vector3::default(); 3];
    for (i, j) in PAIRS {
        let between = x[j] - x[i];
        let pull = between * between.length().powi(-3);
        acceleration[i] += pull * MASSES[j];
        acceleration[j] += pull * -MASSES[i];
    }
    Many(acceleration)
}

fn rate(state: State) -> State {
    Motion {
        position: state.velocity,
        velocity: attraction(state.position),
    }
}
```

It prints how much the conserved quantities have changed. A dash means that only rounding
errors are left:

```text
method          time    momentum   ang. momentum   energy
Runge-Kutta 4    100           -            2e-6     2e-6
Runge-Kutta 4    200           -            3e-6     5e-6
Runge-Kutta 4    300           -            5e-6     7e-6
Runge-Kutta 4    400           -            6e-6     9e-6
leapfrog         100           -               -     8e-5
leapfrog         200           -               -     3e-5
leapfrog         300           -               -     1e-4
leapfrog         400           -               -     8e-5
```

The three columns have three different explanations.

**The momentum** is conserved by both methods. The forces come in pairs that cancel in every
evaluation, so they cancel in every sum of evaluations. This holds for all methods that only
add up rates.

**The angular momentum** is conserved by leapfrog and not by Runge–Kutta. It is a product of
position and momentum, and a sum of rates does not respect products. In a leapfrog step,
only one of the two factors changes at a time. During a drift, $\mathbf{x}$ changes by a
multiple of $\mathbf{p}$. During a kick, the $\mathbf{p}_i$ change by vectors along the
connecting lines. In the outer product, both drop out.

**The energy** is conserved by neither. With leapfrog the error goes up and down, and with
Runge–Kutta it grows.

Behind the second point stands Noether's theorem again, for steps instead of continuous
time. The leapfrog method follows from an action, the sum of Chapter 9. If this *sum* does
not change when all points are rotated, then its motions conserve a bivector, exactly. The
proof is the same as above, with differences in place of derivatives. The energy is
different. Its symmetry is a shift in time by an arbitrarily small amount, and a program
with steps does not have it.

> [!TIP]
> Turn this around, and you have a method for constructing integrators. Write down an
> approximate action that has the symmetries that you care about. The integrator that
> follows from it conserves the corresponding quantities, for every size of the step.

## At work: a flattened planet

The Earth is not a ball. Its rotation makes its radius 21 km larger at the equator than at
the poles. The bulge pulls at satellites:

```rust
/// The Earth: attraction in km³/s², radius at the equator in km, flatness of its field.
const GRAVITY: f64 = 398_600.4;
const RADIUS: f64 = 6378.1;
const J2: f64 = 1.0826e-3;

/// The potential energy per mass depends on the distance and on the height above the
/// plane of the equator, but not on the direction in that plane.
fn acceleration(x: Vector3) -> Vector3 {
    let r = x.length();
    let bulge = 1.5 * J2 * GRAVITY * RADIUS.powi(2) / r.powi(5);
    let height = x.dot(Vector3::E3) / r;
    x * (-GRAVITY / r.powi(3)) + x * (bulge * (5.0 * height * height - 1.0))
        - Vector3::E3 * (2.0 * bulge * height * r)
}
```

Which conservation laws are left? The field does not change if we turn everything in the
plane of the equator, $\mathbf{e} _{12}$. In any other plane it does. So only the number
$\mathbf{e} _{12}\cdot h$ is conserved, one of three components. The example puts a satellite
on the orbit of the International Space Station, 400 km up and inclined by 51.6 degrees:

```text
day    part of h in e12    rest of h    turned by
  0         32286.0255      40734.8       0.000°
  1         32286.0255      40717.8      -5.001°
  2         32286.0254      40686.5     -10.029°
  3         32286.0254      40677.4     -15.080°
  4         32286.0254      40701.0     -20.122°
```

The first component is constant to eight digits. The size of the rest is almost constant,
too, but not quite: it varies by a tenth of a percent. And its *direction* turns by 5
degrees per day.

![The plane of an orbit around a flattened planet keeps its tilt and slowly turns backward about the axis of the planet.](../images/ch12-node.svg)

The plane of the orbit keeps its tilt and turns about the axis of the Earth, like the axis
of a top. The torque of the bulge would like to pull the orbit into the plane of the
equator. Instead, the plane moves sideways. The symmetry explains a part of this without any
calculation: the change of $h$ has no part in $\mathbf{e} _{12}$. That the size of the rest
stays almost the same as well, so that the plane keeps its tilt, is a result of the average
over a revolution.

How fast the plane turns is a small calculation with averages, as for the perihelion in
Chapter 5. For a circular orbit with the radius $r$ and the inclination $i$, the result is
$-\frac32\thinspace J_2\thinspace (R/r)^2\thinspace n\cos i$, where $n$ is the angular speed of the satellite:

```text
formula: -5.002° per day
```

Engineers make use of this. For an inclination a little above 90 degrees, the cosine is
negative, and the plane turns *forward*. At about 98 degrees and the right height, it turns
by exactly 360 degrees per year. Such an orbit always has the same position relative to the
Sun, and the satellite crosses each place at the same time of day. Most satellites that
photograph the Earth use it.

**For computer science:** a conserved quantity is a test that costs nothing. If a program
for this satellite printed a changing $\mathbf{e} _{12}\cdot h$, there would be an error in
the formula for the bulge, and one would know it without having any reference to compare
with. Look for the symmetries of your problem before you write the tests.

## Common confusions

**"Every conserved quantity comes from a symmetry of space."** The eccentricity vector is a
counterexample. Its symmetry mixes positions and velocities.

**"A symmetric system has symmetric motions."** The Sun attracts equally in all directions,
and comets move on ellipses that are anything but round. The symmetry says that a rotated
motion is again a possible motion. It gives a constant, not a circle.

**"The motion of a body is symmetric under turns in its own frame."** Only if its inertia
is. The two sides of the rotor are not interchangeable.

**"A method that conserves energy must be good."** One can force any method to conserve the
energy, by correcting the speed after each step. Then it conserves the energy, and may
violate everything else.

## Summary

- If $\delta\mathbf{x} = \varepsilon\thinspace \mathbf{k}$ does not change $L$, then
  $\mathbf{p}\cdot\mathbf{k}$ is constant.
- Translations are described by a vector and give a conserved vector. Rotations are
  described by a bivector and give a conserved bivector.
- If $L$ does not mention the time, the energy $\mathbf{p}\cdot\dot{\mathbf{x}} - L$ is
  constant.
- For a rotor, a factor on the left is a rotation in space, and a factor on the right a
  rotation in the body.
- If a symmetry is broken except for one plane, one component of the angular momentum
  remains.
- Leapfrog has the conservation laws of the symmetries of its own action. Runge–Kutta
  conserves only sums.

## Exercises

1. A particle moves in the potential $V = mgz$. List the translations and rotations that are
   symmetries, and the conserved quantities. *Hint:* which plane is perpendicular to the
   vertical direction?

2. A charge moves on a helix-shaped wire. Neither a translation along the axis nor a
   rotation around it is a symmetry. But a combination is. What is conserved?
   *Hint:* $\mathbf{k} = \mathbf{x}\rfloor B + c\thinspace \mathbf{e}_3$. It is a screw, as in
   Chapter 8.

3. Prove Noether's theorem for the sum
   $S = \sum_k L(\mathbf{q}_k, (\mathbf{q} _{k+1} - \mathbf{q}_k)/h)\thinspace h$.
   *Hint:* use $\frac1h(\mathbf{p}_k - \mathbf{p} _{k-1}) = \partial L/\partial\mathbf{q}$
   from Chapter 9, and show that $\mathbf{p} _{k-1}\cdot\mathbf{k}(\mathbf{q}_k)$ does not
   change from step to step.

4. Show that
   $U'\mathbf{e}_1\widetilde{U}' + \omega^2\thinspace U\mathbf{e}_1\widetilde{U} = -\frac k2\thinspace \mathbf{e}$.
   *Hint:* insert $U' = \frac12\mathbf{v}U\mathbf{e}_1$. The first term becomes
   $\frac14\thinspace \mathbf{v}\thinspace \mathbf{x}\thinspace \mathbf{v}$. Then write $h\mathbf{v}$ with
   $h = \mathbf{x}\wedge\mathbf{v}$ as
   $\mathbf{x}\thinspace v^2 - (\mathbf{x}\cdot\mathbf{v})\thinspace \mathbf{v}$.

5. At which inclination does the plane of an orbit at a height of 700 km turn by 360 degrees
   per year? Test it with `ch12_broken`.
   *Hint:* the plane has to turn by 0.9856 degrees per day.

6. Put the three bodies of `ch12_noether` into a uniform field, by adding a constant to all
   accelerations. Which quantities are still conserved? Predict first, then try.
   *Hint:* one direction is special now. What about rotations about a vertical axis?
