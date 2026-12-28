# Chapter 8 · The Algebra of Spacetime

Two people measure the same thing with different rulers and get different numbers. If the
rulers are merely turned against each other, the numbers combine into one that both agree
on, the square of the length, $x^2 + y^2 + z^2$. At the start of the twentieth century it
became clear that clocks and rulers in relative motion disagree too, about times as well as
distances. And that one combination survives here as well:

$$
t^2 - x^2 - y^2 - z^2
$$

A quantity on which all observers agree calls for a vector whose square it is. That is the
entire step from space to spacetime. Volume 1, Chapter 11 prepared it by asking what happens
when basis vectors square to $-1$. This chapter finds out what the answer is good for.

**In this chapter you will learn:**

- why all observers agree on one combination of a time and a distance;
- the algebra of spacetime, and what its sixteen blades square to;
- what a clock measures, and why the straight path takes the longest time;
- how an observer splits spacetime into time and space with one product;
- why the algebra of space sits inside the algebra of spacetime;
- why muons from the upper atmosphere reach the ground.

## Events and intervals

An **event** is something that happens at one place and at one time: a flash, a click, a
landing. The strange thing is not the event but the speed of light. It is the same for
everybody. Run after a ray of light, and it still leaves you with 299 792 kilometers per
second. This has been measured again and again, and the whole chapter follows from it.

Take the simplest of all clocks: two parallel mirrors with a flash of light that runs back
and forth between them. One tick is one round trip.

![A clock made of light: for somebody who passes by, the light has a longer way.](../images/ch08-light-clock.svg)

Somebody carries this clock along. For this person a tick takes the time $\tau$, so the
mirrors have the distance $\tau/2$. (We measure distances in light-seconds, so that the
speed of light is 1.) Somebody else sees the clock pass by. For the second person the light
runs along a zigzag, which is longer. The speed is the same, so the tick takes a longer time
$t$. During this tick, the clock has moved on by a distance $x$. Pythagoras gives
$(t/2)^2 = (\tau/2)^2 + (x/2)^2$, or

$$
\tau^2 = t^2 - x^2
$$

(Both agree on the distance between the mirrors, since it is at right angles to the motion.
If moving things became narrower, two equal rings that fly toward each other would each have
to slip through the other.)

Now look at what has happened to the symbols. The clock's $\tau$ does not depend on who
watches. The $t$ and the $x$ do: a third person, with another speed, has other values for
both. But $t^2 - x^2$ is the same for all of them. It belongs to the two events themselves,
to the start and the end of the tick, as the length of a stick belongs to the stick. The
square of this **interval** between two events can have either sign, and so there are three
kinds of pairs:

![From the event in the middle: all arrows have the same square, up to the sign.](../images/ch08-separations.svg)

This is a **spacetime diagram**. Time points up, one direction of space to the right, and
light moves along the diagonals. The blue arrows are all one second long *for a clock that
is carried along them*, although they do not look it. We draw on Euclidean paper something
that is not Euclidean, as a map of the Earth on flat paper distorts Greenland. Where circles
are the points at the same distance, we now find hyperbolas.

The library sorts pairs of events in the same way:

```rust
/// What can travel from one event to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Separation {
    /// A clock. On the straight way, it shows this time.
    Time(f64),
    /// Light, and nothing else.
    Light,
    /// Nothing. Somebody finds the events simultaneous, at this distance.
    Space(f64),
}

impl Separation {
    /// Looks at the square of the vector between the events.
    pub fn of(step: Spacetime) -> Self {
        let square = (step * step).scalar();
        // The time and the distance are rounded. Are they equal up to that?
        let size: f64 = step.terms().map(|(_, x)| x * x).sum();
        if square.abs() <= 1e-12 * size {
            Self::Light
        } else if square > 0.0 {
            Self::Time(square.sqrt())
        } else {
            Self::Space((-square).sqrt())
        }
    }
}
```

```text
events                         time (ms)  light needs
two beats of a heart            1000.000        0.000   a clock
take-off and landing        28800000.000       20.681   a clock
a laser hits the Moon           1282.220     1282.220   only light
two ends of an accelerator         0.001        0.010   nothing, 2.985 km
```

In everyday life, distances are ridiculously short. Between the take-off and the landing of
a plane light could cross the Atlantic more than a million times. That is why physics could
do without spacetime until the end of the nineteenth century. The last line is different:
two signals at the ends of a particle accelerator, three kilometers apart, within a
microsecond. Nothing can travel from one to the other. Neither can have caused the other,
and the question of which came first will turn out to have no answer on which all agree.

## Four basis vectors

We want $t^2 - x^2 - y^2 - z^2$ to be the square of a vector. So we need four perpendicular
basis vectors with

$$
\gamma_0^2 = 1, \qquad \gamma_1^2 = \gamma_2^2 = \gamma_3^2 = -1
$$

The event at the time $t$ and the place $(x, y, z)$ is
$t\gamma_0 + x\gamma_1 + y\gamma_2 + z\gamma_3$, as seen from an origin that we choose.
Perpendicular vectors anticommute, all mixed terms cancel, and the square is the interval.
The names are traditional. Paul Dirac introduced the $\gamma$ in 1928 as matrices, for a
purpose that Chapter 15 will explain. Here they are *vectors*, and his matrices are one way
to write them down, as a rotation matrix is one way to write down a rotation.

From here on, vectors of spacetime are written in plain italics, such as $x$, $u$, $p$. Bold
letters are kept for what an observer calls vectors: places, velocities, electric fields.

```rust
/// An element of the algebra of spacetime.
pub type Spacetime = Multivector<Sta>;

/// The event at a time and a place, `t γ0 + x γ1 + y γ2 + z γ3`.
///
/// Times and lengths have the same unit: the speed of light is 1.
pub fn event(time: f64, place: Vector3) -> Spacetime {
    let [g0, g1, g2, g3] = [0, 1, 2, 3].map(Spacetime::basis);
    g0 * time + g1 * place.x + g2 * place.y + g3 * place.z
}

/// The way back: the time and the place, as numbers.
pub fn time_and_place(x: Spacetime) -> (f64, Vector3) {
    let [time, x, y, z] = [0, 1, 2, 3].map(|k| x[Blade::vector(k)]);
    (time, Vector3::new(x, y, z))
}
```

`Sta`, for *spacetime algebra*, has existed since Volume 1, Chapter 11. Not one line of
`Multivector` has to change. The test in Volume 1, Chapter 12 that checks the laws of the
product in every algebra has always included this one.

Four vectors have sixteen products: 1 number, 4 vectors, 6 areas, 4 volumes and the unit
volume $I = \gamma_0\gamma_1\gamma_2\gamma_3$ of all four dimensions. These are the squares
of all but the number:

```text
(g0)² =  1   (g1)² = -1   (g2)² = -1   (g3)² = -1
(g01)² =  1   (g02)² =  1   (g12)² = -1   (g03)² =  1   (g13)² = -1   (g23)² = -1
(g012)² = -1   (g013)² = -1   (g023)² = -1   (g123)² =  1
(g0123)² = -1
```

Two things deserve attention. There are two kinds of areas, three that square to $+1$ and
three that square to $-1$. And $I$ squares to $-1$, as in space, but it does *not* commute
with everything. To move a vector through $I$, it has to pass three vectors that are
perpendicular to it, each time with a change of sign. So $I$ anticommutes with vectors, and
commutes with areas. In space, there were only two others to pass.

> [!NOTE]
> Many books take the opposite signs, $-1$ for time and $+1$ for space. No measurement can
> tell the difference, but formulas change their signs. Appendix A lists who uses what.

## The time a clock shows

A particle, a person or a clock is an event at each moment. Together, these events form its **worldline**.
A clock measures the length of its own worldline, in the sense of this geometry. If the
journey consists of straight parts, the time is a sum:

```rust
/// The time that a clock shows after a journey from event to event.
///
/// `None` if a part of the journey is not slower than light. Whether each event is
/// later than the one before is not checked.
pub fn clock_time(journey: &[Spacetime]) -> Option<f64> {
    journey
        .windows(2)
        .map(|part| match Separation::of(part[1] - part[0]) {
            Separation::Time(time) => Some(time),
            Separation::Light | Separation::Space(_) => None,
        })
        .sum()
}
```

For a curved worldline $x(\lambda)$ the sum becomes an integral,
$\tau = \int\sqrt{\dot{x}^2}\thinspace d\lambda$, as for the length of any curve. The time $\tau$ is
called the **proper time**, which means the clock's own time.

One twin stays at home for ten years. The other flies away and turns around after half of
the time. On the calendar at home both halves take five years. In the picture, every dot is
a birthday:

![Ten years at home are six years for a traveler with 0.8 of the speed of light.](../images/ch08-twins.svg)

The program calculates it for several speeds:

```rust
let [start, end] = [0.0, 10.0].map(|t| event(t, Vector3::default()));
println!("\nspeed    ten years at home, for the traveler");
for speed in [0.1, 0.5, 0.8, 0.99, 0.999] {
    let turn = event(5.0, Vector3::E1 * (5.0 * speed));
    if let Some(years) = clock_time(&[start, turn, end]) {
        println!("{speed:5.3}    {years:6.3}");
    }
}
```

```text
speed    ten years at home, for the traveler
0.100     9.950
0.500     8.660
0.800     6.000
0.990     1.411
0.999     0.447
```

At 0.8 of the speed of light, each half is $\sqrt{5^2 - 4^2} = 3$ years long. The traveler
comes back at the age of six, and the twin at home is ten. In the drawing the detour looks
longer. In spacetime it is *shorter*, because the part in space is subtracted. This is no
paradox but the triangle inequality of another geometry, and Exercise 2 proves it. Nor are
the two in the same situation, so that each could claim the same about the other. One
worldline is straight, and the other has a corner.

So the straight line between two events is the *longest*. The program tries 10 000 random
journeys with nine stops and throws away those that would have to be faster than light:

```text
4958 random journeys
between 5.31 and 9.25 years, none above 10
```

You have met this kind of statement before. In Volume 2, Chapter 9, a body took the path
with the least action, or at least one where the action does not change to first order. Here
is what lies behind it for a free body: of all worldlines between two events, it takes the
one on which its own clock shows the most time. Chapter 10 makes the action of a particle
out of this sentence.

## An observer is a vector

Somebody who moves uniformly has a straight worldline. Its direction, scaled to the square
1, says everything about the motion. We call it the **velocity in spacetime** $u$. The
observer who has been at rest in our coordinates so far is $\gamma_0$. Somebody else, with
the ordinary velocity $\mathbf{v}$, moves by $\mathbf{v}$ per unit of time, so the direction
is $\gamma_0 + v_1\gamma_1 + v_2\gamma_2 + v_3\gamma_3$. Its square is $1 - \mathbf{v}^2$,
and therefore

$$
u = \frac{\gamma_0 + v_1\gamma_1 + v_2\gamma_2 + v_3\gamma_3}{\sqrt{1 - \mathbf{v}^2}}
$$

For $\lvert\mathbf{v}\rvert \ge 1$ there is no such vector. This is how the algebra says
that nothing with a clock can reach the speed of light.

What does the observer $u$ measure? Multiply the event by $u$. Let us do it for $\gamma_0$
first:

$$
x\gamma_0 = (t\gamma_0 + x_1\gamma_1 + x_2\gamma_2 + x_3\gamma_3)\thinspace \gamma_0 = t + x_1\gamma_1\gamma_0 + x_2\gamma_2\gamma_0 + x_3\gamma_3\gamma_0
$$

The number is the time. The rest is an area for each direction of space. Since this pattern
will accompany us to the end of the volume, these areas get a familiar name:

$$
\mathbf{e}_k = \gamma_k\gamma_0, \qquad x\gamma_0 = t + \mathbf{x}
$$

For any other observer, the product does the same. The part $x \cdot u$ is the time that $u$
measures, and $x \wedge u$ is the place, relative to $u$:

```rust
/// The velocity in spacetime of something that moves with `v`: a vector with square 1.
///
/// `None` from the speed of light on.
pub fn velocity(v: Vector3) -> Option<Spacetime> {
    let direction = event(1.0, v);
    let is_slow = (direction * direction).scalar() > 0.0;
    is_slow.then(|| direction / direction.norm())
}

/// The time and the place of an event for an observer: the two parts of `x u`.
pub fn observe(x: Spacetime, observer: Spacetime) -> (f64, Spacetime) {
    let product = x * observer;
    (product.scalar(), product.grade(2))
}
```

![The observer u finds the event x at the time t. The green lines are perpendicular to u.](../images/ch08-split.svg)

The picture shows how to read this off a diagram. All events with $x \cdot u = 0$ are
simultaneous with the origin, *for* $u$. They lie on a line that is perpendicular to $u$. On
paper it does not look perpendicular. It is the mirror image of the worldline at the ray of
light. For $\gamma_0$ this gives the horizontal line, as it should. For somebody who moves
to the right, the line rises to the right. So two observers disagree about what "now" means
at another place. This is the point that takes the most time to get used to, and most
paradoxes of relativity are questions in which a "now" is hidden.

The interval is still the same for both, and the proof is one line. The reverse of $x u$ is
$u x = t - \mathbf{x}$, so

$$
x^2 = x\thinspace u\thinspace u\thinspace x = (t + \mathbf{x})(t - \mathbf{x}) = t^2 - \mathbf{x}^2
$$

with the time and the place of *any* observer. Only $u^2 = 1$ was used.

## The space inside spacetime

We have called $\gamma_1\gamma_0$, $\gamma_2\gamma_0$ and $\gamma_3\gamma_0$ by the names of
the basis vectors of space. Do they deserve it? The rules of space are that they square to 1
and anticommute:

$$
\mathbf{e}_1^2 = \gamma_1\gamma_0\gamma_1\gamma_0 = -\gamma_1^2\thinspace \gamma_0^2 = 1, \qquad
\mathbf{e}_1\mathbf{e}_2 = \gamma_1\gamma_0\gamma_2\gamma_0 = -\gamma_1\gamma_2 = \gamma_2\gamma_1 = -\mathbf{e}_2\mathbf{e}_1
$$

They do. And everything in Volume 1 followed from these rules. So the products of the
$\mathbf{e}_k$ *are* the algebra of space, inside the algebra of spacetime. Every product of
the $\mathbf{e}_k$ contains an even number of $\gamma$, so it is the **even part** of
spacetime. Both have eight dimensions. Even the unit volumes agree:

$$
\mathbf{e}_1\mathbf{e}_2\mathbf{e}_3 = \gamma_0\gamma_1\gamma_2\gamma_3 = I
$$

In the program this is a conversion, and a test checks that it respects the product:

```rust
/// A blade of space in spacetime: every factor `e_k` becomes `γ_k γ0`.
fn relative(blade: Blade) -> Spacetime {
    let g0 = Spacetime::basis(0);
    blade
        .factors()
        .map(|k| Spacetime::basis(k + 1) * g0)
        .product()
}

impl From<Multivector<G3>> for Spacetime {
    fn from(element: Multivector<G3>) -> Self {
        element.terms().map(|(blade, x)| relative(blade) * x).sum()
    }
}

/// A vector of space, or any other element, as the observer `γ0` finds it in spacetime.
pub fn in_spacetime(element: impl Into<Multivector<G3>>) -> Spacetime {
    element.into().into()
}

/// The even part of an element, as the observer `γ0` writes it in the algebra of space.
pub fn in_space(element: Spacetime) -> Multivector<G3> {
    let part = |blade| {
        let unit = relative(blade);
        // The square of a unit blade is 1 or -1, so its cube is its inverse.
        (unit * unit * unit * element).scalar()
    };
    blades::<G3>().into_iter().map(|b| (b, part(b))).collect()
}
```

Think about what this means for the first seven chapters. The electromagnetic field was
$F = \mathbf{E} + I\mathbf{B}$, a vector plus an area. In spacetime, a vector $\mathbf{e}_k$
is an area with one direction of time, and an area such as $\mathbf{e}_1\mathbf{e}_2$ is one
without. So $F$ is simply an area of spacetime, a single thing with six components. The
split into electric and magnetic was made by an observer. Chapter 11 is about this.

Another observer has another copy of space. This is what the program prints for the Earth
and for a particle that flies down with 0.998 of the speed of light:

```text
the directions of space for Earth and for the muon
Earth   e1 = -g01   e1 e1 = 1   e1 e2 = -g12
muon    e1 = -15.82 g01 - 15.79 g13   e1 e1 = 1   e1 e2 = -g12
```

The first basis vectors are different areas of spacetime, and each squares to 1. (`-g01` is
$\gamma_1\gamma_0$, with the factors in the order of the library.) The product of the first
two is the same for both. An area of space at right angles to the motion is the same for
both observers, for the same reason as the distance of the mirrors.

## Two kinds of areas

We have found the two kinds of areas in the table of squares. Now we can name them. Those
that square to $+1$ contain a direction of time; they are what an observer calls a direction
in space. Those that square to $-1$ lie in space completely.

In Volume 1, Chapter 16, the exponential of an area was a motion, and the square of the area
decided which: a rotation for $-1$, a translation for 0, and for $+1$ a motion along a
hyperbola. You have just seen these hyperbolas. In the second figure, the tips of the blue
arrows lie on one, and a motion that takes one arrow to the next takes one observer to
another. This is a change of speed, a *boost*. The next chapter is about it.

## At work: muons, and a satellite

When cosmic rays hit the upper atmosphere, they create muons, relatives of the electron that
live for only 2.2 microseconds on average. In this time light covers 660 meters. But muons
are created at an altitude of about 15 kilometers, and many of them are registered on the
ground. About one passes through your hand every second.

Let a muon with 0.998 of the speed of light be the origin. The ground is a worldline too:
always at the same place, at every time. With the velocity of the muon, the program asks for
the time and the distance of three events, first for the Earth and then for the muon:

```rust
// A muon is made 15 km above the ground and falls with 0.998 of the speed of light.
let speed = 0.998;
let height = 15.0 / LIGHT;
let Some(muon) = velocity(Vector3::E3 * -speed) else {
    return;
};
let ground = |time| event(time, Vector3::E3 * -height);

// When is the ground simultaneous with the origin? For the muon, `x · u` is zero.
let offset = ground(0.0).scalar_product(muon) / earth.scalar_product(muon);
let events = [
    ("the muon reaches the ground", ground(height / speed)),
    ("the ground at 0, on Earth", ground(0.0)),
    ("the ground at 0, for the muon", ground(-offset)),
];
println!("                                     Earth              muon");
println!("event                                µs      km        µs      km");
for (name, x) in events {
    print!("{name:30}");
    for observer in [earth, muon] {
        let (time, place) = observe(x, observer);
        print!("  {:7.2} {:7.2} ", time + 0.0, place.norm() * LIGHT);
    }
    println!();
}
```

```text
                                     Earth              muon
event                                µs      km        µs      km
the muon reaches the ground       50.13   15.00      3.17    0.00 
the ground at 0, on Earth          0.00   15.00   -789.93  237.29 
the ground at 0, for the muon     49.93   15.00      0.00    0.95 
```

The first line answers the question. On Earth, 50 microseconds pass until the muon reaches
the ground. The muon's own clock shows 3.17. The share of the muons that are still alive
after each of these times is very different:

```text
still alive, by the clock of Earth: 1.2e-10
still alive, by the clock of the muon: 2.4e-1
```

By the clock of the Earth, one muon in eight billion would arrive. By their own, it is about
a quarter, and this is what is measured. (Real muons have many different energies, and they
lose some of it in the air. In a storage ring at CERN, where all have the same speed, the
longer life was confirmed in the 1970s to about one part in a thousand.)

What does the muon say to that? It is at rest, and its clock is not slow at all. The third
line has the answer. At the moment when it is made, *in the muon's opinion of this moment*,
the ground is only 950 meters away. It comes nearer at 0.998 of the speed of light and
arrives after 3.17 microseconds. The two stories have the same end, and each is complete.

And the second line? It is the ground at the moment which the *Earth* calls the same. For
the muon this event lies 790 microseconds in the past, when the ground was still 237
kilometers away. In a diagram, this is the tilted line again. Whoever says "the atmosphere
is 15 kilometers thick, whoever looks" has a "now" in the sentence.

The same subtraction matters for navigation satellites, which are nothing but clocks in
orbit. They move with only 3.9 kilometers per second:

```text
a satellite's clock loses 7.2 µs per day
```

In 7.2 microseconds, light travels two kilometers, so this cannot be ignored. The larger
part of the correction has the opposite sign and comes from gravity, which this chapter
leaves out. Chapter 19 has a few words on it.

## Common confusions

**"The moving clock runs slow, so something happens to the clock."** Nothing happens to it.
It measures the length of its worldline, and does so correctly. Two paths between the same
two points may have different lengths, and nobody says that something has happened to the
ruler.

**"Relativity says that everything is relative."** The opposite is the point of this
chapter. Times and distances depend on the observer. The interval does not, nor does any
other relation between the vectors themselves, and laws of nature are about those.

**"A place is a vector, and now it is supposed to be an area?"** It depends on the algebra
you look from. In spacetime, a place relative to an observer is the area between two
vectors, the event and the observer. In the smaller algebra of space it is a vector. The
product is the same, and this is all that a calculation uses.

**"Is $I$ of spacetime the same as $I$ of space?"** For an observer, yes:
$\mathbf{e}_1\mathbf{e}_2\mathbf{e}_3 = \gamma_0\gamma_1\gamma_2\gamma_3$. Within the even
part it commutes with everything, as you are used to. It anticommutes with the vectors of
spacetime, which do not belong to the even part.

## Summary

- The speed of light is the same for everybody. From this follows that all observers agree
  on $t^2 - \mathbf{x}^2$, although they disagree on both parts.
- Spacetime has four basis vectors, $\gamma_0^2 = 1$ and $\gamma_k^2 = -1$. An event is a
  vector, and its square is the interval.
- A positive square means that a clock can travel along the vector, and the root is the time
  it shows. For light, the square is zero. If it is negative, nothing can travel between the
  events.
- The straight worldline between two events takes the longest time.
- An observer is a vector $u$ with $u^2 = 1$. The product $xu$ gives the time $x\cdot u$ and
  the place $x\wedge u$.
- The areas $\mathbf{e}_k = \gamma_k\gamma_0$ obey the rules of space. The even part of the
  algebra of spacetime is the algebra of space, one copy for each observer.
- Three of the six basis areas square to $+1$, three to $-1$. The next chapter turns in the
  planes of the first kind.

## Exercises

1. Take the events $a = (5; 3, 0, 0)$, $b = (3; 0, 5, 0)$ and $c = (3; 1, 2, 2)$, with the
   time first. What can travel from the origin to each of them? And what from $a$ to $b$? *Hint:*
   the square of a difference of vectors contains only the differences of the components.

2. Prove that the detour is shorter: if $a$ and $b$ are two parts of a journey, both forward
   in time, then $\sqrt{(a+b)^2} \ge \sqrt{a^2} + \sqrt{b^2}$. *Hint:* square both sides. It
   remains to show that $u \cdot w \ge 1$ for two velocities in spacetime. Take $u$ as the
   observer.

3. Show that $I = \gamma_0\gamma_1\gamma_2\gamma_3$ anticommutes with $\gamma_2$ and
   commutes with $\gamma_1\gamma_2$. What is the grade of $\gamma_0 I$, and which is the
   direction it is perpendicular to? *Hint:* count how many vectors a factor has to pass,
   and do not forget that it commutes with itself.

4. Declare an algebra with the opposite signs, $-1$ for `g0` and 1 for `g1`, `g2` and `g3`,
   and print the table of squares. Count how many of the 16 blades square to $+1$ in each of
   the two algebras. Why does the count prove that no renaming of the vectors can turn one
   algebra into the other, and why does it not matter for the even part? *Hint:* the macro
   `algebra!` is exported by `bladeworks`. A renaming could only exchange the entries of the
   table.

5. A plane is in the air for 8 hours and covers 6200 kilometers. How much less does a clock
   on board show? The program `ch08_events` finds 20.681 milliseconds for the light. *Hint:*
   for $x \ll t$ the difference $t - \sqrt{t^2 - x^2}$ is nearly $x^2/2t$. In 1971, Joseph
   Hafele and Richard Keating took atomic clocks on flights around the world to measure such
   differences, together with the effect of gravity.

6. A muon runs in a circle at the speed 0.9. Approximate its worldline by $n$ straight parts
   between events on it, and call `clock_time` for $n = 6, 12, 24, \dots$ Do the times
   approach $t\sqrt{1 - v^2}$ from above or from below? What would the length of a polygon
   in a circle do? *Hint:* the straight parts are shortcuts in space, so the muon would be
   slower on them.
