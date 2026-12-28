# Chapter 5 · Orbits

In 1609 Kepler announced that Mars moves on an ellipse with the Sun in one focus. Newton
derived the ellipse from the inverse square law, and since then the derivation has been a
rite of passage: a differential equation, a clever substitution, an integral.

There is a shorter way. The Kepler problem has more conserved quantities than it needs. Once
we have them all, the shape of the orbit is an identity between products of vectors, and no
differential equation is solved at all.

**In this chapter you will learn:**

- how the angular momentum confines an orbit to a plane;
- how a second conserved quantity, the eccentricity vector, appears from one multiplication;
- how to read circle, ellipse, parabola and hyperbola from a single equation;
- how to describe an orbit by numbers that do not change;
- what a small disturbance does to an orbit, and what it does to Mercury.

## The plane of the orbit

A planet moves around a star that is so heavy that we can take it as fixed. We divide the
equation of motion by the mass of the planet, and write $k = GM$ for the strength of the
star:

$$
\ddot{\mathbf{x}} = -\frac{k}{r^2}\thinspace \hat{\mathbf{x}}, \qquad r = \lVert\mathbf{x}\rVert, \quad \hat{\mathbf{x}} = \frac{\mathbf{x}}{r}
$$

The force points to the center, so by Chapter 4 the angular momentum is constant. We divide
it by the mass, too, and call it $h$:

$$
h = \mathbf{x} \wedge \dot{\mathbf{x}}
$$

It is a plane with an orientation, and twice the area that is swept per second. Its area is
$\lVert h\rVert$.

This bivector has a second form, and the rest of the chapter depends on it. Write the
velocity as the derivative of $r\thinspace \hat{\mathbf{x}}$. This is
$\dot r\thinspace \hat{\mathbf{x}} + r\thinspace \dot{\hat{\mathbf{x}}}$, and the first part has no area with
$\mathbf{x}$. So $h = r^2\thinspace \hat{\mathbf{x}} \wedge \dot{\hat{\mathbf{x}}}$. A unit vector
can only change at right angles to itself, and for perpendicular vectors the outer product
is the geometric product:

$$
h = r^2\thinspace \hat{\mathbf{x}}\thinspace \dot{\hat{\mathbf{x}}}
$$

## The eccentricity vector

Now multiply the acceleration by $h$ in this form. The two powers of $r$ cancel, and
$\hat{\mathbf{x}}\hat{\mathbf{x}} = 1$ does the rest:

$$
\ddot{\mathbf{x}}\thinspace h = -\frac{k}{r^2}\thinspace \hat{\mathbf{x}}\enspace r^2\thinspace \hat{\mathbf{x}}\thinspace \dot{\hat{\mathbf{x}}} = -k\thinspace \dot{\hat{\mathbf{x}}}
$$

Vectors in the plane of a bivector anticommute with it, so the left side is also
$-h\thinspace \ddot{\mathbf{x}}$, and

$$
h\thinspace \ddot{\mathbf{x}} = k\thinspace \dot{\hat{\mathbf{x}}}
$$

Since $h$ is constant, both sides are derivatives. The left one belongs to
$h\thinspace \dot{\mathbf{x}}$, the right one to $k\thinspace \hat{\mathbf{x}}$. The two quantities change by
the same amount, and their difference never changes. Divide it by $k$, and give it a name:

$$
\mathbf{e} = \frac{h\thinspace \dot{\mathbf{x}}}{k} - \hat{\mathbf{x}}
$$

This is the **eccentricity vector**. It is also named after Laplace, Runge and Lenz, none of
whom was the first to find it.

Look for the place where the inverse square law was used. It was used once, when the $r^2$
of the angular momentum canceled the $1/r^2$ of the force. With any other power, a factor
would be left over, the right side would not be a derivative, and there would be no such
vector. Every central force conserves the plane and the area law. This vector is special to
gravity, and to the electric force between two charges.

![At every point of the orbit, the unit vector along the position and the turned velocity differ by the same vector, the eccentricity vector.](../images/ch05-eccentricity.svg)

What does it mean? $h\thinspace \dot{\mathbf{x}}$ is the velocity, turned by a right angle and
stretched. So the equation says something about the velocity: turned by 90 degrees, it is
the sum of a vector of constant length that follows the planet and a constant vector. Drawn
from one point, the velocities of a planet lie on a circle. Hamilton discovered this in 1846
and named the curve a *hodograph*. You can see it in the figure if you slide all green
arrows to a common starting point.

## The shape

We know that $\mathbf{e}$ is constant. To see the orbit, we take the dot product of
$\mathbf{x}$ with $\mathbf{e} + \hat{\mathbf{x}} = h\thinspace \dot{\mathbf{x}}/k$. On the left we
get $\mathbf{e}\cdot\mathbf{x} + r$. On the right we need the scalar part of
$\mathbf{x}\thinspace h\thinspace \dot{\mathbf{x}}$. In a scalar part the factors can be rotated in a circle,
so it is the scalar part of $\dot{\mathbf{x}}\thinspace \mathbf{x}\thinspace h$. The bivector in
$\dot{\mathbf{x}}\thinspace \mathbf{x}$ is $-h$, and $-h^2 = \lVert h\rVert^2$. Together:

$$
r + \mathbf{e}\cdot\mathbf{x} = \frac{\lVert h\rVert^2}{k}
$$

Let $\theta$ be the angle between $\mathbf{x}$ and $\mathbf{e}$, and $e$ the length of
$\mathbf{e}$. Then

$$
r = \frac{\lVert h\rVert^2 / k}{1 + e\cos\theta}
$$

This is the equation of a conic section in polar coordinates, with the center of the force
in a focus. We have not solved a differential equation. We found two constants and
multiplied them.

The formula tells the whole story:

| $e$ | Shape | Energy |
|---|---|---|
| $0$ | circle: $r$ is the same for all angles | lowest possible for this $h$ |
| between $0$ and $1$ | ellipse | negative |
| $1$ | parabola: $r$ grows without limit toward $\theta = 180°$ | zero |
| greater than $1$ | hyperbola: some directions are never reached | positive |

The distance is smallest for $\theta = 0$. So $\mathbf{e}$ points to the place of the
closest approach, the *perihelion* if the center is the Sun. Its length is what astronomers
call the eccentricity.

The last column follows from the square of the vector. Squaring
$\mathbf{e} = h\thinspace \dot{\mathbf{x}}/k - \hat{\mathbf{x}}$ gives three terms, and you will do
it in Exercise 2. With the energy per mass, $E = \frac12\dot{\mathbf{x}}^2 - k/r$, the
result is

$$
e^2 = 1 + \frac{2E\thinspace \lVert h\rVert^2}{k^2}
$$

For an ellipse, the longest diameter is the sum of the smallest and the largest distance.
Half of it is

$$
a = -\frac{k}{2E}
$$

The size of the orbit depends on the energy alone. Throw several stones from the same place
with the same speed in different directions, and (if the ground is not in the way) they all
come back at the same time. The area of an ellipse is $\pi ab$, and $\frac12\lVert h\rVert$
is swept per second. The quotient is the time for one revolution, $T = 2\pi\sqrt{a^3/k}$,
Kepler's third law.

## Checking with a computer

The library writes $h$, $E$ and $\mathbf{e}$ in the same way as the text does:

```rust
/// What does not change along an orbit.
impl State {
    /// The angular momentum per mass, `h = x ∧ v`: twice the area swept per second.
    pub fn area_rate(self) -> Bivector3 {
        self.position.wedge(self.velocity)
    }

    /// The energy per mass, `½ v² - k/r`.
    pub fn energy(self, gravity: f64) -> f64 {
        0.5 * self.velocity.length_squared() - gravity / self.position.length()
    }

    /// The vector `h v / k - x / r`. It points to the lowest point of the orbit, and
    /// its length is the eccentricity.
    pub fn eccentricity(self, gravity: f64) -> Vector3 {
        let turned = (self.area_rate() * self.velocity).vector;
        turned / gravity - self.position / self.position.length()
    }
}
```

`State` is the type of Volume 1, Chapter 23: a position and a velocity in space. The product
of the bivector and the vector is an odd element, a vector and a trivector. The trivector
part is zero, because the velocity lies in the plane $h$.

To test the formulas, the example does *not* use them. It takes many small steps with the
method of Runge and Kutta, as in Chapter 3, and prints what should be constant:

```rust
let start = State {
    position: Vector3::new(1.0, 0.0, 0.5),
    velocity: Vector3::new(-0.3, 0.8, 0.2),
};
println!("time      r       h                              e");
for time in [0.0, 2.0, 4.0, 6.0, 8.0] {
    let state = after(start, time, 4_000);
    let r = state.position.length();
    let (h, e) = (state.area_rate(), state.eccentricity(GRAVITY));
    println!("{time:3}  {r:7.4}   {h:.4}   {e:.4}");
}
```

```text
time      r       h                              e
  0   1.1180   -0.4000 e23 - 0.3500 e31 + 0.8000 e12   -0.1844 e1 + 0.1600 e2 - 0.0222 e3
  2   0.7424   -0.4000 e23 - 0.3500 e31 + 0.8000 e12   -0.1844 e1 + 0.1600 e2 - 0.0222 e3
  4   1.1455   -0.4000 e23 - 0.3500 e31 + 0.8000 e12   -0.1844 e1 + 0.1600 e2 - 0.0222 e3
  6   1.1368   -0.4000 e23 - 0.3500 e31 + 0.8000 e12   -0.1844 e1 + 0.1600 e2 - 0.0222 e3
  8   0.7410   -0.4000 e23 - 0.3500 e31 + 0.8000 e12   -0.1844 e1 + 0.1600 e2 - 0.0222 e3
```

The distance changes, and the plane and the vector do not. Then the shape, at a hundred
places along the orbit:

```rust
let e = start.eccentricity(GRAVITY);
let size = start.area_rate().area_squared() / GRAVITY;
let worst = (0..100)
    .map(|i| after(start, 0.08 * f64::from(i), 1_000).position)
    .map(|x| (x.length() + e.dot(x) - size).abs())
    .fold(0.0, f64::max);
println!("\nr + e·x = h²/k = {size:.4}, largest deviation {worst:.0e}");
```

```text
r + e·x = h²/k = 0.9225, largest deviation 4e-10
```

## Where on the orbit?

The shape does not say *when*. For this there is no formula that you could write down with
roots and sines. In Volume 1, Chapter 23 we used an angle $\varphi$, seen from the *center*
of the ellipse, in which the time is simple:

$$
\frac{2\pi}{T}\thinspace t = \varphi - e\sin\varphi
$$

This is **Kepler's equation**. It gives the time for each angle, and we need the angle for
each time. `Orbit::at` solves it by Newton's method, with the derivative from a dual number.

What was missing there was the way back: from a state to the orbit. An observation gives a
position and a velocity, and we want to know the ellipse. Now we have it. The half axis
comes from the energy, the eccentricity and the direction of the lowest point from
$\mathbf{e}$, the plane from $h$:

```rust
impl Orbit {
    /// The orbit of a satellite that is seen in this state, and the time since its last
    /// passage through the lowest point.
    ///
    /// `None` if the satellite is too fast to return, or falls straight down.
    pub fn through(state: State, gravity: f64) -> Option<(Self, f64)> {
        let half_axis = -gravity / (2.0 * state.energy(gravity));
        let toward = state.eccentricity(gravity);
        let e = toward.length();
        // A circle has no lowest point: start counting here.
        let (lowest, e) = if e < 1e-12 {
            (state.position, 0.0)
        } else {
            (toward, e)
        };
        // A quarter turn onward, in the direction of the motion.
        let ahead = lowest.contract(state.area_rate());
        let orbit = Self::new(aim(lowest, ahead)?, half_axis, e, gravity)?;

        let Vector3 { x, y, .. } = orbit.frame.inverse().rotate(state.position);
        let width = (1.0 - e * e).sqrt();
        let angle = (y / width).atan2(x + half_axis * e);
        let turned = (angle - e * angle.sin()).rem_euclid(TAU);
        Some((orbit, turned / TAU * orbit.period()))
    }

    /// The eccentricity, between 0 and 1.
    pub fn eccentricity(&self) -> f64 {
        self.eccentricity
    }

    /// Half of the ellipse's length.
    pub fn half_axis(&self) -> f64 {
        self.half_axis
    }
}
```

`lowest.contract(h)` turns the direction to the lowest point by a right angle onward, and
`aim` from Volume 1 builds the rotor that takes $\mathbf{e}_1$ and $\mathbf{e}_2$ to these
two directions. The last lines are Kepler's equation in the easy direction.

With this, the future is one call away. A hundred units of time are 16 revolutions:

```rust
let (orbit, since) = Orbit::through(start, GRAVITY).ok_or("not an ellipse")?;
println!(
    "half axis {:.4}, period {:.4}",
    orbit.half_axis(),
    orbit.period()
);
let formula = orbit.at(since + 100.0).ok_or("Kepler's equation")?;
let steps = after(start, 100.0, 200_000);
println!("at time 100, by formula: {:.6}", formula.position);
println!("at time 100, by steps:   {:.6}", steps.position);
```

```text
half axis 0.9815, period 6.1096
at time 100, by formula: -0.694338 e1 + 0.150411 e2 - 0.281364 e3
at time 100, by steps:   -0.694338 e1 + 0.150411 e2 - 0.281364 e3
```

The first program jumped, and the second one took 200,000 steps.

### Six numbers for an orbit

Catalogs of satellites and comets do not list positions and velocities, since those are out
of date after a minute. They list six numbers, and none of them changes for an undisturbed
orbit. Five can be read off from $h$ and $\mathbf{e}$. The sixth also needs the position at
one moment:

| Name | Meaning | From our quantities |
|---|---|---|
| half axis $a$ | size | $-k/2E$ |
| eccentricity $e$ | shape | length of $\mathbf{e}$ |
| inclination $i$ | tilt of the plane against the equator | $\cos i = \hat h \cdot \mathbf{e} _{12}$ |
| longitude of the node | where the orbit crosses the equator northward | the common line of the planes $h$ and $\mathbf{e} _{12}$ |
| argument of the perigee | from the node to the lowest point | angle between that line and $\mathbf{e}$ |
| time of the passage | where the satellite is now | Kepler's equation |

These numbers are good for a catalog and bad for a program. For a circular orbit the lowest
point does not exist, and for an orbit above the equator there is no node. Then one or two
of the angles jump wildly when the orbit changes a little. The pair $h$ and $\mathbf{e}$ has
no such cases. If you write a program, store the vectors, and calculate the angles only for
people who ask for them.

## Disturbed orbits

Real orbits are never undisturbed. Other planets pull, the Earth is not a perfect ball, and
a low satellite loses speed in thin air. Add a small acceleration $\mathbf{f}$:

$$
\ddot{\mathbf{x}} = -\frac{k}{r^2}\thinspace \hat{\mathbf{x}} + \mathbf{f}
$$

Then $h$ and $\mathbf{e}$ are no longer constant, but they change slowly. That makes them
the right variables to watch. The product rule, applied to the definitions, gives

$$
\dot h = \mathbf{x} \wedge \mathbf{f}, \qquad k\thinspace \dot{\mathbf{e}} = \dot h\thinspace \dot{\mathbf{x}} + h\thinspace \mathbf{f}
$$

At every instant there is an ellipse on which the planet *would* move on if the disturbance
stopped now. It is called the *osculating* orbit, and the two equations say how it changes.
(If $\mathbf{f}$ points out of the plane, both terms on the right have a trivector part. The
sum has none.)

An example that we can finish by hand: a small extra attraction that falls off with the
third power of the distance,

$$
\mathbf{f} = -\frac{k\beta}{r^3}\thinspace \hat{\mathbf{x}}
$$

It points to the center, so $\dot h = 0$, and only $h\thinspace \mathbf{f}$ remains. How much does
$\mathbf{e}$ change in one revolution? We take the angle $\theta$ as our clock. The area law
says $dt = r^2\thinspace d\theta/\lVert h\rVert$. With the unit bivector $\hat h$ and the equation of
the orbit,

$$
\frac{d\mathbf{e}}{d\theta} = -\frac{\beta}{r}\thinspace \hat h\thinspace \hat{\mathbf{x}} = -\frac{\beta k}{\lVert h\rVert^2}\thinspace (1 + e\cos\theta)\thinspace \hat h\thinspace \hat{\mathbf{x}}
$$

Now add this up around the orbit. The average of $\hat{\mathbf{x}}$ alone is zero. The
average of $\hat{\mathbf{x}}\cos\theta$ is half of the unit vector in the direction of
$\mathbf{e}$. So the total change in one revolution is

$$
\Delta\mathbf{e} = -\frac{\pi k\beta}{\lVert h\rVert^2}\enspace \hat h\thinspace \mathbf{e} = \frac{\pi k\beta}{\lVert h\rVert^2}\enspace \mathbf{e}\thinspace \hat h
$$

The last product is $\mathbf{e}$, turned by a right angle in the direction of the motion. A
small change at right angles to a vector turns it and leaves its length alone. The ellipse
keeps its shape, and in each revolution it turns in its plane by the angle
$\pi k\beta/\lVert h\rVert^2$.

![Under a small extra attraction, the closest point of the orbit moves on by the same angle in every revolution, and the ellipse becomes a rosette.](../images/ch05-rosette.svg)

## At work: Mercury

`ch05_perihelion` measures this angle. It follows the orbit from one closest point to the
next. The closest point lies where $\mathbf{x}\cdot\dot{\mathbf{x}}$ changes its sign, and
the last step has to end exactly there. Newton's method finds the right length for it:

```rust
/// The angle between two passages through the point closest to the center, minus 2π.
///
/// The orbit starts at that point. `pull` is the attraction as a function of the
/// distance.
fn advance(start: State, dt: f64, pull: impl Fn(f64) -> f64) -> Option<f64> {
    let change = |state: State| {
        let r = state.position.length();
        Motion {
            position: state.velocity,
            velocity: state.position * (-pull(r) / r),
        }
    };
    let step = |state: &State| Some(rk4_step(*state, dt, change));
    // Negative on the way in, positive on the way out.
    let outward = |state: &State| state.position.dot(state.velocity);

    let on_the_way_in = |state: &State| outward(state) < 0.0;
    let before = std::iter::successors(Some(start), step)
        .skip_while(|state| !on_the_way_in(state))
        .take_while(on_the_way_in)
        .last()?;
    // The rest of the last step, with three corrections by Newton's method.
    let there = (0..3).fold(before, |state, _| {
        let Motion { position, velocity } = change(state);
        let slope = position.length_squared() + state.position.dot(velocity);
        rk4_step(state, -outward(&state) / slope, change)
    });
    Some((start.position * there.position).angle())
}
```

```text
  β        measured      π k β / h²
  0.1    0.22052937    0.20943951
 0.01    0.02104926    0.02094395
0.001    0.00209544    0.00209440
    0    0.00000000    0.00000000
```

For $\beta = 0.1$ the formula is 5% off, for 0.01 half a percent, for 0.001 half a
thousandth. The error of the formula shrinks in proportion to the disturbance. This is what
we expect from a calculation that takes only the first power of $\beta$ into account. The
last line is the check of the program itself: without a disturbance the ellipse stands
still, to eight decimals.

The most famous ellipse of this kind belongs to Mercury. Its perihelion moves by about 574
seconds of arc per century, as seen from the stars. The pull of the other planets explains
531 of them. In 1859 Urbain Le Verrier noticed that a small rest was missing, and
astronomers searched for an unknown planet close to the Sun. They did not find any. In 1915
Einstein calculated the rest from general relativity. For slow motion, his theory adds a
term $3k\lVert h\rVert^2/(c^2r^4)$ to the attraction, where $c$ is the speed of light. We
take this from the textbooks, and do not derive it. With real values for the Sun and for
Mercury:

```rust
// Lengths in millions of kilometers, times in days.
let day: f64 = 86_400.0;
let sun = 1.327_124_4e11 * day * day * 1e-18;
let light = 299_792.458 * day * 1e-6;
let (half_axis, e) = (57.909, 0.205_63);
let closest = half_axis * (1.0 - e);
let start = Motion {
    position: Vector2::E1 * closest,
    velocity: Vector2::E2 * (sun * (1.0 + e) / closest).sqrt(),
};
let h = start.position.wedge(start.velocity).xy;
// What general relativity adds to the attraction.
let extra = 3.0 * sun * (h / light).powi(2);
let pull = |r: f64| sun / (r * r) + extra / r.powi(4);
let turn = advance(start, 0.01, pull).ok_or("no closest point")?;
let period = TAU * (half_axis.powi(3) / sun).sqrt();
let per_century = turn * 36_525.0 / period;
let seconds = per_century.to_degrees() * 3600.0;
println!(
    "\nMercury: period {period:.2} days, {seconds:.1} seconds of arc per century"
);
```

```text
Mercury: period 87.97 days, 43.0 seconds of arc per century
```

The missing 43 seconds. In one revolution this is a tenth of a second of arc, the size of a
coin seen from 40 kilometers. The program can resolve it because it compares one passage
with the next, and because the error of a method of order 4 is far smaller still.

**For computer science:** the function `advance` finds an *event* in a simulation, a moment
that lies between two steps. The pattern is always the same: a function whose sign changes
at the event, ordinary steps until it does, and then a search for the zero with a step of
variable length. Contacts, switches and ground passes of satellites are found in this way.

## Common confusions

**"The planet moves faster near the Sun because the force is larger there."** The force is
larger, but the reason for the speed is the energy: the planet has fallen. At the closest
point the force is at right angles to the motion and does not change the speed at all.

**"The vector $\mathbf{e}$ points to the center of the ellipse."** It points the other way,
from the Sun to the *near* end. The center of the ellipse is at $-a\thinspace \mathbf{e}$.

**"An orbit is always closed."** Among all central forces, only two give closed orbits for
all starting values: $1/r^2$ and the force of a spring, which grows in proportion to $r$.
That is a theorem of Bertrand. The rosette is the normal case, and the ellipse is the
exception. The next chapter shows how closely the two exceptions are related.

**"The angular momentum is a vector along the axis."** In most books it is. The formula for
$\mathbf{e}$ then contains a cross product, and the direction has to be found with the right
hand. Here $h$ is the plane in which everything happens.

## Summary

- A central force conserves $h = \mathbf{x}\wedge\dot{\mathbf{x}}$, the plane of the orbit
  and the area law.
- The inverse square law conserves a vector as well,
  $\mathbf{e} = h\thinspace \dot{\mathbf{x}}/k - \hat{\mathbf{x}}$. It points to the closest
  approach, and its length is the eccentricity.
- The dot product of $\mathbf{x}$ with this equation is the equation of the orbit,
  $r + \mathbf{e}\cdot\mathbf{x} = \lVert h\rVert^2/k$.
- Energy gives the half axis, $a = -k/2E$, and the period. A single state is enough to know
  the orbit forever.
- A small extra force changes $h$ and $\mathbf{e}$ slowly. An extra attraction with $1/r^3$
  turns the ellipse in its plane.

## Exercises

1. A stone leaves the point $\mathbf{x} = \mathbf{e}_1$ with the velocity
   $\mathbf{v} = v\thinspace \mathbf{e}_2$, and $k = 1$. Calculate $h$ and $\mathbf{e}$. For which
   $v$ is the orbit a circle, an ellipse, a parabola?
   *Hint:* $\mathbf{e} _{12}\thinspace \mathbf{e}_2 = \mathbf{e}_1$.

2. Square $\mathbf{e} = h\thinspace \dot{\mathbf{x}}/k - \hat{\mathbf{x}}$, and derive the relation
   between $e$, $E$ and $\lVert h\rVert$.
   *Hint:* the mixed term is $-2\thinspace \hat{\mathbf{x}}\cdot(h\thinspace \dot{\mathbf{x}})/k$, and you
   know $\mathbf{x}\cdot(h\thinspace \dot{\mathbf{x}})$ from the text.

3. Show that the velocities of a planet lie on a circle. What are its center and its radius?
   *Hint:* solve the definition of $\mathbf{e}$ for $\dot{\mathbf{x}}$ by dividing by $h$.

4. A satellite moves on a circle. A short push increases its speed by 1%. Where is the
   lowest point of the new orbit? By how much does the half axis change?
   *Hint:* energy.

5. Air drag is an acceleration $\mathbf{f} = -\gamma\thinspace \dot{\mathbf{x}}$. Show that the plane
   of the orbit does not change, and that $\lVert h\rVert$ decays exponentially.
   *Hint:* $\dot h = \mathbf{x} \wedge \mathbf{f}$.

6. Repeat the derivation of $\Delta\mathbf{e}$ for the relativistic term,
   $\mathbf{f} = -3k\lVert h\rVert^2\thinspace \hat{\mathbf{x}}/(c^2r^4)$. Show that the angle per
   revolution is $6\pi k^2/(c^2\lVert h\rVert^2)$, and check it with the example.
   *Hint:* now $(1 + e\cos\theta)^2$ appears. Only the term with $2e\cos\theta$ survives.
