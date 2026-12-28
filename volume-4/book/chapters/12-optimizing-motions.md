# Chapter 12 · Optimizing over Motions

Finding the lowest point of a valley is simple in principle: look where the ground falls, and
take a step. The rule assumes that you may step in any direction. A rotor may not. Its four
coefficients lie on a sphere, and a step along the slope leaves the sphere at once.

One can step anyway and scale back, or add a penalty for leaving. There is a cleaner way, and
Volume 2 used it to derive the motion of a rigid body from an action. Do not change the
coefficients of the rotor. Multiply it by a small rotation. The unknown of each step is then
a bivector, which is free to be anything, and the result is a rotor by construction.

We have done this three times already without giving it a name: for the robot arm in Chapter 9,
for the scans in Chapter 10, and for the vehicle in Chapter 11. In this chapter the pattern
becomes a tool, and it will solve problems with hundreds of unknowns.

**In this chapter you will learn:**

- how to define the slope of a function of a rotor or a motor;
- how to compute it with the dual numbers of Volume 1;
- the method of Gauss and Newton, and why it needs so few steps;
- how to combine a gyroscope with other sensors;
- how photos of a part tell where the cameras and the points were.

## Steps that stay on the surface

Take a function $f$ of a rotor, such as the error of an attitude. How does it change with the
rotor? The question needs small changes that are rotors again. So look at

$$
f(e^{-\eta/2} R)
$$

for a small bivector $\eta$. For space, $\eta$ has three coefficients. The slopes of $f$ for
these three form a bivector as well, and we call it the *gradient*. The function falls most
steeply in the opposite direction. With a rate $\alpha$, a step downhill is

$$
R \leftarrow e^{\thinspace \alpha\thinspace  \mathrm{grad} f / 2}\thinspace  R
$$

![Two ways to make a step. On the right, there is no way to leave the circle.](../images/ch12-steps.svg)

For motors nothing changes, except that $\eta$ has six coefficients: three turns and three
shifts. Here one has to be careful, since a turn is measured in radians, and a shift in
meters. What is the steepest direction? It depends on whether you measure in meters or in
millimeters. No algebra can decide this for you. We will soon see a method that does not ask.

## Slopes for free

The slopes come from dual numbers, as in Volume 1, Chapter 20. Our error is written once, for
any type of numbers, with the engine:

```rust
/// The rotor `s + a e23 + b e31 + c e12`, for any type of numbers.
fn rotor<T: Real>([s, a, b, c]: [T; 4]) -> Multivector<G3, T> {
    let blades = [0b000, 0b110, 0b101, 0b011].map(Blade::from_bits);
    // The engine stores `e13`, not `e31`.
    blades.into_iter().zip([s, a, -b, c]).collect()
}

/// The sum of the squared errors of `y - R x R̃`.
fn error<T: Real>(r: Multivector<G3, T>, pairs: &Pairs) -> T {
    let vector = |v: Vector3| -> Multivector<G3, T> {
        let v: [f64; 3] = v.into();
        (0..).map(Blade::vector).zip(v.map(T::from)).collect()
    };
    pairs.iter().fold(T::ZERO, |sum, &[x, y]| {
        let rest = vector(y) - r * vector(x) * r.reverse();
        sum + rest.scalar_product(rest)
    })
}
```

And there is a small gift. A dual number forgets everything beyond the first order. For the
exponential of a small bivector, this means

$$
e^{-\eta/2} = 1 - \tfrac12\eta
$$

*exactly*. No sine has to be differentiated, and no division by a small angle can go wrong:

```rust
/// The slopes of the error for small turns `e^(-η/2) R`, as a bivector.
fn gradient(r: Rotor3, pairs: &Pairs) -> Bivector3 {
    let r = coefficients(r);
    let slopes = partials(
        |[a, b, c]| {
            // For dual numbers, the exponential of a small bivector ends here.
            let half = Dual::constant(-0.5);
            let turn = rotor([Dual::constant(1.0), half * a, half * b, half * c]);
            error(turn * rotor(r.map(Dual::constant)), pairs)
        },
        [0.0; 3],
    );
    Vector3::from(slopes).plane()
}
```

Each of the three slopes needs one evaluation of the function. This is good for three or six
unknowns. For a function with thousands of them, one would like to have all slopes from a
single evaluation. That is possible, with a different method, and the next chapter builds it.

## Errors instead of their sum

In nearly all problems of this volume, $f$ is a sum of squared errors. This is a lot of
information, and going downhill ignores it. The method of Gauss and Newton uses it. It asks
how *each error* changes with a small step. For small steps, this is a linear function. So
one can write down linear equations that would make all errors zero, solve them as well as
possible, make this step, and repeat.

For a rotor and pairs of vectors, this is quickly done. Let $\mathbf{h}$ be the axis of the
small turn $\eta$, with the angle as its length. The turn moves the vector
$\mathbf{p} = R\mathbf{x}\widetilde{R}$ by $\mathbf{h} \times \mathbf{p}$:

```rust
/// One step of each kind, with a certain rate.
fn scaled(q: [f64; 4], pairs: &Pairs, rate: f64) -> [f64; 4] {
    let slopes = partials(|q| error(rotor(q), pairs), q);
    let moved: [f64; 4] = array::from_fn(|i| q[i] - rate * slopes[i]);
    let length = moved.iter().map(|x| x * x).sum::<f64>().sqrt();
    moved.map(|x| x / length)
}

fn penalized(q: [f64; 4], pairs: &Pairs, rate: f64) -> [f64; 4] {
    let punished = |q: [Dual; 4]| {
        let excess = q.iter().fold(Dual::constant(-1.0), |sum, &x| sum + x * x);
        error(rotor(q), pairs) + Dual::constant(10.0) * excess * excess
    };
    let slopes = partials(punished, q);
    array::from_fn(|i| q[i] - rate * slopes[i])
}

fn turned(q: [f64; 4], pairs: &Pairs, rate: f64) -> [f64; 4] {
    let r = to_rotor(q);
    coefficients(Rotor3::exp(gradient(r, pairs) * -rate) * r)
}

fn gauss_newton(q: [f64; 4], pairs: &Pairs, _: f64) -> [f64; 4] {
    let r = to_rotor(q);
    let mut equations = LeastSquares::new(3);
    for &[x, y] in pairs {
        // A small turn with the axis η moves the rotated vector p by η × p.
        let p = r.rotate(x);
        let rest = y - p;
        equations.add(&[(1, p.z), (2, -p.y)], rest.x);
        equations.add(&[(2, p.x), (0, -p.z)], rest.y);
        equations.add(&[(0, p.y), (1, -p.x)], rest.z);
    }
    let step = equations
        .solve(0.0)
        .and_then(|s| <[f64; 3]>::try_from(s).ok());
    let turn = Vector3::from(step.unwrap_or_default()).plane();
    coefficients(Rotor3::exp(turn) * r)
}
```

`ch12_descent` compares it with three ways to follow the slope: with the coefficients of the
rotor and scaling, with a penalty that pushes the length toward 1, and with small turns. Each
of the three may use the rate that is best for it. The problems are 20 random attitudes with
noise, and the right answers come from the eigenvectors of Chapter 10.

```text
steps until the error is below 1e-6      best rate   mean   most
coefficients, scaled to 1                    0.016   42.5    108
coefficients, with a penalty                 0.016   43.0    109
small turns                                  0.069   41.2    104
small turns, Gauss-Newton                        -    6.3      9
```

One might expect that the small turns are better than the scaled coefficients. They are not.
The three descents need the same number of steps, within a few percent. The elegance of the
formula is one thing, and the speed is another. If you are writing a program with a library
that follows slopes, scaling the coefficients is perfectly fine.

The difference is in the last row. Gauss–Newton needs six steps instead of forty, and *no
rate* that must be found first. And here the bivector is not only elegant. The linear
equations need unknowns that are free. With four coefficients, one of the unknowns is the
length of the rotor, which means nothing. If the length is divided out, the equations leave
this direction open. If not, a step changes a length that has to be scaled away again. With
three, there is exactly one solution.

## The tool

Now we make it general. A problem consists of a *guess* for all its unknowns, of whatever
type. We must know the equations for a small step, and what the guess is after the step:

```rust
/// Values for all the unknowns of a problem. They can be of any type, as long as one
/// can make small steps with plain numbers.
pub trait Guess: Sized {
    /// Linear equations for the best small step. The values on their right sides are
    /// the errors that are left.
    ///
    /// `None` if the guess makes no sense, for example with a point behind a camera.
    fn equations(&self) -> Option<LeastSquares>;

    /// The guess after a small step.
    fn after(&self, step: &[f64]) -> Self;
}
```

The trait does not say what the unknowns are. They can be motors, points, or the offset of a
sensor. Only the *steps* are plain numbers. This is the idea of the first section, as a type.

Far from the solution, the linear equations can be misleading, and a full step can make
everything worse. So we do not trust them blindly. The damping of Chapter 9 returns, in a
form that adapts itself. If a step made things better, reduce the damping. If it did not,
forget the step, and try a more careful one:

```rust
/// Makes the sum of the squared errors as small as possible: the method of Levenberg
/// and Marquardt.
///
/// Returns the best guess, and the sum at the start and after every step. `None` if the
/// start makes no sense.
pub fn minimize<G: Guess>(start: G) -> Option<(G, Vec<f64>)> {
    let mut guess = start;
    let mut equations = guess.equations()?;
    let mut sums = vec![equations.squares()];
    let mut share = 1e-3;
    while share < 1e10 && sums.len() < 200 {
        let sum = equations.squares();
        let attempt = equations.held(share).solve(0.0).and_then(|step| {
            let next = guess.after(&step);
            Some((next.equations()?, next))
        });
        match attempt {
            Some((new, next)) if new.squares() < sum => {
                (equations, guess) = (new, next);
                sums.push(equations.squares());
                share *= 0.1;
                if equations.squares() > (1.0 - 1e-9) * sum {
                    break;
                }
            }
            // A step that makes things worse is not made. The next one is more careful.
            _ => share *= 10.0,
        }
    }
    Some((guess, sums))
}
```

This is the method of Levenberg and Marquardt, the workhorse of measuring technology. The
damping is not the same for all unknowns. Each one is held by a certain *share* of what the
equations know about it. So it does not matter whether you measure in meters or in
millimeters, and the question from above has disappeared.

## At work: the drone

In Volume 2, Chapter 2, we left a phone with a problem. Its gyroscope measures how it turns,
with little noise, but with a constant offset that adds up. Its other sensors measure where
*down* is, and where the magnetic field points. They have no offset, but a lot of noise.
Either is bad, and they are bad in different ways.

Here is a drone with the same sensors. It flies for half a minute, and there are ten readings
per second. The unknowns are all 300 attitudes, and the offset of the gyroscope. What do we
know about them?

- For each moment, the two directions in the frame of the drone should be the ones that were
  measured.
- For two consecutive moments, the turn from one attitude to the next should be the one that
  the gyroscope has felt, without its offset.

```rust
/// The unknowns: the attitude at every moment, and the constant error of the gyroscope.
#[derive(Clone)]
struct Track<'a> {
    readings: &'a [Reading],
    attitudes: Vec<Rotor3>,
    offset: Bivector3,
}

/// Three equations for a vector, or for the axis of a bivector.
fn add(equations: &mut LeastSquares, rows: [Vec<(usize, f64)>; 3], value: Vector3) {
    let values: [f64; 3] = value.into();
    for (row, value) in rows.iter().zip(values) {
        equations.add(row, value);
    }
}

impl Guess for Track<'_> {
    fn equations(&self) -> Option<LeastSquares> {
        let count = self.attitudes.len();
        let mut equations = LeastSquares::new(3 * count + 3);
        for (k, (reading, attitude)) in
            self.readings.iter().zip(&self.attitudes).enumerate()
        {
            // A small turn η of the drone moves the directions that it sees by -η × v.
            for (seen, known) in [(reading.down, DOWN), (reading.field, FIELD)] {
                let v = attitude.inverse().rotate(known) / DIRECTION;
                let [x, y, z] = [3 * k, 3 * k + 1, 3 * k + 2];
                let rows = [
                    vec![(y, -v.z), (z, v.y)],
                    vec![(z, -v.x), (x, v.z)],
                    vec![(x, -v.y), (y, v.x)],
                ];
                add(&mut equations, rows, seen / DIRECTION - v);
            }
            // The turn between two attitudes, compared with the one of the gyroscope.
            let Some(next) = self.attitudes.get(k + 1) else {
                continue;
            };
            let turn = attitude.inverse() * *next;
            let felt = Rotor3::exp((reading.rate - self.offset) * STEP);
            let rest = (felt.inverse() * turn).log().dual() / GYRO;
            // The turn of the earlier attitude, seen from the later one.
            let back = turn.inverse().to_matrix();
            let rows = std::array::from_fn(|i| {
                let mut row = vec![(3 * k + 3 + i, 1.0 / GYRO)];
                row.extend((0..3).map(|j| (3 * k + j, -back[i][j] / GYRO)));
                row.push((3 * count + i, STEP / GYRO));
                row
            });
            add(&mut equations, rows, -rest);
        }
        Some(equations)
    }

    fn after(&self, step: &[f64]) -> Self {
        let mut turns = step
            .as_chunks()
            .0
            .iter()
            .map(|&x: &[f64; 3]| Vector3::from(x).plane());
        let attitudes = self.attitudes.iter().zip(&mut turns);
        let attitudes = attitudes.map(|(&r, turn)| r * Rotor3::exp(turn)).collect();
        Self {
            attitudes,
            offset: self.offset + turns.next().unwrap_or_default(),
            ..*self
        }
    }
}
```

Look at how two motions are compared, `felt.inverse() * turn`. One does not *subtract* them,
one *divides*. If both agree, the quotient is 1, and its logarithm is zero. Since the
quotient is close to 1, all the difficulties of logarithms are far away, and a small turn of
the later attitude simply adds to it. A small turn of the earlier attitude has to be carried
over to the later one first. This is the only place where one has to think.

Each kind of error is divided by its typical size. An error of 1 then means "as expected", for
a gyroscope as well as for a compass. In this way they can be added.

```text
error in degrees      typical   at the end
directions only          9.64        17.44
gyroscope only           7.13        10.80
everything               0.80         1.53

903 unknowns, 6 steps
offset of the gyroscope: found, except for 0.162 degrees per second
```

With the directions alone, the attitude is wrong by 10°. With the gyroscope alone, it is
wrong by 11° after half a minute, and this will grow. Together, the typical error is 0.8°,
and 1.5° at the end. And two thirds of the offset of the gyroscope have come out as well,
although nobody measured it. (It was 0.5 degrees per second.) With another offset, the turns
would not fit together with the directions at the end.

A drone cannot wait until the end of the flight. It uses a filter that only looks back, and
improves the last attitude with each new reading. The best known one is the Kalman filter,
and for attitudes it is written with small turns, exactly as here. The version that looks at
everything is used where the truth is needed afterwards: in a survey from an airplane, or in
the film industry.

Do you remember the camera track in Chapter 8? We wanted the smooth curve that fits best to
sixty noisy poses. Now you can do it. The unknowns are the control poses of the spline, and
each report supplies six equations. It is an exercise.

## Many cameras, many points

You have eight photos of a machine part, taken from different sides. You can recognize 60
points in them, such as corners and drill marks, although not every point in every photo.
Nobody has written down where the camera was. Where are the points?

This looks hopeless, because everything is unknown. Let us count. Every point in a photo
supplies two numbers. In our example, there are 310 such observations, so 620 numbers. The
unknowns are 8 poses with 6 numbers, and 60 points with 3. That is 228. There is much more
information than needed.

The method is called *bundle adjustment*, for the bundles of light rays that must be made to
meet. We need to know how a pixel moves if the camera or the point makes a small motion. This
is one evaluation of the camera with dual numbers:

```rust
/// The six simple motions: turns about the three axes, and shifts along them.
pub fn simple_motions() -> [Line; 6] {
    let axes = [Vector3::E1, Vector3::E2, Vector3::E3];
    let none = Vector3::default();
    let turns = axes.map(|direction| Line {
        direction,
        moment: none,
    });
    let shifts = axes.map(|moment| Line {
        direction: none,
        moment,
    });
    array::from_fn(|i| if i < 3 { turns[i] } else { shifts[i - 3] })
}

/// How fast the image of a point moves if the point has this velocity.
pub fn image_velocity(camera: &Camera, point: Vector3, velocity: Vector3) -> [f64; 2] {
    let camera_from_world = camera.pose.inverse();
    let place: [f64; 3] = camera_from_world.place(point).into();
    let slope: [f64; 3] = camera_from_world.rotate(velocity).into();
    let moving = array::from_fn(|i| Dual {
        value: place[i],
        slope: slope[i],
    });
    camera.pixel(moving).map(|coordinate| coordinate.slope)
}
```

The six small motions of a camera are six *lines*: the three axes, and the three lines at
infinity for the shifts. The velocity of a point under such a motion was a one-line function
in Chapter 8. And if the camera moves, the point seems to move in the opposite way.

```rust
/// The unknowns: the poses of all cameras, and the places of all points in millimeters.
#[derive(Clone)]
struct Bundle<'a> {
    /// Which camera has seen which point at which pixel.
    seen: &'a [(usize, usize, Vector2)],
    /// Points whose places were measured with a ruler.
    known: &'a [(usize, Vector3)],
    cameras: Vec<Camera>,
    points: Vec<Vector3>,
}

impl Guess for Bundle<'_> {
    fn equations(&self) -> Option<LeastSquares> {
        let after_cameras = 6 * self.cameras.len();
        let mut equations = LeastSquares::new(after_cameras + 3 * self.points.len());
        for &(c, p, pixel) in self.seen {
            let (camera, point) = (&self.cameras[c], self.points[p]);
            let rest = (pixel - camera.project(point.into())?) / PIXEL;
            // If the camera moves, the point seems to move the opposite way.
            let of_camera = simple_motions().map(|motion| -motion.velocity_of(point));
            let of_point = [Vector3::E1, Vector3::E2, Vector3::E3];
            let velocities = (6 * c..).zip(of_camera);
            let velocities = velocities.chain((after_cameras + 3 * p..).zip(of_point));
            let slopes: Vec<(usize, [f64; 2])> = velocities
                .map(|(i, velocity)| (i, image_velocity(camera, point, velocity)))
                .collect();
            for (axis, value) in [rest.x, rest.y].into_iter().enumerate() {
                let row = slopes.iter().map(|(i, slope)| (*i, slope[axis] / PIXEL));
                equations.add(&row.collect::<Vec<_>>(), value);
            }
        }
        for &(p, place) in self.known {
            let rest: [f64; 3] = ((place - self.points[p]) / RULER).into();
            for (axis, value) in rest.into_iter().enumerate() {
                equations.add(&[(after_cameras + 3 * p + axis, 1.0 / RULER)], value);
            }
        }
        Some(equations)
    }

    fn after(&self, step: &[f64]) -> Self {
        let (of_cameras, of_points) = step.split_at(6 * self.cameras.len());
        let cameras = self.cameras.iter().zip(of_cameras.as_chunks::<6>().0);
        let cameras = cameras.map(|(camera, step)| {
            let parts = simple_motions().into_iter().zip(step);
            let motion = parts.map(|(m, &x)| m * x).sum();
            let pose = Motor::exp(motion) * camera.pose;
            Camera { pose, ..*camera }
        });
        let points = self.points.iter().zip(of_points.as_chunks::<3>().0);
        Self {
            cameras: cameras.collect(),
            points: points.map(|(&p, &step)| p + Vector3::from(step)).collect(),
            ..*self
        }
    }
}
```

One thing cannot be found in photos. If you double the size of the part and all distances, the
images are the same. If you turn everything together, they are the same as well. These are
seven unknowns that no photo can determine. So four of the points have been measured with a
ruler beforehand.

```text
632 measured numbers, 228 unknowns

step   typical error, in units of the expected one
   0     764.9197
   1      19.8434
   2       1.3581
   3       0.9758
   4       0.9758
   5       0.9758

points:  error 0.0703 mm, expected 0.0964 mm
cameras: error 0.0395°, expected 0.0729°
```

The start is terrible. The poses are wrong by some degrees and centimeters, the points by a
centimeter. The errors in the images are hundreds of times larger than expected. After three
steps, everything is in place. The typical error is 0.98 of what we expect from the pixels,
and this is how one recognizes a good result. A value of 3 would say that something is wrong
with the model or with the data. A value of 0.3 would say that you have been too pessimistic
about your camera.

The points are now right within a tenth of a millimeter, from photos with an error of 0.2
pixels. The variances of Chapter 11 had predicted an error of this size.

## A matrix full of nothing

The equations for 228 unknowns contain a matrix with 52,000 numbers. For a whole city, with
ten thousand photos and a million points, one could not even store it. But look at which
unknowns occur together:

![Which unknowns are connected: cameras and points, but never two cameras or two points.](../images/ch12-pattern.svg)

Each observation connects one camera with one point. Two points never occur in the same
equation, and neither do two cameras. So the largest part of the matrix is empty. The part
for the points consists of small blocks of 3×3.

This can be used. If the cameras were known, each point could be calculated for itself. So
express every point by the cameras, and put this into the other equations. Only the cameras
are left as unknowns, 48 instead of 228. Then calculate the points, one after the other. In
the literature, this step is called the *Schur complement*. All large programs for bundle
adjustment are built around it. For our 228 unknowns, the simple way takes some milliseconds,
and we leave it at that.

The attitudes of the drone form another pattern. Each one is connected only with its
neighbors, and with the offset. Exploiting this leads directly to the Kalman filter.

If you need this in earnest, do not write it yourself. Ceres and g2o are proven libraries in
C++, and they allow you to define your own small steps for unknowns such as rotations. The
word to look for in their documentation is *manifold*. Now you know what to put there.

## Common confusions

**"The gradient of a rotor is a rotor."** It is a bivector. It says how to *change* a rotor.

**"The small turn has to be on the left."** Both $e^{-\eta/2}R$ and $Re^{-\eta/2}$ work. In
the first case, the small turn is
given in the frame of the world, and in the second in that of the body. In the example with
the drone it was the body, because the sensors sit there. But do not mix them.

**"The method finds the best solution."** It finds a valley. If the start is in the wrong
one, it finds the bottom of the wrong one. Chapter 10 has methods for a good start.

**"The error got small, so the result is right."** A small error means that the result fits
the data. If the variances are large, many other results fit just as well.

## Summary

- Small steps of a rotor or a motor are multiplications with $e^{-\eta/2}$. The unknown is a
  bivector and free of conditions.
- With dual numbers, $e^{-\eta/2} = 1 - \frac12\eta$ is exact, and slopes cost one evaluation
  each.
- For sums of squares, linearize the errors and not the sum. Gauss–Newton needs a few steps
  and no rate. Damping makes it safe.
- Motions are compared by division. The logarithm of the quotient is the error.
- Sensors with different weaknesses are combined by dividing each error by its expected size.
- In bundle adjustment, cameras and points are found together. The matrix is nearly empty, and
  large programs live from this.

## Exercises

1. Show that Gauss–Newton for the best rotor finds the solution of Chapter 10. *Hint:* at the
   end, the step is zero. What does this say about
   $\sum \mathbf{p}_i \wedge \mathbf{y}_i$?

2. Give the drone a bad moment: for two seconds, a motor disturbs the magnetic field by 90°.
   What happens to the attitude? *Hint:* the square of a large error is very large. Limit the
   weight of errors that are larger than 3.

3. Fit a spline to the noisy camera track of Chapter 8. *Hint:* the unknowns are the control
   poses. For the slopes, move each control pose by a small step and look at the difference.
   Only four of them influence a point in time.

4. In `ch12_bundle`, use three known points instead of four, then two. What do the variances
   say? *Hint:* with two points, everything can turn about the line through them.

5. The focal length of the camera is not known exactly. Add it as an unknown that all cameras
   share. *Hint:* the slope of the pixel with respect to the focal length is
   $x/z$ and $y/z$.

6. How can one eliminate the points? Write the equations with the blocks $A$ for the cameras,
   $B$ for the mixed part and $D$ for the points, and solve for the cameras. *Hint:*
   $D$ consists of blocks of 3×3 that can be inverted one by one.
