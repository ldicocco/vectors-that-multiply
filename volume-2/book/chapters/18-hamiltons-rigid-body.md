# Chapter 18 · Hamilton's Rigid Body

A spinning body has three degrees of freedom, and so a phase space of six dimensions:
attitude and angular momentum. For a free body, however, the equation
$\dot M = \Omega\times M$ mentions only the momentum. Three numbers, an equation of motion,
a conserved energy: it looks like a small Hamiltonian system of its own.

It is one, but of a new kind. Three is odd, so there are no pairs of positions and momenta.
What survives is the bracket, and it turns out to be the simplest one we could write down
for bivectors. This is where the geometric product pays for itself in Hamiltonian mechanics.

**In this chapter you will learn:**

- how a bracket can exist without positions and momenta;
- why the size of the angular momentum is conserved, whatever the energy is;
- how to split the motion of a body into plain rotations;
- how gravity enters, and how a program for a top is built;
- how fast a top must spin to stay upright.

## A bracket for bivectors

In Chapter 16, the energy moved the state by $\dot f = \lbrace f, H\rbrace$. We look for a
bracket that does the same for the angular momentum $M$ of a body, in the body's own frame.

Let $f(M)$ be some function of the momentum, for example one of its components. Its slopes
with respect to the three components form a bivector $\nabla f$, measured with the positive
product of bivectors. So a small change $dM$ changes $f$ by $\nabla f\cdot dM$. The energy
is $H = \frac12\thinspace M\cdot\mathcal{I}^{-1}(M)$, and its slope is

$$
\nabla H = \mathcal{I}^{-1}(M) = \Omega
$$

The rate of turning *is* the gradient of the energy. This is Hamilton's first equation,
$\dot q = \partial H/\partial p$, in its version for a body. Now we insert Euler's equation
into the change of $f$:

$$
\dot f = \nabla f\cdot\dot M = \nabla f\cdot(\Omega\times M) = \nabla f\cdot(\nabla H\times M)
$$

In such a product of three bivectors, the factors can be rotated in a circle, because it is
a scalar part. We rotate $M$ to the front:

$$
\dot f = M\cdot(\nabla f\times\nabla H)
$$

This has the form $\lbrace f, H\rbrace$ that we were looking for. We have found a bracket
for functions of a bivector:

$$
\lbrace f, g\rbrace(M) = M\cdot(\nabla f\times\nabla g)
$$

Read it aloud: take the slopes of both functions, form their commutator product, and measure
it with the momentum. It is antisymmetric, because the commutator product is. It satisfies
the product rule in $f$ and $g$, and also Jacobi's identity, since commutators do.
Everything that one expects of a Poisson bracket holds. But nowhere are there pairs of
positions and momenta. In the literature it is called a *Lie–Poisson bracket*.

```rust
/// The bracket of two functions of the angular momentum in a body's own frame,
/// `{f, g}(M) = M · (∇f × ∇g)`.
///
/// The functions take the components of `M` in the planes `e23`, `e31` and `e12`.
pub fn body_bracket(
    f: impl Fn([Dual; 3]) -> Dual,
    g: impl Fn([Dual; 3]) -> Dual,
    at: Bivector3,
) -> f64 {
    let coordinates = [at.yz, at.zx, at.xy];
    let [f, g] = [partials(f, coordinates), partials(g, coordinates)]
        .map(|[yz, zx, xy]| Bivector3::new(yz, zx, xy));
    at.inner(f.commutator(g))
}
```

The example prints the table for the three components, for the size of the momentum and for
the energy:

```text
M = 0.50 e23 + 2.00 e31 + 1.00 e12

{f, g}    M23    M31    M12   |M|²      H
M23      0.00  -1.00   2.00   0.00  -0.33
M31      1.00   0.00  -0.50   0.00   0.33
M12     -2.00   0.50   0.00   0.00  -0.50
|M|²     0.00   0.00   0.00   0.00   0.00
H        0.33  -0.33   0.50   0.00   0.00
```

- $\lbrace M _{23}, M _{31}\rbrace = -1.00$, which is $-M _{12}$. The brackets of the
  components are again components, as for any momentum of a rotation.
- The last column is $\Omega\times M$, component by component. Compare it with the direct
  calculation:

```text
Ω × M = -0.33 e23 + 0.33 e31 - 0.50 e12
```

> [!IMPORTANT]
> In Chapter 16, the components of the angular momentum in *space* had the brackets
> $\lbrace L _{23}, L _{31}\rbrace = +L _{12}$. For the components in the *body*, the sign is
> the opposite one. This has confused generations of students, and the cause is simple.
> Rotations of space multiply the rotor from the left, and rotations in the body from the
> right (Chapter 12). Reversing the order of two factors changes the sign of their
> commutator.

The same construction works for the bivectors of every algebra. In the plane, all bivectors
commute, the bracket is zero, and a free wheel keeps its momentum. In $\mathcal{G}(3,0,1)$
the positive product does not see the planes with $\mathbf{e}_0$. With the join of Chapter 8
in its place, $\lbrace f, g\rbrace(P) = (\nabla f\times\nabla g)\vee P$, one gets the
equation for a body that turns and flies.

## What no energy can change

The row and the column of $\lVert M\rVert^2$ contain only zeros. This is no property of the
energy that we have chosen. The slope of $\frac12\thinspace M\cdot M$ is $M$ itself, and therefore

$$
\lbrace\tfrac12\thinspace M\cdot M,\enspace  g\rbrace = M\cdot(M\times\nabla g) = \nabla g\cdot(M\times M) = 0
$$

for *every* function $g$. The example tries it with an arbitrary one:

```text
bracket of |M|² with an arbitrary function: 0.000000
```

A quantity whose bracket with everything vanishes is called a **Casimir**. In the phase
spaces of Chapter 16 there are none except constants. Here there is one, and it organizes
everything. The momentum moves on a sphere of constant size, whatever the energy may be.
Different energies only choose different curves on the sphere.

On one sphere, two dimensions are left, and two is even. There we have a phase space in the
sense of Chapter 15, with an area (the ordinary area on the sphere), with contour lines of
the energy, and with a flow along them that preserves the area. So the figure of Chapter 7,
with its closed curves and the two that cross, is a phase portrait. It has two stable points
for each stable axis, and a separatrix through the middle axis.

And the metric that we had to excuse in Chapter 16? Here it is at home. The points of this
phase space are bivectors of ordinary space, and their lengths and angles are the ones that
a ruler measures.

## Splitting the energy

The energy of a free body is a sum of three parts:

$$
H = \frac{M_{23}^2}{2I_1} + \frac{M_{31}^2}{2I_2} + \frac{M_{12}^2}{2I_3}
$$

Suppose that only the first part existed. Then the rate would be
$\Omega = (M _{23}/I_1)\thinspace \mathbf{e} _{23}$. The component $M _{23}$ has the bracket zero with
itself, so it is constant, and the rate is constant, too. The motion is a plain rotation in
the plane $\mathbf{e} _{23}$, and a single rotor solves it exactly.

By the recipe of Chapter 17, we chain the three exact motions in a symmetric order. This is
`RigidBody::free_step`, which you have seen in Chapter 11. Now its properties are explained:

- Each part is a rotation of the frame under a momentum that is fixed in space. So
  $RM\widetilde{R}$ is conserved, up to rounding.
- Each part is the exact motion of a Hamiltonian system. So areas on the sphere are
  preserved, and there is a shadow energy. The error of the energy stays bounded.
- The chain is a palindrome, so the order is 2, and `fourth_order_step` makes it 4.

The kinetic energy of a body is not of the form $T(p) + V(q)$, because the inertia is
constant in the body but the momentum is constant in space. Leapfrog in its simple form does
not work here. The splitting into planes takes its place.

## The heavy top

Now we add gravity. A top stands on its tip. Its center of mass is at a distance $l$ from
the tip, in the direction of the unit vector $\mathbf{a}$ of the body. The torque depends on
where "up" is, as seen from the body:

$$
\mathbf{u} = \widetilde{R}\thinspace \mathbf{e}_3R
$$

From Chapter 11 we know the equation for the momentum. The one for $\mathbf{u}$ says that a
fixed direction seems to turn backward if one turns oneself:

$$
\dot M = \Omega\times M + mgl\enspace \mathbf{u}\wedge\mathbf{a}, \qquad \dot{\mathbf{u}} = -\thinspace \mathbf{u}\rfloor\Omega
$$

This is a closed system for six numbers. The attitude itself is not needed, only the
direction of the vertical, since gravity does not care if the whole experiment is turned
about the vertical. There is a larger bracket for functions of $M$ and $\mathbf{u}$, and it
has two Casimirs. One is the length of $\mathbf{u}$, which is always 1. The other one is the
part of the angular momentum in the horizontal plane, $M\cdot(I\mathbf{u})$. The energy,

$$
H = \tfrac12\thinspace M\cdot\Omega + mgl\enspace \mathbf{u}\cdot\mathbf{a}
$$

is conserved as well.

What does the splitting look like? One more part has been added, the potential energy, and
it depends only on the attitude. Its exact motion is a kick: the attitude stands still, and
the momentum changes at a constant rate. So a step is half a kick, a free rotation and half
a kick:

```rust
impl RigidBody {
    /// A torque, given in the body's frame, acts for a time `dt`.
    pub fn kick(self, torque: Bivector3, dt: f64) -> Self {
        Self {
            momentum: self.momentum + torque * dt,
            ..self
        }
    }

    /// One step under a torque that depends on the attitude: half a kick, free
    /// rotation, half a kick.
    pub fn step(self, dt: f64, torque: impl Fn(Rotor3) -> Bivector3) -> Self {
        let half = dt / 2.0;
        let turned = self.kick(torque(self.attitude), half).free_step(dt);
        turned.kick(torque(turned.attitude), half)
    }
}
```

In space, the torque is a vertical plane, $\mathbf{e}_3\wedge(\ldots)$. It has no part in
the horizontal plane, and the free rotation does not change the momentum in space at all. So
the second Casimir is conserved exactly, too.

![A fast top does not fall. Its torque pushes the axis sideways, and the axis goes around the vertical.](../images/ch18-top.svg)

### Why it does not fall

A top at rest falls over, and a spinning one does not. The torque explains it. It is the
vertical plane that contains the axis, and it adds to the angular momentum. If the top does
not spin, there is only this contribution, and the top turns in the plane of the torque: it
falls. If it spins fast, there is already a large momentum, almost in the plane
perpendicular to the axis. Adding a small bivector in a *different* plane does not make it
larger. It tilts the plane. The axis moves sideways, at right angles to the direction in
which it would fall.

This is the same mechanism by which the orbit around a flattened planet turned in Chapter 12.
There, too, a torque tried to tilt a plane, and the plane moved sideways instead.

## At work: ten thousand turns of a top

For the comparison, the example also contains a general integrator. It treats the components
of rotor and momentum as plain numbers, uses the method of Runge and Kutta, and normalizes
the rotor after each step. Both methods get the same number of evaluations of the torque.
The column `momentum` is about the part in the horizontal plane, which the weight does not
change. `ok` means that the error is below $10^{-9}$:

```text
largest errors      splitting              Runge-Kutta 4
     time       energy  momentum        energy  momentum
       10         2e-3        ok          2e-3      5e-3
      100         2e-3        ok          2e-2      5e-2
     1000         2e-3        ok          2e-1      5e-1
    10000         2e-3        ok           1e0       4e0
```

The pattern is the same as for the planets. In the beginning both methods are equally good.
The splitting method stays where it is. The general method loses energy and momentum in
proportion to the time, until the numbers have nothing to do with the top any more. (At the
end, its error is half of the energy that would lift the center of mass from the lowest to
the highest point.) Of course one can choose a smaller step. But whoever simulates a
gyroscope for a day needs a method whose errors do not add up.

Now an experiment. A top that stands almost upright can "sleep": it seems to stand still,
and only the pattern on it shows that it spins. When friction slows it down, there is a
moment when it wakes up and begins to wobble. The theory says that the upright position is
stable if

$$
(C\omega)^2 > 4\thinspace mgl\thinspace A
$$

where $C$ is the moment for spinning about the axis and $A$ the one for tilting about the
tip. With the numbers of the example, the limit is $\omega = 4$:

```text
critical spin: 4.00
spin    largest tilt, from a tilt of 1°
   3      82.8°
 3.8      36.5°
 4.2       3.3°
   5       1.7°
```

Above the limit, the initial tilt of one degree remains a small wobble. A little below it,
the top falls far to the side and gets up again, over and over, since there is no friction
in the model. The transition is sharp.

**For computer science:** the upright position is the place where Euler's angles fail. The
angle around the vertical and the spin angle mean the same there, and one of the equations
contains a division by the sine of the tilt. In a program with angles, the sleeping top
would be a special case. Here it is a start value like any other.

## Common confusions

**"A bracket needs positions and momenta."** It needs an antisymmetric product of functions
that satisfies the product rule and Jacobi's identity. Pairs are the most common source, and
commutators are another.

**"The Casimir is conserved because of a symmetry."** It is conserved because of the
structure of the bracket, for every energy. No experiment with other forces can change it,
as long as the system is described by this bracket.

**"Precession violates the conservation of energy, because the top moves without falling."**
While it goes around, the height stays the same. When it is let go, the axis first drops a
little, and the energy for the sideways motion comes from there. In a fast top this small
nodding is hard to see.

**"The top stays upright because of the centrifugal force."** The rim of the wheel is pulled
outward evenly on all sides. That does not hold anything up.

## Summary

- For functions of a bivector, $\lbrace f, g\rbrace(M) = M\cdot(\nabla f\times\nabla g)$ is
  a Poisson bracket. With $\nabla H = \Omega$ it gives Euler's equation.
- For components in space, the sign of the brackets is the opposite one.
- The size of $M$ has the bracket zero with every function. The motion takes place on a
  sphere, which is a phase space with an area.
- The energy splits into parts whose motions are plain rotations. Chained symmetrically,
  they conserve the angular momentum exactly and the energy without drift.
- Gravity adds a kick. A fast top precesses instead of falling, and stands upright if
  $(C\omega)^2 > 4mglA$.

## Exercises

1. Show that $A\cdot(B\times C) = B\cdot(C\times A)$ for bivectors.
   *Hint:* write both as scalar parts, and rotate the factors in a circle.

2. Calculate $\lbrace M _{31}, M _{12}\rbrace$ by hand.
   *Hint:* $\mathbf{e} _{31}\times\mathbf{e} _{12}$. Compare with the table.

3. A symmetric body has $I_1 = I_2$. Show that $\lbrace M _{12}, H\rbrace = 0$. Which
   symmetry belongs to it?
   *Hint:* Chapter 12, multiplication from the right.

4. Show that $\mathbf{u}^2$ and $M\cdot(I\mathbf{u})$ are constant for the heavy top.
   *Hint:* for the second, it is easier in space. Which component of $RM\widetilde{R}$ is
   it?

5. How fast does the axis of a fast top go around the vertical? Derive
   $\omega_p \approx mgl/(C\omega)$, and test it with the example.
   *Hint:* the torque is $mgl\sin\vartheta$, and it has to turn the horizontal part of the
   momentum, $C\omega\sin\vartheta$.

6. Hang the top from its tip, by changing the sign of `PULL`. Is there a critical spin now?
   What does the motion look like without any spin?
   *Hint:* a pendulum in space.
