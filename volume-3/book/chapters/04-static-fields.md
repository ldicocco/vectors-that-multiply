# Chapter 4 · Static Fields

Rub a balloon on your sweater, and it sticks to the wall. Switch on a current in a wire, and
a compass needle beside it turns. The two effects seem to have nothing in common. The
balloon is attracted straight toward the wall. The needle does not point to the wire at all,
but across, and in the older textbooks it takes three rules with two different hands to say
in which direction.

This chapter is about charges at rest and about currents that do not change. We have
prepared for it more than you may think. Chapter 2 has solved the equation $\nabla F = J$
once and for all, for sources of any grade. A charge is a number, and a current has a
direction, so it is a vector. Put the first into the formula, and you get a field of
vectors, the electric one. Put in the second, and you get a field of areas. That is the
magnetic field, and it needs no hand.

**In this chapter you will learn:**

- the electric field of charges and the magnetic field of currents as one formula;
- why the magnetic field is an area, and how to see its direction without a rule;
- how to find the fields of wires, walls and coils from symmetry;
- one potential for both fields, and what is arbitrary about it;
- what field lines show and what they do not;
- how far apart two coils must be for a uniform field.

## Charges

Two charges attract or repel each other with a force that falls off with the square of the
distance. That is an experimental fact, first measured precisely by Coulomb with a torsion
balance. We describe it with a field. A charge $q$ at the origin fills space with

$$
\mathbf{E}(\mathbf{x}) = \frac{q}{4\pi} \frac{\mathbf{x}}{|\mathbf{x}|^3}
$$

and another charge $q'$ at the place $\mathbf{x}$ feels the force
$q'\thinspace \mathbf{E}(\mathbf{x})$. The field is a vector at every point, whether somebody is
there to feel it or not.

The factor $4\pi$ is the area of the unit sphere. In SI units there is also the electric
constant $\varepsilon_0$ in the denominator. We leave it out, which means that we measure
charge in different units. Appendix A explains how to get it back.

You recognize the field from Chapter 1. It is the one that has no vector derivative outside
the origin. For many charges, the fields add up, and for a charge that is spread with a
density $\rho$, Chapter 2 gives

$$
\nabla \mathbf{E} = \rho
$$

This is one equation, and textbooks write two: $\nabla \cdot \mathbf{E} = \rho$, the law of
Gauss, and $\nabla \wedge \mathbf{E} = 0$, which says that there is no bivector on the right
side. The electric field of charges at rest flows out of the charges and does not turn.

## Currents

What about a current? Its density $\mathbf{J}$ is a vector field. It says how much charge
flows, and where. Which field could have $\mathbf{J}$ as its derivative? The derivative
$\nabla F$ is a vector if $F$ is a number or a bivector. A field of numbers is ruled out by
the experiment, because the magnetic field has something to do with directions. So $F$ is a
field of bivectors. The magnetic field *has to be* an area, if it is to answer to a current.

By convention it is written as $I\mathbf{B}$, the area perpendicular to a vector
$\mathbf{B}$, and with a minus sign on the right side:

$$
\nabla(I\mathbf{B}) = -\mathbf{J}
$$

The vector $\mathbf{B}$ is the arrow of the textbooks. You met this translation in Volume 1,
Chapter 7. The arrow is convenient for drawing, and we will use it when it is convenient.
The area is what is there. In a mirror, the area of the field is reflected like every other
area, while the arrow points in the wrong direction.

Now take the inverse of $\nabla$ from Chapter 2. The source is $-\mathbf{J}$, and in a thin
wire with the current $i$, a short piece $d\mathbf{l}$ of the wire contributes
$-i\thinspace d\mathbf{l}$. With the vector $\mathbf{r}$ from this piece to the point where we
measure, the field is the sum of

$$
\frac{\mathbf{r}}{4\pi|\mathbf{r}|^3}\thinspace (-i\thinspace d\mathbf{l}) = \frac{i}{4\pi} \frac{d\mathbf{l} \wedge \mathbf{r}}{|\mathbf{r}|^3} - \frac{i}{4\pi} \frac{d\mathbf{l} \cdot \mathbf{r}}{|\mathbf{r}|^3}
$$

The numbers in the second term add up to zero for a closed wire. (They are the change of
$1/|\mathbf{r}|$ along the wire, and after a full round there is no change.) The first term
is the law of Biot and Savart. Its content fits into one sentence. *The magnetic area is
spanned by the wire and the line of sight*, and it turns from the direction of the current
toward you, wherever you stand.

Test it with a wire that goes straight up, along $\mathbf{e}_3$. You stand to the east of
it, at $\mathbf{e}_1$. The area is $\mathbf{e}_3 \wedge \mathbf{e}_1$. The arrow of the
textbooks is its normal, $\mathbf{e}_2$, and the arrows at all places together go around the
wire. "Take the right hand, point the thumb along the current" is a way to calculate this
normal. We do not need the normal.

How does a charge feel this field? If it is at rest, not at all. If it moves with the
velocity $\mathbf{v}$, the force is

$$
q\thinspace \mathbf{v} \times \mathbf{B} = -q\thinspace \mathbf{v} \rfloor (I\mathbf{B})
$$

The contraction with an area takes the part of $\mathbf{v}$ in the area and turns it by a
right angle within the area (Volume 1, Chapter 7). So a charge that moves in the plane of
the magnetic area is bent within this plane, and it circles there. A charge that moves
perpendicular to the plane feels nothing. Because of the minus sign, a positive charge turns *against*
the orientation of the area. Chapter 12 follows such charges.

## One formula, one function

In code, a source is a place and a strength. The strength is a multivector, a number for a
charge and a vector for a piece of a wire:

```rust
/// A small piece of a source of the field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    /// Where it is.
    pub place: Vector3,
    /// The number `q` for a charge, the vector `-i dl` for a piece of a wire.
    pub strength: Field,
}

impl Source {
    /// A charge at rest.
    pub fn charge(q: f64, place: Vector3) -> Self {
        let strength = q.into();
        Self { place, strength }
    }

    /// A short, straight piece of a wire with the current `i`.
    pub fn wire(i: f64, from: Vector3, to: Vector3) -> Self {
        Self {
            place: (from + to) / 2.0,
            strength: ((from - to) * i).into(),
        }
    }
}
```

And this is the field:

```rust
/// The field of sources that do not change: the solution of `∇F = S`.
///
/// Around a source `S` it is `r S / 4π|r|³`, for charges and for currents.
pub fn static_field(sources: &[Source], at: Vector3) -> Field {
    sources
        .iter()
        .map(|source| {
            let r = at - source.place;
            Field::from(r / (4.0 * PI * r.length().powi(3))) * source.strength
        })
        .sum()
}
```

It is the inverse of $\nabla$, and it does not know whether it calculates an electric or a
magnetic field. The type of the source decides. The result is a multivector whose grade 1 is
$\mathbf{E}$ and whose grade 2 is $I\mathbf{B}$. If you need the two arrows, a function
takes them out:

```rust
/// The field `E + IB` of an electric vector and a magnetic vector.
pub fn join(electric: Vector3, magnetic: Vector3) -> Field {
    Field::from(electric) + magnetic.plane().into()
}

/// The two vectors of a field `E + IB`.
pub fn split(field: Field) -> [Vector3; 2] {
    let vector = |x: Field| [0, 1, 2].map(|i| x[Blade::vector(i)]).into();
    let volume = Field::from(Trivector3 { xyz: 1.0 });
    [vector(field), vector(field * -volume)]
}
```

Let us use it for a comparison. A positive and a negative charge at a small distance form a *dipole*.
A small ring of current is called a magnetic dipole, and a compass needle is one, too. Our
two dipoles have the same strength 1: a charge times a distance in the first case, and a
current times an area in the second.

```rust
// Both have the moment 1: a charge times a distance, and a current times an area.
let half = Vector3::E3 * 0.5;
let pair = [Source::charge(1.0, half), Source::charge(-1.0, -half)];
let axes = [Vector3::E1 * 0.5, Vector3::E2 * 0.5];
let current = 1.0 / (PI * 0.25);
let ring = ring(current, Vector3::default(), axes, 720);
```

The table shows the fields along a slanted line, with the components along $\mathbf{e}_1$
and $\mathbf{e}_3$:

```text
distance      E of the charges         B of the ring
    0       0.00000 -0.63662         0.00000  1.27326
    1       0.14190  0.04384         0.08725  0.08028
    2       0.01539  0.00848         0.01348  0.00953
    4       0.00182  0.00113         0.00176  0.00116
    8       0.00022  0.00014         0.00022  0.00014
```

From far away, the two fields are the same. Nobody can tell from a distance whether a
compass needle contains two magnetic charges or a ring of current. In the middle it is
different. Between the charges, the electric field points from the positive to the negative
charge, downward. Inside the ring, the magnetic field points upward.

![On the left, the field lines of two charges. On the right, those of a ring of current, which passes the plane of the drawing at two points. Outside they look alike, and in the middle they have opposite directions.](../images/ch04-dipoles.svg)

This is how we know what a magnet is made of. Break a magnet in two, and you have two
magnets, not a north pole and a south pole. All magnetic fields that have ever been observed
fit to currents and to small rings of current, and none requires a magnetic charge.

## Fields from symmetry

For some shapes, the fundamental theorem gives the field without an integral. All of them
follow the same pattern: enclose the source, use the symmetry, and divide.

**A ball with the charge** $Q$. On a sphere around it, the field has the same size
everywhere and points outward. The theorem says that the size times the area $4\pi r^2$ is
$Q$. So outside, the field of a ball is that of a point charge at its center. Newton needed
this for the apple and the Earth, and in his geometric proof it was hard work.

**A long straight wire** along $\mathbf{e}_3$. Nothing changes along the wire, so this is a
problem in the plane perpendicular to it, where the inverse of $\nabla$ is
$\mathbf{r}/2\pi|\mathbf{r}|^2$. With a charge $\lambda$ per length, or a current $i$, the
fields are

$$
\mathbf{E} = \frac{\lambda}{2\pi} \frac{\mathbf{r}}{|\mathbf{r}|^2}, \qquad
I\mathbf{B} = \frac{i}{2\pi} \frac{\mathbf{e}_3 \wedge \mathbf{r}}{|\mathbf{r}|^2}
$$

**A wall** with a source $S$ on each square meter. Take a flat box that contains a piece of
the wall. Its side walls can be neglected. The theorem gives
$\mathbf{n}\thinspace F _{\text{above}} - \mathbf{n}\thinspace F _{\text{below}} = S$, and with
$\mathbf{n}^2 = 1$

$$
F_{\text{above}} - F_{\text{below}} = \mathbf{n}\thinspace S
$$

*The field jumps by the source*, multiplied by the normal vector. For a charge, the jump is
a vector perpendicular to the wall. For a current in the wall, it is the area spanned by the
current and the normal. That is all you need to know about the surface of a metal. Inside a
metal, charges move until there is no electric field left. So just outside, the field is
$\sigma\thinspace \mathbf{n}$, perpendicular to the surface, with the charge $\sigma$ per square
meter.

**A long coil.** Think of the windings as a wall that carries the current $i$ on each of $n$
windings per meter. Outside of a very long coil there is no field, so inside it is the jump.
The magnetic area lies in the plane of the windings, turns in the direction of the current,
and has the size $n\thinspace i$, no matter how wide the coil is.

## Potentials

Chapter 1 has remarked that whoever solves $\nabla^2\phi = J$ has also solved
$\nabla F = J$. The solution of the second-order equation is even simpler. Around a point
source, $\nabla(1/r) = -\mathbf{r}/r^3$, so

$$
F = -\nabla P, \qquad P(\mathbf{x}) = \sum \frac{S}{4\pi|\mathbf{r}|}
$$

For charges, $S = q$, and $P$ is the electric potential $\phi$, the energy per charge at
this place. Its differences are what a voltmeter shows. For wires, $S = -i\thinspace d\mathbf{l}$,
and $P$ is a field of vectors, minus the *vector potential* $\mathbf{A}$. So one multivector
contains both,

$$
P = \phi - \mathbf{A}, \qquad \mathbf{E} = -\nabla\phi, \qquad I\mathbf{B} = \nabla \wedge \mathbf{A}
$$

The program checks $F = -\nabla P$ for the two dipoles, with dual numbers at 50 random
points each:

```rust
/// The sum of `S / 4π|r|` over all sources: the electric potential minus the magnetic
/// one.
fn potential(sources: &[Source], x: Multivector<G3, Dual>) -> Multivector<G3, Dual> {
    sources
        .iter()
        .map(|source| {
            let r = x - constant(source.place.into());
            let distance = (r * r).scalar().sqrt();
            constant(source.strength / (4.0 * PI)) / distance
        })
        .sum()
}
```

```text
F = -∇P for the charges: true
F = -∇P for the ring:    true
```

The potentials contain more than the fields need. If you add 5 volts to $\phi$ everywhere,
no field changes. For $\mathbf{A}$ there is much more freedom. Take any field of numbers
$\chi$ and add its gradient. The magnetic field stays the same, because
$\nabla \wedge \nabla\chi = 0$. So a vector potential has infinitely many disguises, and no
measurement of forces can find out which one is right. This freedom is called *gauge
freedom*. It seems to be a blemish. In Chapter 19 it turns out to be the reason why there
are electric and magnetic fields at all.

## Field lines

A field line follows the direction of the field. To draw one, you go a small step in the
direction of $F$, look at the field at the new place, and so on. That is a differential
equation, and Volume 2, Chapter 3 has the method:

```rust
/// The points of a field line, from `start` on, at equal distances.
///
/// The iterator never ends. Where the field is zero, it repeats the point.
pub fn field_line(
    field: impl Fn(Vector3) -> Vector3,
    start: Vector3,
    step: f64,
) -> impl Iterator<Item = Vector3> {
    // Where the field is zero, it has no direction, and the line goes nowhere.
    let direction = move |x| field(x).normalized().unwrap_or_default();
    successors(Some(start), move |&x| Some(rk4_step(x, step, &direction)))
}
```

The pictures above were drawn this way. Field lines are a wonderful tool, and they mislead
in two respects.

First, the *density* of the lines in a drawing should show the strength of the field. In
space this works, by the theorem of Gauss: lines that neither begin nor end get closer where
the field gets stronger. In a drawing on flat paper it does not work in general, because a
part of the lines leaves the paper.

Second, many books say that magnetic field lines are closed. The equation
$\nabla \cdot \mathbf{B} = 0$ does not say that. It says that they do not *end*. Here is a
ring of current with a straight wire along its axis. The wire adds a field that goes around
it. We start inside the ring and note where the line comes back up through the plane of the
ring:

```rust
/// The magnetic field of a ring with the current 1, and of a wire along its axis.
fn magnetic(wire: f64) -> impl Fn(Vector3) -> Vector3 {
    let ring = ring(1.0, Vector3::default(), [Vector3::E1, Vector3::E2], 90);
    move |at| {
        let [_, b] = split(static_field(&ring, at));
        // A long straight wire has a formula: i / 2πr, around the wire.
        let from_wire = Vector3::new(at.x, at.y, 0.0);
        let around = Vector3::E3.cross(from_wire);
        b + around * (wire / (TAU * from_wire.length_squared()))
    }
}
```

```text
current in the wire   returns to: distance, angle around the axis
                0.0   0.600,   0°   0.600,   0°   0.600,   0°   0.600,   0°
                0.1   0.600,  30°   0.600,  61°   0.600,  91°   0.600, 122°
                0.3   0.600,  91°   0.600, 182°   0.600, 273°   0.600,   5°
```

Without a current in the wire, the line returns to the point where it started. With a weak
current, it comes back at the right distance but shifted by $30°$ around the axis, and the
next time by $30°$ again.

![A magnetic field line around a ring of current with a wire along its axis. The line winds around the ring again and again and does not close.](../images/ch04-winding.svg)

The line lies on the surface of a ring, like the wire on a coil that has been bent to a
circle. In general it never closes, and in the course of time it covers the whole surface.
This is not a curiosity. Fusion reactors of the *tokamak* type enclose their plasma by
exactly this kind of field. The charges follow the lines, and the lines stay on the surface.

## At work: a uniform field

**Physics and engineering.** Many experiments need a magnetic field that is the same
everywhere in a region the size of a fist. A long coil has one inside, but you cannot see
anything in there. A better solution is a pair of rings with the same current, side by side.
If they are far apart, the field is weak in the middle. If they are close, it is strongest
in the middle. In between there must be a best distance.

```rust
/// Two rings with the radius 1 and the current 1, at a distance along `e3`.
fn coils(distance: f64) -> Vec<Source> {
    let axes = [Vector3::E1, Vector3::E2];
    [-0.5, 0.5]
        .into_iter()
        .flat_map(|side| ring(1.0, Vector3::E3 * (side * distance), axes, 360))
        .collect()
}

/// The size of the magnetic field at a point.
fn strength(coils: &[Source], at: Vector3) -> f64 {
    let [_, b] = split(static_field(coils, at));
    b.length()
}
```

We measure how far the field deviates from its value at the center, at three places. The
radius of the rings is 1:

```text
deviation from the field at the center, in percent
distance   0.25 up   0.25 aside    0.5 up
     0.6     -5.04         2.51    -19.26
     0.8     -2.76         1.13    -12.80
     1.0     -0.42        -0.18     -5.42
     1.2      1.76        -1.30      2.26
     1.4      3.62        -2.19      9.60
```

At the distance 1, the field a quarter of a radius away from the center deviates by less
than half a percent, along the axis and beside it. For all other distances in the table, it
is several times worse. (Half a radius up, the distance 1.2 does better. The distance 1 is
the best one *near* the center.) To find the best distance, the program looks for the point
where the hill in the middle becomes a valley, by halving an interval thirty times:

```rust
/// How the field bends at the center: the second difference along the axis.
fn bend(distance: f64) -> f64 {
    let coils = coils(distance);
    let along = |z| strength(&coils, Vector3::E3 * z);
    along(0.01) - 2.0 * along(0.0) + along(-0.01)
}

/// The distance for which the field does not bend, by halving an interval.
fn best_distance() -> f64 {
    let (mut near, mut far) = (0.5, 1.5);
    for _ in 0..30 {
        let middle = (near + far) / 2.0;
        // Coils that are too close have a hill at the center, others a valley.
        if bend(middle) < 0.0 {
            near = middle;
        } else {
            far = middle;
        }
    }
    near
}
```

```text
no bend at the distance 1.000
```

The best distance is *one radius*. Such a pair is called a Helmholtz pair, and it stands in
many physics labs. (For the skeptics: the second derivative of $(1 + z^2)^{-3/2}$ is zero at
$z = 1/2$. Do it on paper, it is Exercise 4.)

To turn the numbers into real ones, we put the constant back. In SI units, the magnetic
field of a current gets the factor $\mu_0 = 4\pi \cdot 10^{-7}$. For a pair with 130 turns,
a radius of 15 cm and a current of 1 ampere:

```text
in the lab: 0.779 mT
```

That is about fifteen times the magnetic field of the Earth. In Chapter 12 we will send
electrons through it.

## Common confusions

**"The magnetic field points around the wire."** The arrow does. The area contains the wire.
Both statements describe the same field, but only the second one says something about the
current: the field lies in every plane that contains the wire.

**"Two fields, two laws."** The laws are the same. The difference is in the source. As long
as nothing changes with time, the two fields ignore each other. That ends in the next
chapter.

**"Between the poles of a magnet, the field goes from north to south, so inside the magnet
as well."** Inside it goes from south to north. That is the difference between the two
pictures of the dipoles, and it is the reason why the lines do not end.

**"The potential is only a mathematical trick."** For forces on charges, this is a tenable
position. In quantum mechanics it is not. An electron notices the potential in regions where
there is no field, as Aharonov and Bohm predicted and experiments have confirmed. Chapter 19
comes back to it.

## Summary

- $\nabla\mathbf{E} = \rho$ and $\nabla(I\mathbf{B}) = -\mathbf{J}$. Both are solved by the
  same sum over sources, $\mathbf{r}\thinspace S/4\pi|\mathbf{r}|^3$.
- A charge is a number and has a field of vectors. A current is a vector and has a field of
  areas. The area is spanned by the wire and the line of sight.
- The force on a moving charge is $-q\thinspace \mathbf{v} \rfloor (I\mathbf{B})$. It bends the path
  within the area.
- At a wall with the source $S$ per area, the field jumps by $\mathbf{n}\thinspace S$.
- $F = -\nabla P$ with $P = \phi - \mathbf{A}$. A gradient can be added to $\mathbf{A}$
  without changing the field.
- Magnetic field lines do not end. That does not mean that they are closed.
- Two rings at the distance of one radius give the most uniform field near the center.

## Exercises

1. A current flows along $\mathbf{e}_1$. What is the magnetic area above the wire, below it,
   and to its left? Which way is a positive charge pushed that flies parallel to the wire in
   the direction of the current? *Hint:* the area contains the direction of the wire and the
   line of sight. Do not translate it into an arrow.
2. Two parallel plates carry the charges $\sigma$ and $-\sigma$ per square meter. Find the
   field between them and outside. Then replace the charges by currents in opposite
   directions. *Hint:* use the jump twice.
3. Show that the magnetic field in a coil that is bent to a closed ring falls off as $1/r$
   with the distance from the axis of the ring. *Hint:* go around the axis on a circle
   inside of the coil. How much current passes through this circle?
4. On its axis, a ring with the radius 1 and the current $i$ has the field
   $i/2(1 + z^2)^{3/2}$. Derive this with the law of Biot and Savart, and then the distance
   of Helmholtz. *Hint:* all pieces of the ring have the same distance from a point of the
   axis, and only one direction does not cancel.
5. Let the two coils of `ch04_coil` carry opposite currents. The field at the center is zero
   now, but it grows in proportion to the distance from it. For which distance of the coils
   is this growth most uniform? *Hint:* now the third derivative must vanish. The answer,
   $\sqrt{3}$ radii, is used in magnetic resonance imaging to mark places in a body.
