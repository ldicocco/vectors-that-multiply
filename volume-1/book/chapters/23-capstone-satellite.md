# Chapter 23 · Capstone: A Satellite

Four hundred kilometers above the ground, an observation satellite moves at 7.7 kilometers
per second. It circles the Earth in a little more than an hour and a half. Its camera must
look at one river delta while the satellite rushes past, and its antenna must find a ground
station. Everything about this machine is geometry: where it is, which way it faces, what it
sees, and how fast each of these changes.

Every tool for it is in your library. The orbit is a curve in a plane, and the plane is a
bivector. The attitude is a rotor. The camera's view is a line, and the ground is a sphere.
This chapter puts the pieces together in one program of moderate size, with a structure you
could extend. It does not explain *why* the satellite follows its orbit. That is the first
question of Volume 2.

**In this chapter you will learn:**

- how to describe an orbit by its plane, its shape and a position on it;
- how to solve Kepler's equation with Newton's method and dual numbers;
- how to point a camera with rotors, and how fast the satellite has to turn;
- how to intersect a line of sight with the Earth, in two ways;
- how to test a simulation: conserved areas, known periods, two independent ways to one
  number.

## The design

Time goes in; position, velocity, attitude and the point on the ground come out. Each of
these is a function of the time and of nothing else. There is no state that has to be
updated in the right order, and so the program can answer questions about any moment
directly.

Three parts are of general use, and they become the module `orbit` of the library: the type
`Orbit`, the type `State` with a position and a velocity, and the function `aim` for
attitudes. The Earth, the places on it and the camera belong to this particular task and
stay in the example `ch23_satellite`.

The program calculates in kilometers and seconds, and the first lines say so:

```rust
/// The strength of the Earth's gravity, in km³/s².
const GRAVITY: f64 = 398_600.4;
/// The mean radius of the Earth, in km.
const EARTH: f64 = 6371.0;
/// The time for one turn of the Earth against the stars, in seconds.
const EARTH_TURN: f64 = 86_164.1;
```

The first number is the product of the gravitational constant and the mass of the Earth. It
is known much better than each of the two factors, because satellites measure it directly.

The model is simple. The Earth is a sphere that turns evenly, and nothing but its gravity
acts on the satellite. What do we neglect? The poles are 21 km closer to the center than the
equator, so heights above the ground may be wrong by more than 10 km. The bulge at the
equator also turns the plane of a low orbit, by several degrees per day, and the thin air
slows the satellite down, so that it loses some kilometers of height in a month. For one
pass of a few minutes, the thin air does not matter, and the turning of the plane only a
little. The flattening does: a real place at 31° north lies about 19 km from where our
sphere puts it, and a real camera would miss it. A real program replaces the sphere by an
ellipsoid, and its structure stays the same. For the plan of next week, all three matter.

## The orbit

Johannes Kepler found out how planets move, and satellites do the same. The orbit is an
ellipse with the center of the Earth in one focus, and the line from there to the satellite
sweeps out equal areas in equal times. You verified the second statement in Chapter 3.

So an orbit needs a plane, an ellipse in it, and a clock. For the plane, textbooks use three
angles with old names: the inclination, the longitude of the ascending node, and the
argument of the perigee. For an orbit above the equator the second is not defined, and for a
circular orbit the third is not. A rotor does not have this problem. It turns
$\mathbf{e} _{12}$ into the plane of the orbit, and $\mathbf{e}_1$ into the direction of its
lowest point:

```rust
/// An ellipse around a center of gravity, and the motion along it.
///
/// Lengths and times are in the units of `gravity`, for example km³/s².
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    frame: Rotor3,
    half_axis: f64,
    eccentricity: f64,
    gravity: f64,
}

/// Where a satellite is, and how fast it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    /// The position, seen from the center of gravity.
    pub position: Vector3,
    /// The velocity.
    pub velocity: Vector3,
}

impl Orbit {
    /// The orbit whose lowest point lies in the direction `frame` turns `e1` into, and
    /// whose plane is the image of `e12`.
    ///
    /// `half_axis` is half of the ellipse's length. `None` unless it and `gravity` are
    /// positive and the eccentricity lies between 0 (included) and 1 (excluded).
    pub fn new(
        frame: Rotor3,
        half_axis: f64,
        eccentricity: f64,
        gravity: f64,
    ) -> Option<Self> {
        let is_ellipse = (0.0..1.0).contains(&eccentricity);
        (is_ellipse && half_axis > 0.0 && gravity > 0.0).then_some(Self {
            frame,
            half_axis,
            eccentricity,
            gravity,
        })
    }

    /// The plane of the orbit, as a unit area that turns with the satellite.
    pub fn plane(&self) -> Bivector3 {
        self.frame.rotate_plane(Bivector3::E12)
    }

    /// The time for one revolution, by Kepler's third law.
    pub fn period(&self) -> f64 {
        TAU * (self.half_axis.powi(3) / self.gravity).sqrt()
    }
}
```

`plane` returns the unit bivector of the orbit. It is the plane and the sense of the motion
in one object, and it has the same direction as $\mathbf{x} \wedge \mathbf{v}$, the area
that is swept.

![The satellite moves in the plane x ∧ v, which contains the center of the Earth. The orbit is drawn much higher than 400 kilometers.](../images/ch23-orbit.svg)

### Kepler's equation

Where on the ellipse is the satellite at the time $t$? In its own plane, an ellipse with
half of its length $a$ and the eccentricity $e$ is

$$
\mathbf{x} = a\thinspace (\cos E - e)\thinspace \mathbf{e}_1 + a\sqrt{1 - e^2}\thinspace \sin E\enspace \mathbf{e}_2
$$

where $E$ runs from 0 to $2\pi$. It is a stretched circle, shifted so that the focus is at
the origin. For a circular orbit $E$ would grow evenly with the time. In general it does
not, since the satellite is faster near the Earth. The area does grow evenly. If you
calculate the swept area as a function of $E$ (an exercise), you get **Kepler's equation**:

$$
\frac{2\pi}{T}\thinspace t = E - e \sin E
$$

The left side is known. The right side contains $E$ twice, and no formula solves the
equation for it. Kepler already looked for the solution by trying, and we have a function
for it, `find_root` from Chapter 20:

```rust
impl Orbit {
    /// Position and velocity at a time, counted from a passage through the lowest
    /// point.
    ///
    /// `None` if Newton's method does not settle. The tests have not seen that happen
    /// for eccentricities up to 0.95.
    pub fn at(&self, time: f64) -> Option<State> {
        let e = self.eccentricity;
        // Kepler's equation: this function of the angle grows evenly with the time.
        let clock = |angle: Dual| angle - Dual::from(e) * angle.sin();
        let rate = TAU / self.period();
        let hand = (rate * time + PI).rem_euclid(TAU) - PI;
        let angle =
            find_root(|x| clock(x) - Dual::from(hand), hand + e * hand.signum())?;

        // The angle as a function of time: its slope is the rate over the clock's
        // slope.
        let angle = Dual {
            value: angle,
            slope: rate / clock(Dual::variable(angle)).slope,
        };
        let width = self.half_axis * (1.0 - e * e).sqrt();
        let along = Dual::from(self.half_axis) * (angle.cos() - Dual::from(e));
        let across = Dual::from(width) * angle.sin();
        let place = |x, y| self.frame.rotate(Vector3::new(x, y, 0.0));
        Some(State {
            position: place(along.value, across.value),
            velocity: place(along.slope, across.slope),
        })
    }
}
```

First the time is reduced to an angle between $-\pi$ and $\pi$. The starting value has a
small correction, which keeps Newton's method on the right side of the solution for long
ellipses. A few steps are enough.

The second half of the function deserves a closer look. We want the velocity too, so the
angle should be a dual number with its rate of change. We could differentiate through all
steps of Newton's method, but Chapter 20 warned about this. It is simpler and exact to look
at the equation. The clock on the right has a slope with respect to $E$, and it has to
advance at the constant rate $2\pi/T$. So the rate of $E$ is the quotient of the two. With
this dual angle, the cosine and the sine deliver position and velocity together.

## Two orbits and a turning Earth

Our satellite flies in a circle, 400 km high, tilted by 51.6° against the equator like the
orbit of the International Space Station:

```rust
// A circle 400 km above the ground. Its plane is the equator's, tilted by 51.6° and
// then turned by 7° to the east. The satellite starts above the equator.
let tilt = Rotor3::exp(Bivector3::E23 * 51.6_f64.to_radians());
let turn = Rotor3::exp(Bivector3::E12 * 7.0_f64.to_radians());
let orbit = Orbit::new(turn * tilt, EARTH + 400.0, 0.0, GRAVITY);
let orbit = orbit.ok_or("not an ellipse")?;
let lost = "Kepler's equation";

let start = orbit.at(0.0).ok_or(lost)?;
println!("plane   {:.3}", orbit.plane());
println!("period  {:.1} min", orbit.period() / 60.0);
println!("speed   {:.3} km/s", start.velocity.length());
```

```text
plane   0.096 e23 - 0.778 e31 + 0.621 e12
period  92.4 min
speed   7.673 km/s
```

A circle is an ellipse with the eccentricity 0, and every point of it is a lowest point. We
decide that the clock starts where the satellite crosses the equator toward the north. The
rotor is the product of two simple ones, a tilt and a turn. The part of the plane along
$\mathbf{e} _{12}$, the plane of the equator, is $0.621$, the cosine of 51.6°.

Below the satellite, the Earth turns. A place on it has a latitude and a longitude, and we
need its position in space at every moment:

```rust
/// A place on the turning Earth, in degrees north and east.
#[derive(Clone, Copy)]
struct Site {
    north: f64,
    east: f64,
}

impl Site {
    /// Where the place is at a time. Greenwich lies toward `e1` at the time 0.
    fn at(self, time: f64) -> Vector3 {
        let east = self.east.to_radians() + TAU * time / EARTH_TURN;
        let north = self.north.to_radians();
        let turn = Rotor3::exp(Bivector3::E12 * east);
        // From `e1` toward the north pole `e3`: against the plane `e31`.
        let lift = Rotor3::exp(Bivector3::E31 * -north);
        (turn * lift).rotate(EARTH * Vector3::E1)
    }

    /// The place below a point of space.
    fn below(point: Vector3, time: f64) -> Self {
        let east = point.y.atan2(point.x) - TAU * time / EARTH_TURN;
        Self {
            north: (point.z / point.length()).asin().to_degrees(),
            east: (east.to_degrees() + 180.0).rem_euclid(360.0) - 180.0,
        }
    }

    /// How high a satellite stands above the horizon here, in degrees.
    fn elevation(self, satellite: Vector3, time: f64) -> f64 {
        let place = self.at(time);
        let sight = satellite - place;
        let sine = sight.dot(place) / (sight.length() * place.length());
        sine.asin().to_degrees()
    }
}
```

The day in `EARTH_TURN` is four minutes shorter than the one on your watch. In 24 hours the
Earth turns a little more than once, because it moves around the Sun in the meantime. The
function `below` is the inverse. It says which place lies under a point in space. Note the
sign in `lift`. The plane $\mathbf{e} _{31}$ turns from the third axis to the first, and we
want to go from the first to the third.

Now let us see where the satellite crosses the equator:

```rust
println!("\ncrossing the equator northward");
for round in 0..4 {
    let time = f64::from(round) * orbit.period();
    let site = Site::below(orbit.at(time).ok_or(lost)?.position, time);
    println!("round {round}: {:6.1}° east", site.east);
}
```

```text
crossing the equator northward
round 0:    7.0° east
round 1:  -16.2° east
round 2:  -39.3° east
round 3:  -62.5° east
```

The orbit has not moved, but the Earth has turned below it to the east. After each round,
the satellite is 23.2° farther west. That is $360° \cdot 92.4$ minutes, divided by the
length of the day.

![The ground track of three revolutions. Each one lies 23 degrees west of the one before.](../images/ch23-ground-track.svg)

## Pointing the camera

A camera looks along the direction $\mathbf{e}_1$ of its own frame, and the upper edge of
the picture lies in the direction $\mathbf{e}_2$. We look for the rotor that turns this
frame into the attitude we need.

`Rotor3::between` is half of the answer. It turns $\mathbf{e}_1$ toward the target. But
there are many such rotations, since the camera can still roll around its line of sight. A
second direction settles this. We choose the direction of flight, so that all pictures have
the same orientation:

```rust
/// The rotation that turns `e1` into the direction `first`, and `e2` as close to
/// `second` as that allows.
///
/// `None` if the two do not span a plane.
pub fn aim(first: Vector3, second: Vector3) -> Option<Rotor3> {
    let (first, second) = (first.normalized()?, second.normalized()?);
    // What `second` says beyond `first`.
    let second = second - first * first.dot(second);
    if second.length() < 1e-12 {
        return None;
    }
    // `between` has no answer for opposite directions. Any half turn will do there,
    // because the second step corrects it.
    let half_turn = |plane| Rotor3::new(plane, PI);
    let look =
        Rotor3::between(Vector3::E1, first).or_else(|| half_turn(Bivector3::E12))?;
    let roll = Rotor3::between(look.rotate(Vector3::E2), second)
        .or_else(|| half_turn(first.plane()))?;
    Some(roll * look)
}
```

The function works in two steps. The first rotor turns $\mathbf{e}_1$ to its goal. It also
turns $\mathbf{e}_2$ somewhere, and the second rotor brings $\mathbf{e}_2$ as close to
`second` as possible. Both the actual and the desired second direction are perpendicular to
the first, so this rotation leaves the first alone. The half turns are the special cases
that Chapter 8 warned about. In a satellite they would be rare, and it would be all the more
unpleasant if they came up.

For our camera, this is a function of one line:

```rust
/// The attitude in which the camera, along `e1`, looks at a target, with the upper edge
/// of the picture, along `e2`, in the direction of the flight.
fn attitude(state: State, target: Vector3) -> Option<Rotor3> {
    aim(target - state.position, state.velocity)
}
```

## One pass

The delta lies at 31° north and 31° east. For each minute, the program prints the distance,
the height above the horizon as somebody in the delta would see it, the angle between the
camera and the vertical, and how fast the satellite has to turn:

```rust
let delta = Site {
    north: 31.0,
    east: 31.0,
};
println!("\n time   distance  elevation  camera   turning");
println!("  (s)      (km)        (°)     (°)     (°/s)");
for time in (420..=900).step_by(60).map(f64::from) {
    let state = orbit.at(time).ok_or(lost)?;
    let sight = delta.at(time) - state.position;
    let down = -state.position;
    let camera = sight.dot(down) / (sight.length() * down.length());

    // The rate of turning: compare the attitudes half a second before and after.
    let pose = |t: f64| attitude(orbit.at(t)?, delta.at(t));
    let before = pose(time - 0.5).ok_or("no attitude")?;
    let after = pose(time + 0.5).ok_or("no attitude")?;
    let rate = (after * before.inverse()).log().area();
    println!(
        "{time:5.0}   {:7.1}     {:6.1}  {:6.1}    {:6.3}",
        sight.length(),
        delta.elevation(state.position, time),
        camera.acos().to_degrees(),
        rate.to_degrees()
    );
}
```

```text
time   distance  elevation  camera   turning
 (s)      (km)        (°)     (°)     (°/s)
 420    1460.0        9.7    68.1     0.116
 480    1057.7       17.9    63.6     0.187
 540     685.7       33.2    51.9     0.398
 600     434.8       66.2    22.3     0.943
 660     525.6       48.0    39.0     0.657
 720     855.3       24.5    58.9     0.273
 780    1246.1       13.5    66.2     0.152
 840    1654.2        6.9    69.1     0.105
 900    2068.1        2.1    70.1     0.080
```

Follow the columns down. At first the satellite stands low above the horizon. It passes at a
distance of about 420 km, between two lines of the table, and eight minutes after the first
line it has almost disappeared again. The best pictures are possible during one or two of
them.

The last column is the logarithm of a rotor. Take the attitudes half a second before and
after the moment. The motion from one to the other is `after * before.inverse()`, and its
logarithm is the plane and the angle of this motion, in one second. Its area is the angle,
so it is the rate of turning. The camera starts with a tenth of a degree per second. At the
closest approach it is about one degree per second, and shortly afterwards it slows down
again. An engineer reads from this table how strong the wheels must be that turn the
satellite. The bivector also contains the *plane* of the turn, and a more complete program
would use it, because a satellite is not equally easy to turn in all planes. Volume 2,
Chapter 7 is about that.

You can check the largest value roughly. An observer who moves past an object at the speed
$v$ and the distance $d$ has to turn by $v/d$ radians per second. For $7.4$ km/s, relative
to the turning ground, and $420$ km, this is about 1° per second.

### When can we send the pictures home?

The ground station is in the south of Italy, at 40.6° north and 16.7° east. When does the
satellite rise and set there? The height above the horizon is a function of the time, and we
need the moments when it crosses zero. This time we use a more modest method than Newton's.
If the sign is different at the two ends of an interval, there is a crossing inside. Halve
the interval, keep the half with the change of sign, and repeat:

```rust
/// The time at which `f` changes its sign between two times, by halving the interval.
fn crossing(f: impl Fn(f64) -> Option<f64>, mut from: f64, mut to: f64) -> Option<f64> {
    let sign = f(from)?.signum();
    while to - from > 0.01 {
        let middle = 0.5 * (from + to);
        if f(middle)?.signum() == sign {
            from = middle;
        } else {
            to = middle;
        }
    }
    Some(from)
}
```

```rust
let antenna = Site {
    north: 40.6,
    east: 16.7,
};
let height = |t: f64| Some(antenna.elevation(orbit.at(t)?.position, t));
let rise = crossing(height, 0.0, 700.0).ok_or(lost)?;
let set = crossing(height, 700.0, 1400.0).ok_or(lost)?;
println!("\nstation: rises at {rise:.0} s, sets at {set:.0} s");
```

```text
station: rises at 433 s, sets at 802 s
```

**Bisection** needs more steps than Newton's method, but it cannot get lost. The satellite
is in contact with the station for six minutes. The closest approach to the delta, shortly
after 600 s, falls into this time, so the pictures can be sent at once.

## What does the camera see?

So far the target was given, and we computed the attitude. The question in the other
direction is just as important. The camera has a certain attitude, perhaps with a small
error. *Which point of the ground does it see?* The line of sight has to be intersected with
a sphere.

The usual way is a quadratic equation. A point of the line is $\mathbf{p} + s\thinspace \mathbf{u}$,
with the unit vector $\mathbf{u}$, and its distance from the center should be the radius of
the Earth:

$$
s^2 + 2\thinspace (\mathbf{p} \cdot \mathbf{u})\thinspace s + \mathbf{p}^2 - r^2 = 0
$$

```rust
/// Where a line of sight first meets the ground: a quadratic equation.
fn ground_by_hand(from: Vector3, direction: Vector3) -> Option<Vector3> {
    let direction = direction.normalized()?;
    // |from + s direction|² = EARTH², solved for the smaller s.
    let half = from.dot(direction);
    let square = half * half - from.length_squared() + EARTH * EARTH;
    let s = -half - (square >= 0.0).then(|| square.sqrt())?;
    (s > 0.0).then(|| from + direction * s)
}
```

The smaller solution is the near side of the Earth. The second one is the point where the
line leaves the Earth again, on the far side. If there is a negative number under the root,
the line passes the Earth.

The other way uses the algebra of Chapter 19. The line through two points is
$X \wedge Y \wedge \mathbf{n} _\infty$, its dual is the form that can be crossed with a
sphere, and the pair of points comes out of the product:

```rust
/// The same in conformal space, in which the ground is a vector.
fn ground_by_algebra(from: Vector3, direction: Vector3) -> Option<Vector3> {
    type M = Multivector<Cga3>;
    // In units of the Earth's radius, all coefficients are near 1.
    let start = from / EARTH;
    let line = M::point(start)
        .wedge(M::point(start + direction.normalized()?))
        .wedge(M::infinity())
        .dual();
    let ground = M::sphere([0.0; 3], 1.0);
    let points = line.wedge(ground).points()?.map(Vector3::from);
    let ahead = points
        .into_iter()
        .filter(|p| (*p - start).dot(direction) > 0.0);
    let distance = |p: &Vector3| (*p - start).length();
    ahead
        .min_by(|p, q| distance(p).total_cmp(&distance(q)))
        .map(|p| p * EARTH)
}
```

Note the first comment in the function. In kilometers, the coefficients of a point at this
distance are around 20 million, and Chapter 19 has measured what happens then. With the
radius of the Earth as the unit, all numbers are near 1.

The program points the camera at the delta, and then turns it a little beside it. Both
functions have to give the same answer:

```rust
// At 600 s the camera looks at the delta, and then a little beside it.
let time = 600.0;
let state = orbit.at(time).ok_or(lost)?;
let exact = attitude(state, delta.at(time)).ok_or("no attitude")?;
println!("\ncamera off by   sees             both ways agree to");
for error in [0.0_f64, 0.1, 1.0, 60.0] {
    // Turn the camera in its own frame, before the attitude acts.
    let slip = Rotor3::exp(Bivector3::E12 * error.to_radians());
    let direction = (exact * slip).rotate(Vector3::E1);
    let by_hand = ground_by_hand(state.position, direction);
    let by_algebra = ground_by_algebra(state.position, direction);
    match (by_hand, by_algebra) {
        (Some(one), Some(other)) => {
            let Site { north, east } = Site::below(one, time);
            let agree = (one - other).length() < 1e-6;
            let verdict = if agree { "1 mm" } else { "nothing" };
            println!("{error:5.1}°     {north:6.2}° N {east:6.2}° E   {verdict}");
        }
        (None, None) => println!("{error:5.1}°     only stars"),
        _ => return Err("the two methods disagree"),
    }
}
```

```text
camera off by   sees             both ways agree to
  0.0°      31.00° N  31.00° E   1 mm
  0.1°      31.00° N  31.01° E   1 mm
  1.0°      31.05° N  31.06° E   1 mm
 60.0°     only stars
```

Without an error, the camera sees the delta, so the attitude, the turning Earth and the line
of sight fit together. An error of 0.1° moves the picture by about 800 meters. This number
tells you how precisely the satellite must know its own attitude. And with an error of 60°
the camera sees no ground at all. Both methods say so by returning `None`.

Which way is better here? The quadratic equation. It is short, everybody can read it, and it
needs a small fraction of the time. The algebraic version is more general. Replace the
sphere by a plane or the line by a circle, and nothing else changes. But for this one task
you do not need that. It has served us well as an *independent check*. Two functions that
have almost nothing in common agree to a millimeter, and a mistake in one of them would be
very unlikely to occur in the other.

> [!TIP]
> The view `cargo run --example satellite` in `viewer/` shows the pass in three dimensions,
> with the plane of the orbit, the line of sight and the station.

## Can we trust it?

A simulation always prints numbers. How do we know that they are right? This program has
been checked in four ways, and they are useful for others as well:

1. **Known values.** The period of a circular orbit is $2\pi\sqrt{r^3/\mu}$. For 400 km this
   is 92.4 minutes, which agrees with what you find about real satellites at this height.
2. **Conserved quantities.** Kepler's areas must grow evenly. The library's tests also check
   the energy, which the program never uses.
3. **Two ways to one result.** The velocity comes from dual numbers. A difference of two
   positions should give the same. The ground point comes from two different formulas.
4. **Limits and inverses.** The site below the place where a site is, is this site. A camera
   that points at the delta sees the delta.

A circle would be too easy for the first three. So the program uses a second orbit, on which
the height changes from 800 km to 10,000 km:

```rust
// The tests of the chapter, on an ellipse that is far from a circle.
let ellipse = Orbit::new(turn * tilt, 12_000.0, 0.4, GRAVITY);
let ellipse = ellipse.ok_or("not an ellipse")?;
println!("\n  t/T    height    x ∧ v / 2      error of v");
println!("           (km)     (km²/s)          (m/s)");
for part in [0.0, 0.1, 0.3, 0.5] {
    let time = part * ellipse.period();
    let place = |t: f64| ellipse.at(t).map(|state| state.position);
    let State { position, velocity } = ellipse.at(time).ok_or(lost)?;
    let area = 0.5 * position.wedge(velocity).inner(ellipse.plane());
    let (before, after) = (place(time - 0.1), place(time + 0.1));
    let by_difference = (after.ok_or(lost)? - before.ok_or(lost)?) / 0.2;
    println!(
        "{part:5.1}   {:7.1}   {area:9.2}         {:.3}",
        position.length() - EARTH,
        1000.0 * (velocity - by_difference).length()
    );
}
```

```text
t/T    height    x ∧ v / 2      error of v
         (km)     (km²/s)          (m/s)
0.0     829.0    31693.42         0.000
0.1    2855.7    31693.42         0.000
0.3    8480.0    31693.42         0.000
0.5   10429.0    31693.42         0.000
```

The area per second is the same to all printed digits, near the Earth and far away. The
satellite is fast below and slow above, just so that the triangle has the same size. That is
Kepler's second law. We put it in only once, in the clock. That it comes out again from the
position and the velocity shows that the parts fit together.

These checks cannot tell you whether the *model* is right. If the plan is for next week, all
of them pass, and the satellite will still be somewhere else, because the bulge of the Earth
has turned its orbit. A correct calculation and a suitable model are two different things.
You need both.

## What have we built?

Look back at the tools that this program uses, and where they come from:

| Part | Tool | From |
|---|---|---|
| Plane of the orbit, swept area | bivector | Chapters 3 and 7 |
| Attitude, turning Earth | rotor | Chapter 8 |
| Rate of turning | logarithm of a rotor | Chapter 8 |
| Test of the ground point | meet of a line and a sphere | Chapters 14 and 19 |
| Kepler's equation, velocity | dual numbers | Chapter 20 |

The orbit and the attitude need no angles that lose their meaning in special cases. There
are no matrices whose rows and columns have to be remembered, and no arrow that points out
of a plane as a substitute for the plane. There is also not much code. Could the same
program be written with vectors, matrices and quaternions? Of course, and such programs fly
in real satellites. The numbers would be the same. What you have now is one language for all
the parts, in which every object has a type and a picture.

## Where to go from here

The satellite follows its orbit because the program says so. In **Volume 2**, forces make it
move. You will find out why the orbit is an ellipse, with a proof that needs a few products
of vectors, and why a satellite may start to tumble although nobody touches it. A tumbling
satellite is the capstone there too, built three times: after Newton, after Lagrange and
after Hamilton.

**Volume 3** begins with the $\nabla$ of Chapter 21 and ends with electromagnetic fields,
spacetime and spin. Read it after Volume 2, or directly, if fields interest you more than
mechanics.

If computing interests you more than physics, continue with **Volume 4**. It makes the
engine fast, and uses it for robots, cameras and data.

## Common confusions

**"Why does the ground track look like a wave?"** The orbit is a circle, and on the globe
the track is almost one. The map stretches the surface of a sphere into a rectangle, and
turns a tilted circle into a wave.

**"Is the attitude relative to the Earth?"** No, relative to the axes $\mathbf{e}_1$,
$\mathbf{e}_2$, $\mathbf{e}_3$, which do not turn with the Earth. The function `Site::at`
takes care of the turning ground.

**"Why is `at` not simply a loop that moves the satellite forward?"** Because there is a
formula. Loops with small steps are needed when several forces act at once, and they have
errors that grow with time. Volume 2, Chapter 3 begins with them.

## Summary

- An orbit is a rotor for its plane and its lowest point, two numbers for its shape, and a
  clock.
- Kepler's equation connects the clock with the position. Newton's method solves it, and the
  slope of the clock gives the velocity.
- An attitude is a rotor. A direction to look at and a second direction for the upper edge
  determine it, and the logarithm of two attitudes gives the rate of turning.
- The line of sight meets the ground in a pair of points, by a quadratic equation or by a
  product.
- Test a simulation with known values, conserved quantities and independent calculations,
  and remember that a correct program can contain an unsuitable model.

## Exercises

1. How high must a satellite fly over the equator so that it stays above the same place? Use
   `Orbit::period`, and `find_root` or a formula.
   *Hint:* its period has to be `EARTH_TURN`.

2. Derive Kepler's equation. The area that is swept from the center of the *ellipse* is
   $\frac12 a b E$, with $b = a\sqrt{1 - e^2}$. What is the difference to the area that is
   swept from the focus?
   *Hint:* it is a triangle whose corners are the center, the focus and the satellite.

3. The Sun is in the direction $\mathbf{s}$, very far away. Write a function that says
   whether the satellite is in the shadow of the Earth, and find out how many minutes per
   revolution our satellite is in the dark for $\mathbf{s} = \mathbf{e}_1$.
   *Hint:* it is in the shadow if it is behind the Earth and its distance from the line
   along $\mathbf{s}$ is smaller than the radius. This distance is the length of the part of
   its position in the plane `s.plane()`.

4. The camera has an opening angle of 2°. How wide is the strip of ground that it sees when
   the target is directly below, and how wide is it at 420 s?
   *Hint:* turn the line of sight by 1° to both sides, and measure the distance of the two
   points on the ground.

5. Describe the satellite with a motor from Chapter 18, `translation(position) * rotor`,
   that carries the frame of the camera into space. Then compute where the delta lies *in
   the frame of the camera*. Which of its coordinates must be zero?
   *Hint:* apply the inverse of the motor to the point.

6. Let the satellite look at a *second* target, 300 km south of the first, as soon as it has
   passed the closest approach. How long does it take to turn there with at most 2° per
   second? Use `log` and `interpolate`.
   *Hint:* the two attitudes belong to the same moment. The angle between them is the area
   of the logarithm.
