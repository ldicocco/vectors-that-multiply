# Chapter 1 · The Question

Hang a weight on a light rod, pull it to one side and let go. A pendulum is about the
simplest machine there is, and there are three quite different ways to predict what it does.

The first way asks what *pushes*. Gravity pulls the weight down, the rod pulls it toward the
pivot, and the two together change its velocity. The second way asks nothing about pushes.
It considers every motion that leads from this position to that one in one second, assigns a
number to each, and picks the motion whose number does not react when the motion is varied a
little. The third way draws a map. Every state of the pendulum, position and momentum
together, is a point on it; the energy is the height of a landscape over the map; and the
pendulum follows the contour lines.

These are the methods of Newton, Lagrange and Hamilton. They always agree, and yet they are
not three spellings of one thing. They ask for different information, they fail in different
places, and they led to different discoveries. This volume goes through all three, with an
algebra that was made for something else: for lengths, angles and planes. Whether that is a
good idea is an open question on this page, and it should be a settled one at the end of the
volume.

**In this chapter you will learn:**

- how to solve the same pendulum with forces, with an action and with an energy;
- what each method needs to know, and what it gives in return;
- why it is not obvious that geometric algebra should help with the last two;
- the five claims that this volume will test, and how each of them can fail.

## With forces: Newton

Let the pivot be the origin, and $\mathbf{x}$ the position of the weight, with
$|\mathbf{x}| = l$. Two forces act on it. One is gravity, $m\mathbf{g}$, which we know. The
other is the pull of the rod, which we do not know. All we know about the rod is what it *does*:
it keeps the length constant, and for this it pulls as strongly as necessary, along
$\mathbf{x}$.

The outer product removes the unknown. Multiply Newton's law
$m\ddot{\mathbf{x}} = m\mathbf{g} + \mathbf{F} _{\text{rod}}$ by $\mathbf{x}\thinspace \wedge$ from
the left. The force of the rod is a multiple of $\mathbf{x}$, and
$\mathbf{x} \wedge \mathbf{x} = 0$, so it disappears:

$$
\mathbf{x} \wedge m\ddot{\mathbf{x}} = \mathbf{x} \wedge m\mathbf{g}
$$

The left side is the change of $\mathbf{x} \wedge m\dot{\mathbf{x}}$, the angular momentum,
since the other term of the product rule, $\dot{\mathbf{x}} \wedge m\dot{\mathbf{x}}$, is
zero as well. If $\theta$ is the angle from the vertical, the angular momentum is
$ml^2\dot\theta$ and the torque on the right is $-mgl\sin\theta$, both times the unit area.
So

$$
\ddot\theta = -\frac{g}{l}\sin\theta
$$

This is the equation from school, without the assumption that the angle is small. To get it,
Newton's method needed a drawing, a complete list of the forces, and an idea for getting rid
of one of them.

In the program, the two lines with physics are the position and its torque:

```rust
/// Forces: the torque of the weight changes the angular momentum. The rod has no
/// torque.
fn newton() -> Vec<f64> {
    let down = Vector2::new(0.0, -1.0);
    let rate = |state: Motion<f64>| {
        let position = Rotor2::new(state.position).rotate(down * LENGTH);
        let torque = position.wedge(down * (MASS * GRAVITY));
        Motion {
            position: state.velocity,
            velocity: torque.xy / (MASS * LENGTH * LENGTH),
        }
    };
    let start = Motion {
        position: START,
        velocity: 0.0,
    };
    std::iter::successors(Some(start), |&state| Some(rk4_step(state, DT, rate)))
        .map(|state| state.position)
        .take(STEPS as usize + 1)
        .collect()
}
```

`rk4_step` moves the state on by a small step of time. Chapter 3 explains it. `Motion` is a
pair of a position and a velocity; here both are plain numbers.

## With an action: Lagrange

Joseph-Louis Lagrange was proud that his book on mechanics, published in 1788, contained no
drawings. His method needs neither the list of forces nor the pull of the rod. It wants a *coordinate*
that already respects the rod, and here that is the angle $\theta$. Then it wants two
energies, written with the coordinate and its rate, and takes the difference:

$$
L(\theta, \dot\theta) = \frac12 m l^2 \dot\theta^2 + m g l \cos\theta
$$

The first term is the kinetic energy. The second is *minus* the potential energy
$V = -mgl\cos\theta$, the height of the weight below the pivot.

Now take any motion $\theta(t)$ that starts at a given angle and ends at another one after a
given time. It need not obey any law. For each such motion one can add up the value of $L$
over the whole time. The sum is called the **action**:

$$
S = \int L(\theta, \dot\theta)\thinspace dt
$$

The principle says: the real motion is one at which the action is *stationary*. If you
change the motion a little, in any way you like, but keep its two ends, then the action does
not change, to first order. A hiker on a mountain top is at such a point. A small step in
any direction hardly changes the height.

Why this should be so is not obvious at all, and Chapter 9 takes the time to derive it. For
a program it is a recipe. The motion becomes a list of angles at short intervals, the action
becomes a sum, and we look for a list at which no single angle can be improved:

```rust
/// Kinetic minus potential energy, for an angle and its rate.
fn lagrangian(angle: f64, rate: f64) -> f64 {
    MASS * (LENGTH * rate).powi(2) / 2.0 + MASS * GRAVITY * LENGTH * angle.cos()
}

/// The action of a path: the Lagrangian, summed over the time.
fn action(path: &[f64]) -> f64 {
    let part = |pair: &[f64]| lagrangian(pair[0], (pair[1] - pair[0]) / DT) * DT;
    path.windows(2).map(part).sum()
}

/// An action: between two known ends, move the points until the sum stops changing.
fn lagrange(first: f64, last: f64) -> Vec<f64> {
    let along = |i| first + (last - first) * f64::from(i) / f64::from(STEPS);
    let mut path: Vec<f64> = (0..=STEPS).map(along).collect();
    for _ in 0..40_000 {
        for i in 1..path.len() - 1 {
            // The angle at which the sum has no slope, if only this point moves.
            let pull = DT * DT * GRAVITY / LENGTH * path[i].sin();
            path[i] = (path[i - 1] + path[i + 1] + pull) / 2.0;
        }
    }
    path
}
```

Each round visits all points between the ends. It puts each one where the slope of the sum
is zero while its neighbors stand still. After enough rounds nothing moves any more.

The force in the rod never appeared. That is the benefit of the method. The price is that
you cannot ask how strong the rod must be without some extra work, which Chapter 13 does.

## With an energy: Hamilton

William Rowan Hamilton replaced the rate by the momentum that belongs to the angle,
$p = ml^2\dot\theta$, and described the pendulum by its total energy:

$$
H(\theta, p) = \frac{p^2}{2ml^2} - mgl\cos\theta
$$

The two numbers $\theta$ and $p$ are a point in a plane, and $H$ is the height of a
landscape above it. The equations of motion are the two slopes of $H$, one of them with a
minus sign. With $\mathbf{x} = \theta\thinspace \mathbf{e}_1 + p\thinspace \mathbf{e}_2$ they are one
equation:

$$
\dot{\mathbf{x}} = I\thinspace \nabla H
$$

The gradient $\nabla H$ points uphill. The factor $I$ turns it by a right angle. So the
state moves along the contour line, neither up nor down, and the conservation of energy is
visible before anything has been computed. Chapter 15 begins here.

```rust
/// The total energy, for an angle and its momentum.
fn hamiltonian(angle: Dual, momentum: Dual) -> Dual {
    let inertia = Dual::from(MASS * LENGTH * LENGTH);
    let weight = Dual::from(MASS * GRAVITY * LENGTH);
    momentum * momentum / (inertia + inertia) - weight * angle.cos()
}

/// An energy: follow its level line in the plane of angle and momentum.
fn hamilton() -> Vec<f64> {
    let flow = |state| hamilton_flow(hamiltonian, state);
    let start = Vector2::new(START, 0.0);
    std::iter::successors(Some(start), |&state| Some(rk4_step(state, DT, flow)))
        .map(|state| state.x)
        .take(STEPS as usize + 1)
        .collect()
}
```

`hamilton_flow` gets the slopes from dual numbers (Volume 1, Chapter 20). The energy is the
only physics that the program contains.

## Do they agree?

The program lets a pendulum of one meter go at 60 degrees, and prints the angle at nine
moments. Newton and Hamilton start from the first moment. Lagrange's method gets the first
and the last angle, and has to fill in the rest:

```rust
let by_forces = newton();
let by_energy = hamilton();
let (Some(&first), Some(&last)) = (by_forces.first(), by_forces.last()) else {
    return Err("no motion");
};
let by_action = lagrange(first, last);

println!("time   forces   action   energy   (degrees)");
for i in (0..=STEPS as usize).step_by(10) {
    let [a, b, c] = [&by_forces, &by_action, &by_energy].map(|p| p[i].to_degrees());
    println!("{:.1}  {a:7.2}  {b:7.2}  {c:7.2}", DT * i as f64);
}
```

```text
time   forces   action   energy   (degrees)
0.0    60.00    60.00    60.00
0.1    57.58    57.58    57.58
0.2    50.43    50.43    50.43
0.3    38.99    38.99    38.99
0.4    24.04    24.05    24.04
0.5     6.84     6.84     6.84
0.6   -11.02   -11.02   -11.02
0.7   -27.82   -27.82   -27.82
0.8   -42.04   -42.04   -42.04
```

The three columns agree. In one place there is a difference of a hundredth of a degree,
because the action is a sum over 80 intervals and not an integral. Smaller intervals make it
disappear.

We can also ask whether the action is really stationary. Add a bump to the path that
vanishes at both ends, and watch the sum:

```rust
// Disturb the path between its ends: the sum hardly reacts.
let push = |path: &[f64], size: f64| -> Vec<f64> {
    let bump =
        |i: usize| (std::f64::consts::PI * i as f64 / f64::from(STEPS)).sin();
    let moved = path.iter().enumerate();
    moved.map(|(i, angle)| angle + size * bump(i)).collect()
};
println!("\ndisturbance   change of the action");
for size in [-0.2, -0.1, 0.0, 0.1, 0.2] {
    let change = action(&push(&by_action, size)) - action(&by_action);
    println!("{size:11.1}   {change:.4}");
}
```

```text
disturbance   change of the action
       -0.2   0.0544
       -0.1   0.0138
        0.0   0.0000
        0.1   0.0142
        0.2   0.0576
```

Doubling the disturbance makes the change four times as large. This is how a function
behaves near the bottom of a valley, where the slope is zero. At any other path, the change
would be about proportional to the disturbance, and one direction would lower the action.

> [!NOTE]
> The duration of 0.8 seconds was not chosen by chance. If you wait longer than about half a
> period, the action at the real motion is no longer the bottom of a valley but a saddle,
> and the simple search slides away from it, to another motion with the same two ends. The
> principle remains true. Only the word *least* in "principle of least action" becomes
> wrong. Chapters 9 and 11 return to this.

## What each method asks for

| | Newton | Lagrange | Hamilton |
|---|---|---|---|
| asks for | all forces | kinetic and potential energy | total energy |
| state | position, velocity | position, velocity | position, momentum |
| coordinates | vectors | any numbers | any pairs $(q, p)$ |
| constraints | forces to be found | choose better coordinates | as Lagrange |
| conserved quantities | found by insight | from symmetries | from symmetries |
| strong at | friction, contact | deriving equations | long times, theory |

Friction deserves a remark, because it breaks the symmetry between the columns. For Newton,
the resistance of the air is one more force, and the program gets one more term. Lagrange's
and Hamilton's methods begin with energies, and friction has none: the energy that it takes
away goes into heat, which is not a coordinate of the pendulum. There are ways to add it
afterwards, but they are additions. When you compare the methods in later chapters, remember
that Newton's is the only one that covers a brake.

## Why the answer is not obvious

Look at the row "coordinates". Newton's method works with vectors, and an algebra of vectors
can hardly fail to be useful there. Lagrange and Hamilton allow *any* numbers: an angle, a
distance along a wire, the charge on a capacitor. A space whose axes are an angle and a
charge has no lengths and no right angles. But a geometric algebra is built on exactly
these. It starts from the square of a vector, and the square of "three radians plus two
coulombs" means nothing.

So there is a real objection, and it should be stated as strongly as possible: *analytical
mechanics replaced geometry by algebra on purpose, and to bring the geometry back is a step
backward.*

Against it stand two observations.

First, many coordinates that matter **are** geometric. The attitude of a body is the best
example. Described by three angles it is a mess, with a singularity that no choice of angles
avoids. Described by a rotor it is a single object with clear rules.

Second, phase space does have a geometry of its own, only not one of lengths. The product of
$\theta$ and $p$ has a meaning, energy times time, even though neither has a length. So
phase space has *areas*, and areas are what the outer product measures.

Neither observation proves anything. They only show that the question is worth asking.

## The claims

We turn the question into five claims, each precise enough to fail.

1. **Rotors are good coordinates.** The Lagrangian of a rigid body can be written and varied
   with a rotor as the coordinate, without angles, and the equations are shorter and free of
   singularities. *Fails if* the condition $R\widetilde{R} = 1$ costs more than the angles
   did. Tested in Chapters 11 and 13.

2. **Conserved quantities come out as the right objects.** The theorem that connects
   symmetries with conservation laws delivers momentum as a vector and angular momentum as a
   bivector, in one calculation each. *Fails if* one has to go back to components to get
   there. Tested in Chapter 12.

3. **Phase space is best described by bivectors.** Hamilton's equations, Poisson brackets
   and the preservation of area follow from one bivector. *Fails if* the metric that a
   geometric algebra brings along leaves traces in the results. Tested in Chapters 15 and 16.

4. **The structure survives in programs.** Integrators built from rotors and shears conserve
   what the exact motion conserves, for long times, at no extra cost. *Fails if* a standard
   method does as well with the same amount of work. Tested in Chapters 17, 18 and 20.

5. **It helps in general.** Also for systems with arbitrary coordinates, the algebra is a
   better language than ordinary functions and matrices. *Fails if* the programs become
   longer, or if the multivectors in them do nothing. Tested in Chapters 9, 13, 14 and 19.

You may suspect already that the last claim will not do well. We will see.

For each claim we compare with a competent opponent. It is easy to win against a clumsy
version of the usual method. So Chapter 21 compares rotors not only with Euler's angles but
also with quaternions and matrices, and in phase space with the tool that specialists use,
which is called differential forms.

## At work: which method would an engineer choose?

**A crane.** The load hangs on a rope whose length changes, and the wind pushes it. There is
friction in the motors, and the question is how strong the rope must be. All of this is
about forces. Use Newton.

**A robot arm with six joints.** The joints force the parts to move together in a
complicated way, and nobody wants to know the forces inside the bearings. The coordinates
are six angles. The two energies are easy to write down, and the equations follow by a
recipe that a program can carry out. Use Lagrange. In robotics, this is what the textbooks
do, although the fastest programs go back to Newton (Volume 4, Chapter 9).

**The solar system.** There is no friction. The question is whether a planet will leave its
orbit in a hundred million years. No method can compute the positions for such a time, but
one can ask which regions of the map can be reached. Use Hamilton, together with an
integrator that respects the map.

**Computer science.** The three methods are also three interfaces. Newton's says: give me a
function from states to rates. Lagrange's: give me a function from paths to numbers, and I
optimize it. Hamilton's: give me one function of the state, and I derive the rest. The
second one is close to what is done when a neural network is trained, and the third to
declaring *what* is conserved and leaving the *how* to the library. The library of this book
has a function for each: `rk4_step`, `lagrange::accelerations` and `hamilton_flow`.

## Common confusions

**"Which of the three is the true law?"** They are equivalent wherever all three apply. From
each of them the other two can be derived. Which one is called the foundation is a matter of
taste for a pendulum. Beyond mechanics, the formulations of Lagrange and Hamilton turned out
to be the ones that could be extended, to fields and to quantum theory.

**"How does the pendulum know where it will end?"** The principle of stationary action
sounds as if nature planned ahead. But the condition holds for every short piece of the
motion as well, and for a very short piece it is a statement about here and now. Chapter 9
shows that it is the same statement as Newton's.

**"Why is $L$ the difference of the energies and not the sum?"** Because it works. The sum
is the energy, which is constant along the motion and says nothing about its shape. Chapter
9 derives the minus sign.

## Summary

- Newton's method starts from forces, Lagrange's from the action of whole paths, Hamilton's
  from the energy as a function of the state.
- The outer product with $\mathbf{x}$ removes the unknown force of a rod.
- The three methods give the same motion. They differ in what they ask for and where they
  are strong.
- Lagrange and Hamilton allow coordinates without geometric meaning. Therefore it is an open
  question whether an algebra of lengths and planes helps them.
- The volume tests five claims, and Chapter 21 gives the result.

## Exercises

1. Write the equation of motion for a pendulum in a train that brakes with the constant
   acceleration $\mathbf{a}$, seen from inside the train. Around which direction does it
   swing?
   *Hint:* inside the train there is an additional force $-m\mathbf{a}$. Add it to the
   weight before you multiply with $\mathbf{x}\thinspace \wedge$.

2. Add the resistance of the air, $-k\dot{\mathbf{x}}$, to the function `newton`. By how
   much does the angle after 0.8 seconds change for $k = 0.2$ kg/s?
   *Hint:* its torque is $-k\thinspace \mathbf{x} \wedge \dot{\mathbf{x}}$, which is
   $-kl^2\dot\theta$ times the unit area.

3. Change `DURATION` to 1.5 seconds, with 150 steps. What does the method with the action
   return? Is it a motion of the pendulum? *Hint:* print the largest angle after 1,000,
   3,000, 10,000 and 40,000 rounds. Then start `newton` with the initial rate of the path
   that you found.

4. For a ball that falls straight down, $H = \frac{p^2}{2m} + mgq$. Draw some contour lines
   of $H$ in the plane of $q$ and $p$. What is the path of the state, and in which direction
   does it run?
   *Hint:* solve $H = E$ for $q$.

5. Which method would you use for a yo-yo, for a car on a wet road and for a guitar string?
   Give a reason for each choice.
   *Hint:* where is friction important, and where would unknown forces be in the way?
