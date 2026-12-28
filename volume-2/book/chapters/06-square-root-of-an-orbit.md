# Chapter 6 · The Square Root of an Orbit

A comet that almost hits the Sun is a nightmare for an integrator. The force grows without
limit, and the time step has to shrink accordingly. If the comet does hit the Sun, the
equation of motion stops making sense altogether.

There is a change of variables that removes the problem completely, and it is one of the
most surprising facts in mechanics. Take the square root of the orbit, and watch the passage
near the Sun in slow motion. In the new variables the comet is a weight on a spring: a
harmonic oscillator, the simplest system there is. Even a collision is nothing special. The
weight passes through its rest position.

**In this chapter you will learn:**

- how squaring turns an ellipse around its center into an ellipse around a focus;
- how to derive the equation of an oscillator from the inverse square law in four lines;
- how the same idea works in space, where complex numbers do not reach;
- where Kepler's equation comes from;
- how to compute near misses without tiny steps.

## Squaring an ellipse

There are two kinds of ellipses in mechanics. A weight on a spring moves on an ellipse with
the spring's rest position in the *center*. A planet moves on an ellipse with the Sun in a *focus*.
As curves, both are ellipses. As motions they seem to have nothing in common.

Take the first kind, and write its points as even elements of the plane, which are complex
numbers:

$$
U = a\cos s + b\thinspace I\sin s
$$

Then square every point:

![Squaring every point of an ellipse around its center gives an ellipse around a focus. Dots at equal steps of the parameter s are crowded far from the focus and spread out close to it.](../images/ch06-square.svg)

The result is again an ellipse, and now the origin is a focus. You can prove it with the
double angle formulas (Exercise 1), or test it with the oldest definition of the ellipse:
the sum of the distances to the two foci is the same for all points.

```rust
let (a, b) = (1.0, 0.6);
let focus = Vector2::E1 * (a * a - b * b);
println!(
    "   s          U                  x = U²e1           distances to the foci"
);
for eighth in 0..=8 {
    let s = PI * f64::from(eighth) / 8.0;
    let u = Even2::from(a * s.cos()) + Even2::from(Bivector2::I * (b * s.sin()));
    // In the plane, U e1 Ũ is the same as U U e1.
    let x = u * u * Vector2::E1;
    let (r, other) = (x.length(), (x - focus).length());
    let sum = r + other;
    // Rounding before adding 0.0 removes the sign of a tiny negative number.
    let round = |x: f64| (x * 1e4).round() / 1e4 + 0.0;
    let [c, d, x, y] = [u.scalar, u.bivector.xy, x.x, x.y].map(round);
    println!(
        "{s:5.2}   {c:7.4} {d:+.4} I   {x:7.4} e1 {y:+.4} e2   \
         {r:.4} + {other:.4} = {sum:.4}"
    );
}
```

```text
  s          U                  x = U²e1           distances to the foci
0.00    1.0000 +0.0000 I    1.0000 e1 +0.0000 e2   1.0000 + 0.3600 = 1.3600
0.39    0.9239 +0.2296 I    0.8008 e1 -0.4243 e2   0.9063 + 0.4537 = 1.3600
0.79    0.7071 +0.4243 I    0.3200 e1 -0.6000 e2   0.6800 + 0.6800 = 1.3600
1.18    0.3827 +0.5543 I   -0.1608 e1 -0.4243 e2   0.4537 + 0.9063 = 1.3600
1.57    0.0000 +0.6000 I   -0.3600 e1 +0.0000 e2   0.3600 + 1.0000 = 1.3600
1.96   -0.3827 +0.5543 I   -0.1608 e1 +0.4243 e2   0.4537 + 0.9063 = 1.3600
2.36   -0.7071 +0.4243 I    0.3200 e1 +0.6000 e2   0.6800 + 0.6800 = 1.3600
2.75   -0.9239 +0.2296 I    0.8008 e1 +0.4243 e2   0.9063 + 0.4537 = 1.3600
3.14   -1.0000 +0.0000 I    1.0000 e1 +0.0000 e2   1.0000 + 0.3600 = 1.3600
```

Look at the first and the last line. While $U$ goes halfway around its ellipse, $U^2$ goes
all the way around, because $U$ and $-U$ have the same square.

So the shapes fit. Does the *motion* fit as well? A weight on a spring obeys
$\ddot U = -\omega^2 U$. If we square its motion, do we get a planet?

## Changing the clock

Not quite. The planet is fast near the Sun and slow far away, and the squared weight has a
different timing. But the clock is ours to choose. Let the new time $s$ run so that

$$
dt = r\thinspace ds
$$

Far from the Sun, a unit of $s$ is a long time. Close to the Sun it is a short one. If a
program makes equal steps in $s$, it makes automatically small steps in $t$ where the comet
is close to the Sun. We write a prime for the derivative with respect to $s$. By the chain
rule, it is $r$ times the derivative with respect to $t$.

Now the square root. We write the position as

$$
\mathbf{x} = U\thinspace \mathbf{e}_1\thinspace \widetilde{U}
$$

with an even element $U$. You know this formula for rotors. Here $U$ may have any length,
and the length of $\mathbf{x}$ is

$$
r = U\widetilde{U}
$$

So $U$ rotates $\mathbf{e}_1$ and stretches it. In the plane,
$\mathbf{e}_1\widetilde{U} = U\mathbf{e}_1$, so $\mathbf{x} = U^2\mathbf{e}_1$, and $U$
really is a square root. We keep the first form, because it will also work in space.

How does $U$ have to change so that $\mathbf{x}$ moves with the velocity
$\mathbf{v} = \dot{\mathbf{x}}$? Try

$$
U' = \tfrac12\thinspace \mathbf{v}\thinspace U\thinspace \mathbf{e}_1
$$

and check it with the product rule. The reverse of the right side is
$\frac12\thinspace \mathbf{e}_1\widetilde{U}\mathbf{v}$, and $\mathbf{e}_1\mathbf{e}_1 = 1$:

$$
\mathbf{x}' = U'\thinspace \mathbf{e}_1\thinspace \widetilde{U} + U\thinspace \mathbf{e}_1\thinspace \widetilde{U}' = \tfrac12\thinspace \mathbf{v}\thinspace U\widetilde{U} + \tfrac12\thinspace U\widetilde{U}\thinspace \mathbf{v} = r\thinspace \mathbf{v}
$$

This is what the chain rule requires.

## The equation of a spring

Differentiate once more. By the product rule,

$$
U'' = \tfrac12\thinspace \mathbf{v}'\thinspace U\thinspace \mathbf{e}_1 + \tfrac12\thinspace \mathbf{v}\thinspace U'\thinspace \mathbf{e}_1
$$

In the second term we insert $U'$. The two $\mathbf{e}_1$ cancel, and
$\mathbf{v}\mathbf{v} = v^2$ is a number:

$$
\tfrac12\thinspace \mathbf{v}\thinspace U'\thinspace \mathbf{e}_1 = \tfrac14\thinspace v^2\thinspace U
$$

In the first term, $\mathbf{v}'$ is $r$ times the acceleration,
$\mathbf{v}' = -k\thinspace \mathbf{x}/r^2$. We write $\mathbf{x}$ as
$U\thinspace \mathbf{e}_1\thinspace \widetilde{U}$, and once more almost everything cancels:

$$
\tfrac12\thinspace \mathbf{v}'\thinspace U\thinspace \mathbf{e}_1 = -\frac{k}{2r^2}\thinspace U\thinspace \mathbf{e}_1\thinspace \widetilde{U}U\thinspace \mathbf{e}_1 = -\frac{k}{2r}\thinspace U
$$

The sum of both is

$$
U'' = \tfrac12\Big(\tfrac12v^2 - \frac{k}{r}\Big)\thinspace U = \frac{E}{2}\thinspace U
$$

In the bracket stands the energy per mass, and it is constant. There is nothing left of the
inverse square law. For a bound orbit $E$ is negative, and this is an oscillator with the
frequency $\omega = \sqrt{-E/2}$. For $E = 0$, a parabola, $U$ moves in a straight line at
constant speed. For $E > 0$, a hyperbola, it follows hyperbolic functions.

Where is the strength $k$ of the star? It has disappeared from the equation, and is hidden
in the value of $E$ and in the starting values. Where is the singularity? It is gone.
Nothing is divided by $r$. At $r = 0$ the element $U$ passes through zero, with a finite
speed, just like a weight on a spring.

In the plane, this transformation was found by Tullio Levi-Civita at the beginning of the
20th century.

## Space

Read the derivation again, and look for the place where we used that the motion is in a
plane. There is none. The four lines hold in space, too, with

$$
U = \text{number} + \text{bivector}
$$

which now has four components instead of two.

Four numbers for a vector with three? One of them is redundant. If we first turn
$\mathbf{e}_1$ in the plane $\mathbf{e} _{23}$, nothing happens, since $\mathbf{e}_1$ is
perpendicular to it. So $U$ and $U\thinspace e^{\alpha\mathbf{e} _{23}}$ describe the same position,
for every $\alpha$. A whole circle of roots belongs to each vector. While the comet moves,
the root could turn around in this circle in any way it likes. Our formula for $U'$ makes a
choice: the one that adds no unnecessary turning, and that leads to an equation without any
extra terms.

For decades it was believed that Levi-Civita's trick works only in the plane, because in
space there are no complex numbers. In 1965 Paul Kustaanheimo and Eduard Stiefel published
the solution with matrices. In their form, one takes four numbers $u_1, \ldots, u_4$ and

$$
\begin{pmatrix} x_1 \cr  x_2 \cr  x_3 \cr  0 \end{pmatrix} = \begin{pmatrix} u_1 & -u_2 & -u_3 & u_4 \cr  u_2 & u_1 & -u_4 & -u_3 \cr  u_3 & u_4 & u_1 & u_2 \cr  u_4 & -u_3 & u_2 & -u_1 \end{pmatrix} \begin{pmatrix} u_1 \cr  u_2 \cr  u_3 \cr  u_4 \end{pmatrix}
$$

It is taught to this day as the *KS transformation*. The matrix seems to fall from the sky,
and each of its properties has to be verified by multiplying out. Put it next to

$$
\mathbf{x} = U\thinspace \mathbf{e}_1\thinspace \widetilde{U}
$$

They are the same formula. (With
$U = u_1 - u_2\mathbf{e} _{12} + u_3\mathbf{e} _{31} - u_4\mathbf{e} _{23}$, component by
component. A test in the library checks it.) The second form says what it does: it turns and
stretches a vector. It is one of the best arguments for geometric algebra in this volume.
The calculation is not merely shorter. Somebody who knows rotors could have found it on the
way home.

Kustaanheimo found it, by the way, because he knew that quantum mechanics has quantities
whose "square" is a vector. Elements like $U$ are called **spinors**. A spinor is a rotor
with a length, and it describes an electron. Volume 3 will return to it.

## Kepler's equation, for free

We have $U$ as a function of $s$. To know *when* the comet is there, we have to translate
$s$ back into $t$. Since $dt = r\thinspace ds$ and $r = U\widetilde{U}$, the time is an integral of
squares of sines and cosines, which can be done once and for all. For an ellipse, starting
at the closest point, $r = a\thinspace (1 - e\cos 2\omega s)$, and

$$
t = \int r\thinspace ds = a\thinspace s - \frac{a\thinspace e}{2\omega}\sin 2\omega s
$$

With $\varphi = 2\omega s$ this is $\varphi - e\sin\varphi = 2\omega t/a$, Kepler's
equation. Its mysterious angle is the phase of our oscillator, times two. And the equation
is needed only if somebody asks for the position at a given $t$. If we are content with
positions at equally spaced $s$, there is no equation to solve.

In the library, a `Root` contains the element, its derivative, the energy and the time:

```rust
/// The square root of a motion around a center of gravity.
///
/// The position is `x = U e1 Ũ`. The clock `s` runs fast near the center, `dt = r ds`,
/// so equal steps of `s` are short steps in time there. With this clock, `U` swings
/// like a weight on a spring: `U'' = ½ E U`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Root {
    /// The even element `U`: a rotation, and a stretch by the root of the distance.
    pub value: Even3,
    /// The change of `U` with `s`.
    pub rate: Even3,
    /// The energy per mass.
    pub energy: f64,
    /// The time that has passed.
    pub time: f64,
}

impl Root {
    /// The root of a state, at the time 0. `None` at the center of gravity.
    pub fn of(state: State, gravity: f64) -> Option<Self> {
        let State { position, velocity } = state;
        let half_turn = || Rotor3::new(Bivector3::E12, PI);
        let turn = (position.length() > 0.0)
            .then(|| Rotor3::between(Vector3::E1, position).or_else(half_turn))??;
        let value = Even3::from(turn) * position.length().sqrt();
        Some(Self {
            value,
            rate: velocity * value * Vector3::E1 * 0.5,
            energy: state.energy(gravity),
            time: 0.0,
        })
    }

    /// The state in ordinary variables. The velocity is not finite at the center.
    pub fn state(self) -> State {
        let Self { value, rate, .. } = self;
        let back = Vector3::E1 * value.reverse();
        State {
            position: (value * back).vector,
            velocity: (rate * back).vector * (2.0 / value.length_squared()),
        }
    }
}
```

The way back to ordinary variables uses $\mathbf{v} = 2\thinspace U'\thinspace \mathbf{e}_1\thinspace \widetilde{U}/r$,
which is the formula for $U'$ solved for $\mathbf{v}$. The function `advance` contains sines
and cosines for negative energy, and hyperbolic functions for positive energy, and it is
exact:

```rust
impl Root {
    /// The exact motion while the clock `s` advances by `ds`. No step is too long.
    pub fn advance(self, ds: f64) -> Self {
        let Self {
            value, rate, time, ..
        } = self;
        // The solutions of f'' = λ f that start like 1 and like s.
        let lambda = self.energy / 2.0;
        let w = lambda.abs().sqrt();
        let (cos, sin) = if (w * ds).abs() < 1e-4 {
            let z = lambda * ds * ds;
            (1.0 + z / 2.0, ds * (1.0 + z / 6.0))
        } else if lambda < 0.0 {
            ((w * ds).cos(), (w * ds).sin() / w)
        } else {
            ((w * ds).cosh(), (w * ds).sinh() / w)
        };
        // The time is the integral of r = U Ũ.
        let sine_squares = if (w * ds).abs() < 1e-2 {
            let z = lambda * ds * ds;
            ds.powi(3) * (1.0 / 3.0 + z / 15.0 + 2.0 * z * z / 315.0)
        } else {
            (cos * sin - ds) / (2.0 * lambda)
        };
        let mixed = (value * rate.reverse()).scalar;
        Self {
            value: value * cos + rate * sin,
            rate: value * (lambda * sin) + rate * cos,
            time: time
                + value.length_squared() * (ds + cos * sin) / 2.0
                + mixed * sin * sin
                + rate.length_squared() * sine_squares,
            ..self
        }
    }
}
```

The two tests for small arguments are there because of rounding errors. Close to a parabola,
$\lambda$ is almost zero, and `(cos * sin - ds) / (2.0 * lambda)` would divide a tiny
difference by a tiny number. There, the first terms of the series are more accurate.

## Disturbed motion

A formula for the undisturbed orbit is nice, but we had one already. The reason why
engineers use this transformation is that it also helps when there is no formula. Add an
acceleration $\mathbf{f}$, for example from other planets or from the thin upper atmosphere.
In the derivation, only $\mathbf{v}'$ changes. It gets an additional $r\thinspace \mathbf{f}$, and
the energy is no longer constant. It becomes a variable with its own equation, power times
$r$:

$$
U'' = \frac{E}{2}\thinspace U + \frac{r}{2}\thinspace \mathbf{f}\thinspace U\thinspace \mathbf{e}_1, \qquad E' = r\thinspace \mathbf{v}\cdot\mathbf{f}, \qquad t' = r
$$

Nothing is divided by $r$, not even hidden in $\mathbf{v}$, since
$r\thinspace \mathbf{v} = 2\thinspace U'\thinspace \mathbf{e}_1\thinspace \widetilde{U}$ is finite. So every ordinary integrator
can solve these equations with steps of ordinary size:

```rust
impl Add for Root {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            value: self.value + rhs.value,
            rate: self.rate + rhs.rate,
            energy: self.energy + rhs.energy,
            time: self.time + rhs.time,
        }
    }
}

impl Mul<f64> for Root {
    type Output = Self;

    fn mul(self, s: f64) -> Self {
        Self {
            value: self.value * s,
            rate: self.rate * s,
            energy: self.energy * s,
            time: self.time * s,
        }
    }
}

impl Root {
    /// The change of everything with the clock `s`, if a small acceleration `extra`
    /// acts besides the attraction of the center. Nothing here is divided by the
    /// distance.
    pub fn change(self, extra: Vector3) -> Self {
        let distance = self.value.length_squared();
        // The velocity times the distance.
        let motion = (self.rate * (Vector3::E1 * self.value.reverse())).vector * 2.0;
        let push = extra * self.value * Vector3::E1 * distance;
        Self {
            value: self.rate,
            rate: (self.value * self.energy + push) * 0.5,
            energy: motion.dot(extra),
            time: distance,
        }
    }
}
```

`Root` can be added and multiplied by a number, and that is all that `rk4_step` asks for.

## At work: a near miss

A comet starts at the distance 2 and passes the center at a distance of 0.001. One
revolution takes $2\pi$ units of time, and then it should be back at its starting point.
First in ordinary variables, with the method of Runge and Kutta:

```rust
// Farthest from the center: distance 2, closest distance 0.001, k = 1.
let (closest, farthest): (f64, f64) = (0.001, 1.999);
let start = State {
    position: Vector3::E1 * -farthest,
    velocity: Vector3::E2 * -(closest / farthest).sqrt(),
};
println!("one revolution in ordinary variables");
for steps in [1_000, 10_000, 100_000, 1_000_000] {
    let end = direct(start, TAU, steps, Vector3::default());
    let error = (end - start.position).length();
    println!("{steps:9} steps: error {error:.0e}");
}
```

```text
one revolution in ordinary variables
     1000 steps: error 2e2
    10000 steps: error 2e2
   100000 steps: error 1e2
  1000000 steps: error 8e-2
```

Up to 100,000 steps the result is worthless. The comet gets a wrong push at the closest
point and is thrown out of the system, a hundred times farther than it has ever been. Even a
million steps give only one digit.

Now the same method, applied to the square root:

```rust
println!("\none revolution of the square root");
let root = Root::of(start, 1.0).ok_or("at the center")?;
for steps in [10, 100, 1_000] {
    let ds = TAU / f64::from(steps);
    let end = (0..steps).fold(root, |root, _| {
        rk4_step(root, ds, |root| root.change(Vector3::default()))
    });
    let error = (end.state().position - start.position).length();
    println!("{steps:9} steps: error {error:.0e}");
}
let end = root.advance(TAU);
let exact = (end.state().position - start.position).length() < 1e-12;
println!(
    "   1 exact step: error below 1e-12: {exact}, time {:.6}",
    end.time
);
```

```text
one revolution of the square root
       10 steps: error 3e-4
      100 steps: error 4e-9
     1000 steps: error 2e-13
   1 exact step: error below 1e-12: true, time 6.283185
```

*Ten* steps are better than a million. And one call of the exact function is enough, with
the correct period as a by-product.

Is this a fair comparison? The undisturbed problem is linear in the new variables, which is
the best case. So let a constant wind blow. Then there is no formula, and we compare with a
very fine calculation:

```rust
println!("\nwith a constant wind");
let wind = Vector3::new(0.0, 0.002, 0.001);
let blown = |steps: u32| {
    let ds = TAU / f64::from(steps);
    (0..steps).fold(root, |root, _| rk4_step(root, ds, |root| root.change(wind)))
};
let best = blown(10_000);
let reference = best.state().position;
for steps in [100, 1_000] {
    let error = (blown(steps).state().position - reference).length();
    println!("{steps:9} steps of the root: error {error:.0e}");
}
for steps in [100_000, 1_000_000] {
    let error = (direct(start, best.time, steps, wind) - reference).length();
    println!("{steps:9} ordinary steps:    error {error:.0e}");
}
```

```text
with a constant wind
      100 steps of the root: error 3e-9
     1000 steps of the root: error 1e-13
   100000 ordinary steps:    error 2e2
  1000000 ordinary steps:    error 3e0
```

A hundred steps are still enough for eight digits. In ordinary variables, ten thousand times
as many steps do not suffice for one.

Finally, the case in which ordinary variables fail entirely. Something falls straight into
the center:

```rust
println!("\na fall into the center");
let falling = State {
    position: Vector3::E1,
    velocity: Vector3::default(),
};
let root = Root::of(falling, 1.0).ok_or("at the center")?;
// The oscillator's quarter period is one fall.
let fall = FRAC_PI_2 * SQRT_2;
for i in 0..=6 {
    let s = fall * f64::from(i) / 3.0;
    let now = root.advance(s);
    // Rounding before adding 0.0 removes the sign of a tiny negative number.
    let (time, u) = (now.time, (now.value.scalar * 1e4).round() / 1e4 + 0.0);
    let x = now.state().position.x;
    println!("s = {s:.3}   t = {time:.4}   U = {u:7.4}   x = {x:.4}");
}
```

```text
a fall into the center
s = 0.000   t = 0.0000   U =  1.0000   x = 1.0000
s = 0.740   t = 0.6764   U =  0.8660   x = 0.7500
s = 1.481   t = 1.0467   U =  0.5000   x = 0.2500
s = 2.221   t = 1.1107   U =  0.0000   x = 0.0000
s = 2.962   t = 1.1748   U = -0.5000   x = 0.2500
s = 3.702   t = 1.5450   U = -0.8660   x = 0.7500
s = 4.443   t = 2.2214   U = -1.0000   x = 1.0000
```

$U$ swings through zero like a pendulum. The position falls, touches the center and returns
the same way. Physically this is nonsense, since a comet does not bounce off the Sun.
Mathematically it is the only sensible continuation: the limit of ever narrower ellipses,
which all come back. For a simulation this is important. In a cluster of a million stars,
there is always a pair that comes extremely close, and the program must not stop because of
it. Such programs regularize close pairs with exactly this transformation.

**For computer science:** the lesson goes beyond planets. When a numerical method has
trouble with a problem, one can improve the method, for example with steps of variable
length. One can also ask whether the difficulty belongs to the problem at all, or only to
its description. Here it was the description. A change of variables that costs ten lines
saved a factor of 100,000 in time.

## Common confusions

**"Regularization means that one ignores the singularity."** Nothing is ignored or cut off.
The equations for $U$ are equivalent to Newton's for every $r > 0$, and at $r = 0$ they
simply continue.

**"The other clock is the whole trick."** It is half of it. With $dt = r\thinspace ds$ alone, the
equation for $\mathbf{x}$ still contains $1/r$. One can remove it with the eccentricity
vector of Chapter 5. Then $\mathbf{x}'' = 2E\thinspace \mathbf{x} - k\thinspace \mathbf{e}$, which is an
oscillator, too, with a shifted center. The square root needs no such vector, and it keeps
its simple form under disturbances.

**"The sign of the root matters."** $U$ and $-U$ describe the same position. During one
revolution, $U$ becomes $-U$, and only after two it is back at the start. Rotors have the
same property (Volume 1, Chapter 8). Nothing goes wrong as long as you do not compare roots,
only positions.

**"Now we can solve the problem of three bodies."** With two centers, two square roots at
the same time are not possible in this way. Close encounters of *two* bodies are cured. A
close encounter of three is a different thing, and it can be shown that it has no such cure.

## Summary

- The square of an ellipse around its center is an ellipse around a focus.
- With $\mathbf{x} = U\thinspace \mathbf{e}_1\thinspace \widetilde{U}$ and the clock $dt = r\thinspace ds$, the inverse
  square law becomes $U'' = \frac12EU$, the equation of an oscillator.
- The derivation is the same in the plane and in space. In matrix form it is the
  transformation of Kustaanheimo and Stiefel.
- The time is an integral of $U\widetilde{U}$. That integral is Kepler's equation.
- With disturbances, the equations stay free of singularities, and ordinary steps suffice
  for near misses.

## Exercises

1. Show with $\cos^2 s = \frac12(1 + \cos 2s)$ and $2\sin s\cos s = \sin 2s$ that $U^2$
   describes an ellipse with the half axes $\frac12(a^2 + b^2)$ and $ab$, and that its
   center is $\frac12(a^2 - b^2)$. Why is the origin a focus?
   *Hint:* the distance from the center to a focus is $\sqrt{A^2 - B^2}$ for half axes $A$
   and $B$.

2. What is the eccentricity of the squared ellipse, in terms of $a$ and $b$? Which $a$ and
   $b$ belong to a circle, and which to a straight fall?
   *Hint:* distance of the foci divided by the length of the ellipse.

3. In `ch06_near_miss`, the fall from distance 1 takes the time 1.1107. Derive the exact
   value from Kepler's third law.
   *Hint:* it is half of the period of an ellipse with $a = \frac12$.

4. Show that $\lVert U'\rVert^2 = \frac{k}{2} + \frac{E}{2}\thinspace \lVert U\rVert^2$. Which
   quantity of the oscillator is $k$?
   *Hint:* $\lVert U'\rVert^2 = \frac14v^2r$, from the definition of $U'$. Then use the
   energy.

5. Let the comet in `ch06_near_miss` pass even closer, at $10^{-6}$. How do the errors of
   both methods change?
   *Hint:* for the root, look at 100 steps.

6. Replace the wind by air drag, $\mathbf{f} = -\gamma\mathbf{v}$. This force needs
   $\mathbf{v}$, which is infinite at the center. Why is the product $r\thinspace \mathbf{f}$
   harmless?
   *Hint:* express $r\thinspace \mathbf{v}$ by $U$ and $U'$.
