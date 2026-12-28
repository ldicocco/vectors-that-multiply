# Chapter 4 · Torque and Angular Momentum

Push a door near its hinge, and little happens. Push it with the same force at the handle,
and it swings. What counts is not the force alone but the force together with the place
where it acts. The two span a parallelogram. Its area is the torque, and its plane is the
plane in which the door begins to turn.

Textbooks teach us to replace this area by an arrow perpendicular to it. For a door the
arrow points up along the hinge, where nothing moves. In this chapter, torque and angular
momentum stay what they are: oriented areas. Most calculations become shorter, and a few of
them can be done without a pencil.

**In this chapter you will learn:**

- why torque and angular momentum are bivectors, and what their planes mean;
- why forces inside a system cannot change its angular momentum;
- how angular momentum splits into two parts, orbit and spin;
- what stays constant in a collision, and what does not;
- where the energy of a spinning skater comes from.

## Areas swept in time

A particle at $\mathbf{x}$ has the momentum $\mathbf{p} = m\dot{\mathbf{x}}$. Its **angular
momentum** with respect to the origin is the area that the two span:

$$
L = \mathbf{x} \wedge \mathbf{p}
$$

How does it change? The product rule gives two terms. In the first one,
$\dot{\mathbf{x}} \wedge m\dot{\mathbf{x}}$, both factors are parallel, and it is zero. In
the second one, $\dot{\mathbf{p}}$ is the force:

$$
\dot L = \mathbf{x} \wedge \mathbf{F}
$$

The right side is the **torque**. One line, and it holds for every particle, every force and
every origin.

![The same force has a larger torque when it acts farther from the hinge: the torque is the area spanned by the arm and the force.](../images/ch04-torque.svg)

The picture shows what the outer product does by itself. Only the part of the force *across*
the arm contributes. Pushing the door toward its hinge gives a flat parallelogram and no
torque. The orientation says in which sense the door turns: push from the other side, and
the sign changes. And if the point where the force acts moves along the line of the force,
the area remains the same, because that is a shear. A force can be shifted along its line
without any effect on the torque. Chapter 8 makes a new kind of object out of this fact.

### Kepler's second law

In Volume 1, Chapter 3 we saw that $\frac12\thinspace \mathbf{x} \wedge \dot{\mathbf{x}}$ is the area
that the line from the origin to the particle sweeps per second. The angular momentum is
this rate, times $2m$.

If a force points to the origin or away from it, then $\mathbf{F}$ is a multiple of
$\mathbf{x}$, and the torque is zero. So the angular momentum is constant, and this is three
statements at once. The *plane* of $L$ is constant: the particle never leaves the plane in
which it started. The *orientation* is constant: it never turns back. The *size* is
constant: it sweeps equal areas in equal times. That is Kepler's second law, and we have not
used how strong the force is. It holds for gravity, for a spring and for any other central
force.

## Many particles

Take a system of many particles, and add up their angular momenta. The change of the sum is
the sum of all torques. Among the forces are those that the particles exert on each other.
By Newton's third law they come in pairs: if the second particle pulls at the first with
$\mathbf{F}$, the first pulls at the second with $-\mathbf{F}$. The two torques together are

$$
\mathbf{x}_1 \wedge \mathbf{F} - \mathbf{x}_2 \wedge \mathbf{F} = (\mathbf{x}_1 - \mathbf{x}_2) \wedge \mathbf{F}
$$

If the force acts along the line that joins the two particles, this is zero. So

> [!IMPORTANT]
> Forces inside a system that act along the lines between its particles do not change the
> total angular momentum. Only torques from outside do.

The condition is easily forgotten. It is a stronger statement than Newton's third law.
Gravity satisfies it, and so do springs and rods. The magnetic forces between moving charges
do not. There, some of the angular momentum is in the field, and Volume 3 will find it.

## Orbit and spin

The Earth has angular momentum for two reasons: it goes around the Sun, and it turns around
itself. This split is always possible. Let $\mathbf{X}$ be the center of mass and
$\mathbf{P}$ the total momentum, and write every particle's place as
$\mathbf{x}_i = \mathbf{X} + \mathbf{r}_i$. The outer product is distributive, and gives
four sums:

$$
L = \mathbf{X} \wedge \sum_i m_i\dot{\mathbf{X}} + \mathbf{X} \wedge \sum_i m_i\dot{\mathbf{r}}_i + \Big(\sum_i m_i\mathbf{r}_i\Big) \wedge \dot{\mathbf{X}} + \sum_i \mathbf{r}_i \wedge m_i\dot{\mathbf{r}}_i
$$

The definition of the center of mass is $\sum m_i\mathbf{r}_i = 0$. So the third sum
vanishes, and the second one, which contains its derivative, vanishes as well. What is left
is

$$
L = \mathbf{X} \wedge \mathbf{P} + S, \qquad S = \sum_i \mathbf{r}_i \wedge m_i\dot{\mathbf{r}}_i
$$

The first part is the angular momentum of a single particle with the whole mass, placed at
the center of mass. We call it the **orbital** part. The second one, the **spin**, is
measured from the center of mass, and does not depend on where the origin is. For a rigid
body it is what Chapter 7 calculates from the rate of turning and the inertia.

The two planes need not agree. For the Earth they are inclined by 23 degrees against each
other, and that is why there are seasons.

## What the arrow hides

In space, the torque can also be written as a vector, $\mathbf{x} \times \mathbf{F}$. This
is the normal of our plane, with the same three numbers. Every calculation in one language
can be translated into the other (Volume 1, Appendix C), so nobody can claim that one of
them gives more correct results. Where is the difference?

- **In the plane** there is no room for the arrow. A two-dimensional simulation with cross
  products has to invent a third axis, or a special "cross product that gives a number". The
  bivector is at home in two dimensions, as in the next section.
- **In a mirror** the arrow does strange things. The mirror image of a turning wheel turns
  the other way if the mirror is parallel to the axis, and the arrow has to be reflected by
  a rule of its own. The plane is reflected like any other object (Volume 1, Chapter 7).
- **With a unit** the arrow makes no sense. A vector of 3 newton meters that points "up" has
  no relation to anything that is 3 long in that direction. An area of 3 newton meters in
  the plane of the door does.

The arrow has one advantage, and it is a serious one: every other book uses it.

## At work: a collision off center

Two pucks collide on an air table. During the short moment of contact the forces are huge,
and nobody knows them exactly. It does not matter. The forces act between the pucks, so
momentum and angular momentum are the same before and after. What we need in addition is a
model for the contact.

A puck is a disk with a velocity and a rate of turning. In the plane, the rate is a
`Bivector2`:

```rust
/// A flat disk that slides and spins.
#[derive(Clone, Copy)]
struct Disk {
    mass: f64,
    radius: f64,
    center: Vector2,
    velocity: Vector2,
    /// The rate of turning around its own center.
    rate: Bivector2,
}

impl Disk {
    /// The moment of inertia about the center.
    fn inertia(self) -> f64 {
        self.mass * self.radius * self.radius / 2.0
    }

    /// The angular momentum of the center's motion, `X ∧ P`.
    fn orbital(self) -> Bivector2 {
        self.center.wedge(self.velocity * self.mass)
    }

    /// The angular momentum of turning around the center.
    fn spin(self) -> Bivector2 {
        self.rate * self.inertia()
    }

    fn energy(self) -> f64 {
        let turning = self.inertia() * self.rate.xy * self.rate.xy;
        (self.mass * self.velocity.length_squared() + turning) / 2.0
    }

    /// The velocity of the point of the disk that lies at `arm` from its center.
    fn velocity_at(self, arm: Vector2) -> Vector2 {
        self.velocity + arm * self.rate
    }

    /// The disk after a short, strong push at `arm`.
    fn push(self, arm: Vector2, push: Vector2) -> Self {
        Self {
            velocity: self.velocity + push / self.mass,
            rate: self.rate + arm.wedge(push) / self.inertia(),
            ..self
        }
    }
}
```

`arm * self.rate` is the velocity $\mathbf{r} \rfloor \Omega$ of Chapter 2. In the plane,
the contraction is the whole product. In `push`, a short strong force changes the momentum
by $\mathbf{J}$, and by the same reasoning as above it changes the spin by
$\mathbf{r} \wedge \mathbf{J}$, where $\mathbf{r}$ is the arm from the center to the point
of contact.

Our model of the contact has two assumptions. Along the line of centers, the pucks bounce:
the relative velocity is reversed and multiplied by a number between 0 and 1. Across it
their rims grip, like two gears, until the points in contact no longer slip. The question is
how large the push must be. A push $\mathbf{J}$ along the line of centers changes the
relative velocity by $\mathbf{J}\thinspace (1/m_1 + 1/m_2)$. Across it, the push also turns both
disks, which makes it easier to change the velocity of the rims:

```rust
/// The disks after touching. Along the line of centers they bounce with the factor
/// `bounce`; across it they grip each other, and the slipping stops.
fn collide(a: Disk, b: Disk, bounce: f64) -> Option<[Disk; 2]> {
    let normal = (b.center - a.center).normalized()?;
    let (arm_a, arm_b) = (normal * a.radius, normal * -b.radius);
    let slip = b.velocity_at(arm_b) - a.velocity_at(arm_a);
    let approach = slip.along(normal)?;
    let sliding = slip - approach;

    // How much the relative velocity changes for each unit of the push.
    let ease = 1.0 / a.mass + 1.0 / b.mass;
    let turning = |d: Disk| d.radius * d.radius / d.inertia();
    let ease_across = ease + turning(a) + turning(b);

    let push = approach * (-(1.0 + bounce) / ease) - sliding / ease_across;
    // The same push for both, in opposite directions.
    Some([a.push(arm_a, -push), b.push(arm_b, push)])
}
```

A resting puck of 2 kg is hit by one of 1 kg, 30 degrees off center:

```rust
let resting = Disk {
    mass: 2.0,
    radius: 0.10,
    center: Vector2::new(0.0, 0.0),
    velocity: Vector2::default(),
    rate: Bivector2::default(),
};
// The second disk comes from the left and touches the first one 30° off center.
let moving = Disk {
    mass: 1.0,
    radius: 0.05,
    center: Vector2::new(-0.15 * 0.75_f64.sqrt(), 0.075),
    velocity: Vector2::new(2.0, 0.0),
    rate: Bivector2::default(),
};
let after = collide(moving, resting, 0.8).ok_or("the centers coincide")?;

println!("                    before     after");
let line = |name: &str, value: &dyn Fn(Disk) -> f64| {
    let [before, after] = [[moving, resting], after]
        .map(|disks| disks.map(value).iter().sum::<f64>());
    // Rounding before adding 0.0 removes the sign of a tiny negative number.
    let round = |x: f64| (x * 1e4).round() / 1e4 + 0.0;
    println!("{name:<16} {:9.4} {:9.4}", round(before), round(after));
};
line("momentum along e1", &|d| d.mass * d.velocity.x);
line("momentum along e2", &|d| d.mass * d.velocity.y);
line("X ∧ P           ", &|d| d.orbital().xy);
line("spin            ", &|d| d.spin().xy);
line("sum of both     ", &|d| (d.orbital() + d.spin()).xy);
line("energy          ", &|d| d.energy());
```

```text
                    before     after
momentum along e1    2.0000    2.0000
momentum along e2    0.0000    0.0000
X ∧ P              -0.1500   -0.1167
spin                0.0000   -0.0333
sum of both        -0.1500   -0.1500
energy              2.0000    1.5289
```

Before the collision, neither puck spins, and still there is angular momentum: the moving
puck passes the origin at a distance of 7.5 cm. Its value is negative, because it passes
above the origin toward the right, which is clockwise. After the collision, more than a
fifth of it has become spin. The sum has not changed. Nobody told the program to conserve
it. It follows from the one line in which the same push is applied to both pucks, in
opposite directions, at the same place.

The energy has not been conserved. Almost a quarter of it is gone, into heat and sound.
Which part is lost depends on the model of the contact. Conservation laws are strong because
they do not depend on such models, and for the same reason they are not enough: momentum and
angular momentum give three equations in the plane, and two pucks have six unknown
velocities.

**For computer science:** programs that simulate robots or falling parcels consist to a
large part of this function. They call it for all contacts at once, and most of the work is
to make many contacts agree with each other.

## At work: a skater

A skater turns on the tip of a skate with arms stretched out. Then the arms are pulled in,
and the skater turns faster. There is almost no torque from the ice, so $L$ is constant. If
$\mathcal{I}$ is the moment of inertia, then $L = \mathcal{I}\thinspace \Omega$, and a smaller
$\mathcal{I}$ needs a larger $\Omega$.

The kinetic energy is $\frac12\thinspace \Omega \cdot L$. Here the dot between two bivectors is the
sum of the products of their components, $\Omega\cdot L = -\langle\Omega L\rangle$. The
minus sign makes the square of a plane positive. In the library, it is the method `inner`.
The rate grows and $L$ does not, so the energy *grows*. Where does it come from? In the
turning frame of the skater, the centrifugal force of Chapter 2 pulls the hands outward, and
the arms have to do work against it. The example takes a body with two heavy hands, pulls
them in by small steps and adds up this work:

```rust
/// A body that does not change, and two hands of 4 kg each (arms included).
const TRUNK: f64 = 1.2;
const HANDS: f64 = 8.0;

/// The rate of turning, when the angular momentum is `momentum` and the hands are at
/// the distance `reach` from the axis.
fn rate(momentum: Bivector3, reach: f64) -> Bivector3 {
    momentum / (TRUNK + HANDS * reach * reach)
}

/// The kinetic energy, `½ Ω · L`.
fn energy(momentum: Bivector3, reach: f64) -> f64 {
    0.5 * rate(momentum, reach).inner(momentum)
}
```

```rust
// One turn per second with the arms stretched out.
let far = 0.8;
let momentum =
    Bivector3::E12 * (std::f64::consts::TAU * (TRUNK + HANDS * far * far));

let steps = 10_000;
let pull = (far - 0.2) / f64::from(steps);
let mut work = 0.0;
println!("reach   turns per second   energy    work of the arms");
for step in 0..=steps {
    let reach = far - pull * f64::from(step);
    if step % 2_500 == 0 {
        let turns = rate(momentum, reach).area() / std::f64::consts::TAU;
        let energy = energy(momentum, reach);
        println!("{reach:.2} m {turns:12.2} {energy:14.1} J {work:12.1} J");
    }
    // The centrifugal force on the hands, in the middle of the next small pull.
    let hands = Vector3::E1 * (reach - pull / 2.0);
    let rate = rate(momentum, reach - pull / 2.0);
    let outward = -hands.contract(rate).contract(rate) * HANDS;
    work += outward.dot(Vector3::E1) * pull;
}
```

```text
reach   turns per second   energy    work of the arms
0.80 m         1.00          124.8 J          0.0 J
0.65 m         1.38          172.1 J         47.4 J
0.50 m         1.98          246.4 J        121.6 J
0.35 m         2.90          361.7 J        236.9 J
0.20 m         4.16          518.7 J        394.0 J
```

The work of the arms is the increase of the energy, 394 joules, as much as it takes to lift
a person of 50 kg by 80 cm. Skaters train their arms for a reason.

The two numbers were calculated in two different frames. In space, no centrifugal force
exists, and the energy is $\frac12\thinspace \Omega \cdot L$. In the turning frame, the hands are
pulled in against an apparent force. That both agree is a check of Chapter 2 as much as of
this one.

> [!NOTE]
> Clouds of gas do the same when they contract to stars. An interstellar cloud turns once in
> millions of years. Pulled together by gravity, it would have to spin so fast that no star
> could form, if it could not get rid of its angular momentum. A part of it goes into a disk
> around the star. In our solar system, the planets carry more than nine tenths of the
> angular momentum and hardly more than a thousandth of the mass.

## Common confusions

**"With respect to which point?"** Angular momentum depends on the origin, and so does
torque. The law $\dot L = \mathbf{x} \wedge \mathbf{F}$ holds for every origin that does not
accelerate, as long as you use the same one on both sides. The center of mass is allowed
even if it does accelerate, if you take the spin only.

**"Something that moves in a straight line has no angular momentum."** It has, unless the
line goes through the origin. The area that it sweeps grows evenly: the triangles have equal
bases and the same height.

**"A larger torque makes it turn faster."** A torque *changes* the angular momentum. If the
plane of the torque is not the plane of $L$, the main effect is a change of the plane, not
of the speed. That is how a top behaves (Chapter 11).

**"Angular momentum is conserved, so the rate of turning is constant."** Only if the inertia
is. The skater is the counterexample, and in Chapter 7 we meet a rigid body whose rate keeps
changing without any torque.

## Summary

- $L = \mathbf{x} \wedge \mathbf{p}$, and $\dot L = \mathbf{x} \wedge \mathbf{F}$: the
  torque is the area spanned by arm and force.
- A central force has no torque. The motion stays in one plane and sweeps equal areas in
  equal times.
- Internal forces along the lines between the particles do not change the total angular
  momentum.
- $L = \mathbf{X} \wedge \mathbf{P} + S$: orbital part and spin. The mixed terms vanish by
  the definition of the center of mass.
- In a collision, momentum and angular momentum are the same before and after. The kinetic
  energy depends on the material.
- When a turning body contracts, it turns faster, and the energy for this comes from the
  work against the centrifugal force.

## Exercises

1. A ladder leans against a wall. Choose the origin at the point where the two lines meet
   along which the floor and the wall push at right angles to their surfaces. Why is this a
   good choice?
   *Hint:* what are the torques of these two forces?

2. An object of mass $m$ moves along the line $\mathbf{x}(t) = \mathbf{a} + \mathbf{v}t$.
   Calculate $L$, and show that it does not depend on the time. Which part of $\mathbf{a}$
   matters?
   *Hint:* $\mathbf{v} \wedge \mathbf{v} = 0$.

3. Let the second puck in `ch04_collision` spin before the collision, so fast that the rims
   do not slip at all. Which rate is that? What changes in the result?
   *Hint:* the velocity of its rim at the point of contact must be zero across the line of
   centers.

4. Set `bounce` to 1 in `ch04_collision`. Is the energy conserved now? Why not? Which second
   change is needed?
   *Hint:* gripping costs energy. Remove the second term of the push.

5. A cat that falls with its feet up lands on its feet, although its angular momentum is
   zero all the time. Explain how a body that can change its shape can turn without angular
   momentum.
   *Hint:* turn the upper body with the arms pulled in, and then back with the arms
   stretched out.

6. A satellite with a radius of 0.5 m and a moment of inertia of 20 kg m² (without the two
   masses) spins at one turn per second. To stop it, two masses of 1 kg on long cables are
   let go from its rim. How long must the cables be if the satellite is to stand still at
   the end, with the masses still attached and moving across the cables? *Hint:* energy and
   angular momentum have to be in the masses alone. Eliminate their speed. At the end, the
   cables touch the rim along a tangent.
