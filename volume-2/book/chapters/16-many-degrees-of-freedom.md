# Chapter 16 · Many Degrees of Freedom

Chapter 15 drew the state of a pendulum as a point in a plane. Two pendulums need four
numbers, the planets several dozen, the air in a room more than anyone can count. The space
is no longer a plane, but it is made of planes: one for each degree of freedom, spanned by a
position and its momentum.

The bivector that adds up these planes carries the entire structure of Hamiltonian
mechanics. This chapter works it out, with every sign, and then turns to the awkward
question that Chapter 15 left open: a geometric algebra needs a metric, and phase space does
not have one.

**In this chapter you will learn:**

- how to write Hamilton's equations for any number of degrees of freedom in one line;
- what a Poisson bracket is, geometrically and algebraically;
- which changes of variables are allowed, and how to test one;
- where the metric enters, why it drops out, and which metric costs nothing;
- when to leave geometric algebra for differential forms.

## One bivector for all planes

A system has the positions $q_1, \ldots, q_n$ and the momenta $p_1, \ldots, p_n$. We give
each position a basis vector $\mathbf{a}_i$ and each momentum a basis vector $\mathbf{b}_i$,
all perpendicular and of length 1. The state is a vector in a space with $2n$ dimensions:

$$
\mathbf{x} = \sum_i\left(q_i\thinspace \mathbf{a}_i + p_i\thinspace \mathbf{b}_i\right)
$$

Each position belongs to one momentum, and the two span a plane. The sum of these planes is
the bivector

$$
J = \sum_i \mathbf{a}_i \wedge \mathbf{b}_i
$$

For $n = 1$ this is the $I$ of Chapter 15. For larger $n$ it is no longer a single plane. In
four dimensions, $\mathbf{a}_1\wedge\mathbf{b}_1 + \mathbf{a}_2\wedge\mathbf{b}_2$ cannot be
written as one outer product of two vectors (Volume 1, Chapter 13). It is a set of planes
that stay together.

Hamilton's equations are $\dot q_i = \partial H/\partial p_i$ and
$\dot p_i = -\partial H/\partial q_i$. We claim that they are contained in one equation:

$$
\dot{\mathbf{x}} = -\thinspace \nabla H \rfloor J
$$

Let us check it for one plane. The gradient is
$\nabla H = \frac{\partial H}{\partial q}\mathbf{a} + \frac{\partial H}{\partial p}\mathbf{b}$.
By the rule for contractions, $\mathbf{a}\rfloor(\mathbf{a}\wedge\mathbf{b}) = \mathbf{b}$
and $\mathbf{b}\rfloor(\mathbf{a}\wedge\mathbf{b}) = -\mathbf{a}$. So

$$
-\nabla H\rfloor J = \frac{\partial H}{\partial p}\thinspace \mathbf{a} - \frac{\partial H}{\partial q}\thinspace \mathbf{b}
$$

which is what Hamilton says. In several planes, each pair contributes its own part and is
blind to the others. The minus sign comes from the order:
$\nabla H\rfloor I = \nabla H\thinspace I = -I\thinspace \nabla H$, so for one plane this is the equation
$\dot{\mathbf{x}} = I\thinspace \nabla H$ of Chapter 15.

That the energy is constant can be seen without coordinates. Its change is
$\nabla H\cdot\dot{\mathbf{x}} = -\nabla H\rfloor(\nabla H\rfloor J)$. Two contractions, one
after the other, are one contraction with the outer product (Volume 1, Chapter 13), and
$\nabla H\wedge\nabla H = 0$.

```rust
impl<A: Algebra, const D: usize> PhaseSpace<A, D> {
    /// The gradient of a function of the coordinates.
    pub fn gradient(
        &self,
        f: impl Fn([Dual; D]) -> Dual,
        at: Multivector<A>,
    ) -> Multivector<A> {
        let slopes = partials(f, self.coordinates(at));
        let terms = self.reciprocal.into_iter().zip(slopes);
        terms.map(|(axis, x)| axis * x).sum()
    }

    /// Hamilton's equations: `ẋ = -∇H ⌋ J`.
    pub fn flow(
        &self,
        energy: impl Fn([Dual; D]) -> Dual,
        at: Multivector<A>,
    ) -> Multivector<A> {
        -self.gradient(energy, at).contract(self.planes)
    }

    /// The Poisson bracket `{f, g} = -(∇f ∧ ∇g) ⌋ J`.
    pub fn bracket(
        &self,
        f: impl Fn([Dual; D]) -> Dual,
        g: impl Fn([Dual; D]) -> Dual,
        at: Multivector<A>,
    ) -> f64 {
        let area = self.gradient(f, at).wedge(self.gradient(g, at));
        -area.contract(self.planes).scalar()
    }
}
```

The frame of the phase space is given by the user. In a moment we will need axes that are
not perpendicular, and therefore the gradient uses the reciprocal frame of Volume 1, Chapter 15.

## Poisson brackets

How fast does some quantity $f(\mathbf{x})$ change along the motion? The chain rule gives
$\dot f = \nabla f\cdot\dot{\mathbf{x}}$. We insert the equation of motion and join the two
contractions again:

$$
\dot f = \lbrace f, H\rbrace, \qquad \lbrace f, g\rbrace = -\thinspace (\nabla f\wedge\nabla g)\rfloor J
$$

Written in coordinates, this is the formula that most books start with:

$$
\lbrace f, g\rbrace = \sum_i\left(\frac{\partial f}{\partial q_i}\frac{\partial g}{\partial p_i} - \frac{\partial f}{\partial p_i}\frac{\partial g}{\partial q_i}\right)
$$

The **Poisson bracket** takes the parallelogram that is spanned by the two gradients, and
measures it with the planes of $J$. If the parallelogram lies in the plane of one pair, it
counts fully. If it is spanned by two positions, it does not count at all.

This gives a meaning to the brackets. A quantity is conserved if $\lbrace f, H\rbrace = 0$.
And the equation $\dot f = \lbrace f, H\rbrace$ is not only about the energy. *Every*
quantity $g$ generates a motion of the state, $\dot{\mathbf{x}} = -\nabla g\rfloor J$, and
$\lbrace f, g\rbrace$ says how fast $f$ changes under it. Momentum generates translations,
and angular momentum generates rotations.

You can see this in a table. The example takes a particle in space, with six coordinates of
its phase space:

```rust
algebra! {
    /// Three positions and their momenta, all perpendicular.
    Phase6: [q1 = 1, q2 = 1, q3 = 1, p1 = 1, p2 = 1, p3 = 1]
}

/// A quantity: a function of the state.
type Quantity = fn([Dual; 6]) -> Dual;

const QUANTITIES: [(&str, Quantity); 6] = [
    ("q1", |[q, ..]| q),
    ("p1", |[_, _, _, p, _, _]| p),
    ("L23", |[_, y, z, _, v, w]| y * w - z * v),
    ("L31", |[x, _, z, u, _, w]| z * u - x * w),
    ("L12", |[x, y, _, u, v, _]| x * v - y * u),
    ("H", |[x, y, z, u, v, w]| {
        let half = Dual::from(0.5);
        half * (u * u + v * v + w * w)
            - Dual::from(1.0) / (x * x + y * y + z * z).sqrt()
    }),
];
```

```text
q1 = 2.00, p1 = -0.50, L23 = -0.20, L31 = -2.90, L12 = 1.10, H = 0.15

{f, g}     q1     p1    L23    L31    L12      H
q1       0.00   1.00   0.00   3.00  -1.00  -0.50
p1      -1.00   0.00   0.00   0.70  -0.30  -0.04
L23      0.00   0.00   0.00   1.10   2.90   0.00
L31     -3.00  -0.70  -1.10   0.00  -0.20   0.00
L12      1.00   0.30  -2.90   0.20   0.00   0.00
H        0.50   0.04   0.00   0.00   0.00   0.00
```

Read the table by rows and columns:

- $\lbrace q_1, p_1\rbrace = 1$: the motion that $p_1$ generates increases $q_1$ evenly.
  That is a translation.
- $\lbrace q_1, L _{12}\rbrace = -1.00$, which is minus the second coordinate of the
  position. The component $L _{12}$ of the angular momentum generates the rotation in the
  plane $\mathbf{e} _{12}$, and there $\dot x = -y$.
- $\lbrace L _{23}, L _{31}\rbrace = 1.10 = L _{12}$. The bracket of two components of the
  angular momentum is the third one.
- $\lbrace L _{ij}, H\rbrace = 0$. The energy does not change under rotations, and so all
  three components are conserved.

The third point is an example of a general fact. If $f$ and $g$ are conserved, then
$\lbrace f, g\rbrace$ is conserved as well. Whoever has found two components of the angular
momentum gets the third one for free. The proof uses *Jacobi's identity*, the same rule that
holds for commutators (Volume 1, Chapter 13).

Now Noether's theorem of Chapter 12 has a second form that is easier to remember than the
first. The equation $\lbrace f, H\rbrace = 0$ can be read in two ways: $f$ does not change
during the motion that $H$ generates, or $H$ does not change during the motion that $f$
generates. *Conserved quantity* and *symmetry* are the same statement, read from left to
right and from right to left. In this form the eccentricity vector is no exception any more.
It generates transformations that mix positions and momenta, and $H$ does not change under
them.

## Allowed changes of variables

In Chapter 9, any new coordinates were allowed. Here we have more freedom, because positions
and momenta may be mixed, and more care is needed. Which maps of the phase space preserve
the *form* of Hamilton's equations?

Take a linear map $\mathbf{x}' = F(\mathbf{x})$. (For a map that is not linear, $F$ is its
derivative at a point.) We need two facts from Volume 1. The gradients transform with the
adjoint, $\nabla = \overline F(\nabla')$. And for the outermorphism $\underline F$, which
applies $F$ to every factor of a blade,

$$
F\big(\overline F(\mathbf{a})\rfloor B\big) = \mathbf{a}\rfloor\underline F(B)
$$

So the new velocity is

$$
\dot{\mathbf{x}}' = F(\dot{\mathbf{x}}) = -F\big(\overline F(\nabla'H)\rfloor J\big) = -\nabla'H\rfloor\underline F(J)
$$

It has the old form exactly if

$$
\underline F(J) = J
$$

The map has to leave the sum of the planes alone. It may bend the planes and mix them, as
long as the sum is the same. Such a map is called **symplectic**, or *canonical*. In matrix
language the condition is $F\thinspace \mathsf{J}\thinspace F^{\mathsf T} = \mathsf{J}$, with a matrix
$\mathsf{J}$ of zeros, ones and minus ones.

The motion itself is such a map. If you follow all states for a fixed time, $J$ is
preserved. This is stronger than Liouville's theorem. Because an outermorphism respects
outer products, together with $J$ also $J\wedge J$ is preserved, and $J\wedge J\wedge J$,
and so on. For two degrees of freedom,

$$
\tfrac12\thinspace J\wedge J = \mathbf{a}_1\wedge\mathbf{b}_1\wedge\mathbf{a}_2\wedge\mathbf{b}_2
$$

is the volume of the phase space. Liouville's theorem is the last of a series of
conservation laws, and the weakest.

## Testing a step

The step of an integrator is a map of phase space. Is it symplectic? With dual numbers we
get its derivative, and `LinearMap` builds the outermorphism:

```rust
/// The change of `J` under the map that a step does to small differences.
fn change_of_planes<A: Algebra>(
    space: &Space<A>,
    step: impl Fn([Dual; 4]) -> [Dual; 4],
    at: [f64; 4],
) -> Multivector<A> {
    // The derivatives of all new coordinates by all old ones.
    let rows: [[f64; 4]; 4] = std::array::from_fn(|i| partials(|x| step(x)[i], at));
    let map = LinearMap::from_fn(|direction| {
        let d = space.coordinates(direction);
        space.state(rows.map(|row| row.iter().zip(d).map(|(r, d)| r * d).sum()))
    });
    map.apply(space.planes()) - space.planes()
}

/// Euler's method.
fn euler<T: Real>([a, b, p, q]: [T; 4], dt: T) -> [T; 4] {
    let [f, g] = slopes([a, b]);
    [a + p * dt, b + q * dt, p - f * dt, q - g * dt]
}

/// A kick followed by a drift.
fn kick_drift<T: Real>([a, b, p, q]: [T; 4], dt: T) -> [T; 4] {
    let [f, g] = slopes([a, b]);
    let (p, q) = (p - f * dt, q - g * dt);
    [a + p * dt, b + q * dt, p, q]
}
```

For two pendulums that are joined by a spring, the example prints $\underline F(J) - J$
after a single step:

```text
change of J in one step of 0.1
Euler        0.0154 e13 - 0.0100 e23 - 0.0100 e14 + 0.0200 e24
kick, drift  0
```

Euler's method changes the planes, a little in every step. If the kick comes first and the
drift uses the *new* momenta, nothing changes, up to rounding. The difference between the
two functions is the order of two lines.

> [!TIP]
> This test tells you whether an integrator is symplectic, for any system and any method,
> without theory. One state proves nothing, so take several. Try it on a method whose
> properties you do not know.

## The metric that is not there

A position in meters and a momentum in kilogram meters per second are no perpendicular unit
vectors in any physical sense. We have *declared* them to be. Do our results depend on this
declaration?

The metric enters twice, once when the slopes of $H$ are turned into a vector $\nabla H$,
and once in the contraction. Suppose that we measure $q$ in other units, so that the new
unit vector is $\mathbf{a}' = s\thinspace \mathbf{a}$, and declare that $\mathbf{a}'$ has length 1.
The gradient gets another component along $\mathbf{a}'$. But $J$ has not changed. Written
with the new unit vector, it is $\mathbf{a}'\wedge\mathbf{b}/s$, and the contraction with it
gives exactly the correct velocity in the new unit. The two effects cancel. What is left is
only the pairing of $\mathbf{a}_i$ with $\mathbf{b}_i$, that is, $J$ itself.

There is even a choice that declares nothing. The product $q\thinspace p$ has a physical meaning, an
action, and $q^2$ and $p^2$ have none. So let us use an algebra in which

$$
\mathbf{a}_i^2 = \mathbf{b}_i^2 = 0, \qquad \mathbf{a}_i\cdot\mathbf{b}_i = 1
$$

and all other products of the axes are zero. In such a space a position has no length, only
a product with a momentum. The algebra is called *balanced*, since it has as many positive
squares as negative ones: $\mathbf{a}$ and $\mathbf{b}$ are sum and difference of two
vectors with the squares $+1$ and $-1$, divided by $\sqrt2$.

```rust
algebra! {
    /// Positions and momenta as perpendicular unit vectors.
    Euclidean: [e1 = 1, e2 = 1, e3 = 1, e4 = 1]
}

algebra! {
    /// Two positive and two negative squares.
    Balanced: [e1 = 1, e2 = 1, e3 = -1, e4 = -1]
}

type Space<A> = PhaseSpace<A, 4>;

fn euclidean() -> Option<Space<Euclidean>> {
    PhaseSpace::new([0, 1, 2, 3].map(Multivector::basis))
}

/// The axes have the square 0, and the product of a position with its momentum is 1.
fn balanced() -> Option<Space<Balanced>> {
    let [e1, e2, e3, e4] = [0, 1, 2, 3].map(Multivector::basis);
    let half = 0.5_f64.sqrt();
    PhaseSpace::new([e1 + e3, e2 + e4, e1 - e3, e2 - e4].map(|axis| axis * half))
}
```

The gradient now looks different. The reciprocal of $\mathbf{a}$ is $\mathbf{b}$, so
$\nabla H = \frac{\partial H}{\partial q}\mathbf{b} + \frac{\partial H}{\partial p}\mathbf{a}$.
And yet the formula $\dot{\mathbf{x}} = -\nabla H\rfloor J$ holds unchanged, including the
sign. (Check it for one plane: $\mathbf{a}\rfloor(\mathbf{a}\wedge\mathbf{b}) = -\mathbf{a}$
and $\mathbf{b}\rfloor(\mathbf{a}\wedge\mathbf{b}) = \mathbf{b}$ in this metric.) The same
function `follow` runs in both algebras:

```rust
/// The coordinates after ten units of time, by Hamilton's equations in this space.
fn follow<A: Algebra>(space: &Space<A>, start: [f64; 4]) -> [f64; 4] {
    let state = (0..10_000).fold(space.state(start), |state, _| {
        rk4_step(state, 0.001, |state| space.flow(energy, state))
    });
    space.coordinates(state)
}
```

```text
perpendicular axes: J = 1.00 e13 + 1.00 e24
balanced algebra:   J = -1.00 e13 - 1.00 e24

after 10 units of time
perpendicular: -0.50657 -0.52820  0.66053 -1.09949
balanced:      -0.50657 -0.52820  0.66053 -1.09949
```

The results agree in all digits. The metric is a scaffold. It carries the calculation, and
one can choose it as one likes, because the building does not touch it.

## An honest comparison

We have shown that the metric does no harm. But why carry it around at all?

Mathematicians do not. For them, the slopes of $H$ are no vector. They are a *form*,
something that waits for a vector and returns a number. The structure of phase space is a
form as well, of degree two, which waits for two vectors and returns the area that $J$
measures. In this language, called *symplectic geometry* with *differential forms*, there is
no metric that must drop out, because there never was one. The literature is written in it
almost without exception.

For phase space, forms are the leaner tool. What geometric algebra adds here is convenience:
the same `Multivector` type, the same rules for contractions and outermorphisms, and no
second language. New insight it does not add. Chapter 18 will show an exception, a phase
space that *has* a natural metric, because its points are bivectors of ordinary space.

There is also a limit for the computer. An algebra for $n$ degrees of freedom has $2^{2n}$
components. For the particle in space, these are 64. For the Sun and four planets, with 15
degrees of freedom, they are about a billion for a single multivector. Nobody computes in
this way. The type `PhaseSpace` is a microscope for small systems, and for large ones one
stores the coordinates in a list and writes the kicks and drifts directly.

## At work: from brackets to quantum mechanics

The table of brackets has a remarkable history. In 1925 Werner Heisenberg calculated with
quantities for which $xy \ne yx$. Paul Dirac read the paper, and remembered on a walk that
he had seen something similar in a book on mechanics: Poisson brackets. The library was
closed on Sunday, as he told it later, and he had to wait until the next morning to look up
the definition. Quantum mechanics keeps the table and replaces each bracket by a commutator,

$$
\lbrace f, g\rbrace \to \frac{1}{i\hbar}\thinspace (\hat f\hat g - \hat g\hat f)
$$

so that $\lbrace q, p\rbrace = 1$ becomes $\hat q\hat p - \hat p\hat q = i\hbar$. The rule
for the components of the angular momentum becomes the rule that governs the shells of
atoms.

You know a similar step from rotors. The commutator of bivectors tells how rotations fail to
commute. In $\lbrace L _{23}, L _{31}\rbrace = L _{12}$ the same structure appears once more,
now as an operation between functions. This is no coincidence, because both describe
rotations. The next chapters use this fact, and Volume 3 returns to it.

**For computer science:** the table is a test, too. The brackets of the coordinates among
each other, and of the angular momentum with the coordinates, are known for every system. If
you introduce new variables in a program, for example for better numerics, compute their
brackets with dual numbers. If they do not form the pattern of $J$, the new variables need
other equations of motion.

## Common confusions

**"The contraction $\nabla H\rfloor J$ is a rotation by 90 degrees."** In one plane it is.
In several planes it turns each part in its own plane. It is a rotation of the whole space
as well, but one that turns all planes at once, and no axis or plane is special.

**"Symplectic means that the volume is preserved."** For one degree of freedom, both are the
same. For more, preserving the volume is much weaker. A map could double every area in the
plane of the first pair and halve every area in that of the second. The volume stays the
same, but $J$ becomes
$2\thinspace \mathbf{a}_1\wedge\mathbf{b}_1 + \frac12\thinspace \mathbf{a}_2\wedge\mathbf{b}_2$. No motion of
a mechanical system does that.

**"The planes are preserved one by one."** Their *sum* is. Along the way, area can pass from
the plane of one pair to that of another.

**"With the balanced algebra, vectors have length zero, so everything is zero."** Only the
axes themselves square to zero. A general vector has the square $2\sum q_ip_i$, which can
have any sign.

## Summary

- The state is a vector with $2n$ components, and $J = \sum\mathbf{a}_i\wedge\mathbf{b}_i$
  pairs positions with momenta.
- Hamilton's equations are $\dot{\mathbf{x}} = -\nabla H\rfloor J$.
- The Poisson bracket $\lbrace f, g\rbrace = -(\nabla f\wedge\nabla g)\rfloor J$ is the rate
  of $f$ under the motion that $g$ generates.
- A change of variables is allowed if its outermorphism leaves $J$ alone. The motion itself
  does. Leapfrog does, Euler's method does not.
- The metric of the algebra drops out of all results. In the balanced algebra, only the
  pairing of positions and momenta is left.
- For phase space, differential forms are the leaner language.

## Exercises

1. Write out $\dot{\mathbf{x}} = -\nabla H\rfloor J$ for two degrees of freedom and compare
   with Hamilton's four equations.
   *Hint:* $\mathbf{a}_1\rfloor(\mathbf{a}_2\wedge\mathbf{b}_2) = 0$.

2. Which motion does $g = \sum_i q_i\thinspace p_i$ generate? What happens to $J$?
   *Hint:* $\dot q = q$ and $\dot p = -p$.

3. Show for one degree of freedom that $\underline F(J) = J$ means that the determinant of
   $F$ is 1.
   *Hint:* $J$ is the pseudoscalar of the plane.

4. Add the coordinate $p_2$ to the table of `ch16_brackets`. Predict its brackets with the
   three components of the angular momentum.
   *Hint:* the momentum is a vector and rotates like the position.

5. Test the method of Runge and Kutta with `change_of_planes`. How large is the change for
   the step 0.1? How does it depend on the step? *Hint:* write the method for `[T; 4]`.
   Halve the step several times. The change falls like $h^5$, one power faster than the
   error of the method. At the position of rest, it falls like $h^6$.

6. Show that kick and drift are symplectic for every potential $V(q_1, q_2)$, by applying
   the outermorphism of the kick to $J$.
   *Hint:* the kick maps $\mathbf{a}_i$ to $\mathbf{a}_i - h\sum_j V _{ij}\mathbf{b}_j$, and
   the matrix $V _{ij}$ of second derivatives is symmetric.
