# Chapter 6 · Light

Remove all charges and currents from the equation of the last chapter. You might expect that
nothing is left. But the equation $(\partial_t + \nabla)F = 0$ has solutions other than
zero, and they do not stand still. In 1862 Maxwell calculated how fast they move, from two
constants that had been measured with jars, wires and a balance. The result was the speed of
light, within the errors of measurement. He concluded that light *is* such a solution.

What moves is a small pattern: a vector and an area, locked to each other and to the
direction of travel. In geometric algebra the lock is an equation with three symbols. In
some light, the pattern turns as it goes. Turning is the business of rotors, so we already
know everything about it.

**In this chapter you will learn:**

- the plane wave, and the condition $\hat{\mathbf{k}}F = F$ that contains all its right
  angles;
- why a light wave squares to zero;
- circular, linear and elliptic polarization as two arrows that turn;
- how 3D glasses in the cinema work, and why you may tilt your head;
- how a ray is reflected and refracted, and how much of each;
- why sunglasses block the glare of water.

## A pattern that travels

Let $\hat{\mathbf{k}}$ be a unit vector, the direction of travel. A pattern that moves in
this direction with the speed 1 without changing its shape is a function of
$t - \hat{\mathbf{k}}\cdot\mathbf{x}$ only. (Go one meter forward and wait until light would
have arrived, and you see the same thing again.) So we try

$$
F(t, \mathbf{x}) = F_0\thinspace  f(t - \hat{\mathbf{k}}\cdot\mathbf{x})
$$

with a constant multivector $F_0$ and any function $f$ of one number: a pulse, a sine, a
piece of music. The time derivative of $f$ is $f'$, and by the rules of Chapter 1 the vector
derivative is $\nabla f = -\hat{\mathbf{k}}\thinspace f'$. Maxwell's equation says
$(1 - \hat{\mathbf{k}})\thinspace F_0\thinspace f' = 0$, that is

$$
\hat{\mathbf{k}}\thinspace F_0 = F_0
$$

*Multiplying the field by the direction of travel does not change it.* Everything about
light in empty space follows from this line. Write it for $F_0 = \mathbf{E} + I\mathbf{B}$
and compare the grades. There is no number on the right side, so
$\hat{\mathbf{k}}\cdot\mathbf{E} = 0$, and no volume, so
$\hat{\mathbf{k}}\cdot\mathbf{B} = 0$. Both fields are perpendicular to the direction. The
area on the left is $\hat{\mathbf{k}}\wedge\mathbf{E}$, and so

$$
I\mathbf{B} = \hat{\mathbf{k}}\thinspace \mathbf{E}
$$

The magnetic area is spanned by the direction of travel and the electric vector. It has the
same size as the electric field. If you prefer the arrow,
$\mathbf{B} = \hat{\mathbf{k}}\times\mathbf{E}$ is perpendicular to both. So the electric
vector alone determines the wave:

$$
F_0 = (1 + \hat{\mathbf{k}})\thinspace \mathbf{E}_0
$$

The factor $1 + \hat{\mathbf{k}}$ is remarkable. Its product with $1 - \hat{\mathbf{k}}$ is
zero, although neither of the two is zero. Such elements have no inverse. And if we square
the field, $\mathbf{E}_0$ passes $\hat{\mathbf{k}}$ with a change of sign, and
$F_0^2 = (1 + \hat{\mathbf{k}})(1 - \hat{\mathbf{k}})\thinspace \mathbf{E}_0^2 = 0$. *A light wave
squares to zero.* This means that the electric and the magnetic part have the same size and
are perpendicular. In Chapter 11, we will see that observers in rockets disagree about
$\mathbf{E}$ and $\mathbf{B}$, but not about $F^2$. If a field is a light wave for one of
them, it is one for all.

The energy flow is as simple. The product $\frac12 F\widetilde{F}$ of Chapter 5 is
$\mathbf{E}^2\thinspace (1 + \hat{\mathbf{k}})$. The energy density is $\mathbf{E}^2$, and the flow
is the density times the direction. The whole energy travels with the speed of light.

### Light pushes

Energy that arrives with the speed of light also brings momentum, in our units as much as
the energy itself. Sunlight brings 1361 watts to each square meter above the atmosphere.
Divided by the speed of light in meters per second, this is a pressure of
$4.5 \cdot 10^{-6}$ newtons per square meter, and twice as much on a mirror, which throws
the momentum back. A solar sail of 100 by 100 meters is pushed with the weight of a
nine-gram letter. That is enough to travel between planets, if you have time.

## Polarization

Light of a pure color is a pattern that repeats. In the simplest case, $f$ is a cosine and
the electric arrow swings along a line. Such light is **linearly polarized**. But the arrow
can also keep its length and turn. How do we write that?

Because of $\hat{\mathbf{k}}F_0 = F_0$, multiplying by $I$ is the same as multiplying by
$I\hat{\mathbf{k}}$, the area perpendicular to the direction of travel. (The volume $I$
commutes with everything.) So a factor $e^{I\varphi}$, which looks like a mysterious complex
phase, is a rotation in the wavefront:

$$
F_0\thinspace e^{I\varphi} = (1 + \hat{\mathbf{k}})\thinspace e^{I\hat{\mathbf{k}}\varphi}\thinspace \mathbf{E}_0
$$

By the rules of Volume 1, Chapter 5, the arrow $\mathbf{E}_0$ is turned by the angle
$-\varphi$ in the plane $I\hat{\mathbf{k}}$. Let $\varphi$ grow with the time, and you have
the two **circular** waves:

$$
F = F_0\thinspace e^{\pm I(\omega t - \mathbf{k}\cdot\mathbf{x})}
$$

with $\mathbf{k} = \omega\hat{\mathbf{k}}$. In optics textbooks, a wave is written with a
complex exponential, and at the end one takes the real part. Here there is no real part to
take. The exponential turns the actual field.

![Snapshots of two waves that run to the right. On the left, the electric arrow swings along a line. On the right, it turns.](../images/ch06-waves.svg)

Which one is right-handed? Look into the light. With the plus sign, the arrow turns
clockwise. Most books on optics call this *right* circular, and the arrows in a snapshot
form a right-handed screw. Most physicists and radio engineers look along the ray and call
the same wave *left*-handed. Both conventions are in use, and no argument will settle it. If
it matters, say from where you look.

### Two circles make everything

Add the two circular waves with equal strength. One arrow turns to the left, the other to
the right, and the sum swings along a line. With different strengths, the tip of the sum
describes an ellipse. That is all that light of one color can do. Two strengths and two
phases determine the state.

In the program, we look into the light and use the algebra of the plane. As in Chapter 1,
$\mathbf{e}_1\mathbf{E}$ is a complex number, a number plus an area. Each circle is one such
number, times a factor that turns:

```rust
/// Light of one color, seen by the eye that it hits.
///
/// The electric field is the sum of two arrows that turn in opposite directions. In the
/// plane of the wave, `e1 E = a e^(Iωt) + b e^(-Iωt)`.
#[derive(Clone, Copy)]
struct Light {
    a: Even2,
    b: Even2,
}

impl Light {
    /// Light that swings along a line, at an angle to the horizontal.
    fn linear(angle: f64) -> Self {
        let half = Even2::from(Rotor2::new(-2.0 * angle)) * 0.5;
        Self { a: half, b: half }
    }

    /// The electric field at a moment, given by the angle `ωt`.
    fn field(self, phase: f64) -> Vector2 {
        let turn = turn(phase);
        Vector2::E1 * (self.a * turn + self.b * turn.reverse())
    }

    /// The energy, averaged over one swing.
    fn intensity(self) -> f64 {
        self.a.length_squared() + self.b.length_squared()
    }
}

/// The complex number `e^(Iφ)`.
fn turn(angle: f64) -> Even2 {
    Even2::from(angle.cos()) + Bivector2 { xy: angle.sin() }.into()
}
```

Optics books use a column of two complex numbers for the horizontal and the vertical swing,
called a Jones vector. It contains the same information, sorted differently. The horizontal
swing consists of two circles, and a circle consists of two swings.

### A crystal that delays

In some crystals and plastics, light that swings vertically is slower than light that swings
horizontally. Behind such a sheet, the vertical swing is late by some angle. Our second
function describes the sheet, and a filter that absorbs the vertical swing is the same
function with a factor of zero:

```rust
impl Light {
    /// The same light, seen by an eye that is tilted.
    fn tilted(self, angle: f64) -> Self {
        let back = turn(-angle);
        Self {
            a: self.a * back,
            b: self.b * back,
        }
    }

    /// The light behind a crystal that delays the vertical swing by the angle `delay`,
    /// and lets the fraction `vertical` of it pass.
    fn through(self, vertical: f64, delay: f64) -> Self {
        // The horizontal and the vertical part of both circles.
        let (a, b) = (self.a, self.b);
        let along = [(a + b.reverse()) * 0.5, (b + a.reverse()) * 0.5];
        let across = [(a + -b.reverse()) * 0.5, (b + -a.reverse()) * 0.5];
        Self {
            a: along[0] + across[0] * turn(-delay) * vertical,
            b: along[1] + across[1] * turn(delay) * vertical,
        }
    }

    /// A filter that lets only the horizontal swing pass.
    fn polarizer(self) -> Self {
        self.through(0.0, 0.0)
    }
}
```

Send light through it that swings at an angle of $45°$, and measure the shortest and the
longest arrow during one swing:

```text
light at 45° behind a crystal: longest and shortest arrow, direction
  delay   0°   1.000  0.000   a line
  delay  45°   0.924  0.383   counterclockwise
  delay  90°   0.707  0.707   counterclockwise
  delay 180°   1.000  0.000   a line
  delay 270°   0.707  0.707   clockwise
```

With a delay of a quarter of a swing, both arrows are equally long, and the light is
circular. With half a swing, it is linear again, but it now swings along the other diagonal.
A longer delay makes the arrow turn the other way.

## At work: glasses for the cinema

**Engineering.** For a film in three dimensions, each eye must see a different picture. The
projector sends both to the same screen, with different polarization, and a filter in front
of each eye lets only one of them pass. The first systems used linear light, with two
directions at right angles, for example vertical for the right eye and horizontal for the
left. It works well, until you lean your head on somebody's shoulder.

Circular light has no direction that could be tilted. If you turn the head by $10°$, the
arrow only reaches each position a little earlier or later. So the modern filters consist of
two layers. A crystal turns circular light into linear light, and a linear filter behind it
blocks it or lets it pass. Because both layers are in the glasses, they always fit together.

The program tilts the head and calculates how much of the wrong picture passes:

```rust
println!("\nthe wrong picture in 3D glasses, in percent");
println!("head tilted     linear filters     circular filters");
for degrees in [0.0_f64, 5.0, 10.0, 20.0, 45.0] {
    let tilt = degrees.to_radians();
    // The left eye must not see light that is meant for the right one.
    let vertical = Light::linear(FRAC_PI_2);
    let linear = vertical.tilted(tilt).polarizer();
    let circular = Light::linear(FRAC_PI_4).through(1.0, FRAC_PI_2);
    // A crystal turns circular light into linear light, and a filter blocks it.
    let seen = circular.tilted(tilt).through(1.0, FRAC_PI_2);
    let seen = seen.tilted(FRAC_PI_4).polarizer();
    let percent = |x: Light, whole: Light| {
        (100.0 * x.intensity() / whole.intensity() * 1e6).round() / 1e6
    };
    println!(
        "{degrees:9}°   {:13.1}   {:18.1}",
        percent(linear, vertical),
        percent(seen, circular)
    );
}
```

```text
the wrong picture in 3D glasses, in percent
head tilted     linear filters     circular filters
        0°             0.0                  0.0
        5°             0.8                  0.0
       10°             3.0                  0.0
       20°            11.7                  0.0
       45°            50.0                  0.0
```

With linear filters, a tilt of $10°$ lets 3 percent of the wrong picture through, which is
visible as a ghost. With circular filters, the head can be tilted at will. (In reality, the
delay of a crystal is a quarter of a swing for one color only, and so a faint ghost
remains.)

## A ray meets a surface

A ray of light hits the surface of a lake. One part is reflected, the other goes into the
water in a new direction. In which direction, and how much?

*Directions.* In water, light is slower than in empty space by the factor $n = 1.333$, the **refractive
index**. At the surface, all three waves must swing in step, at every point and at all
times. So the parts of $\mathbf{k}$ *along* the surface must be the same. For the reflected
wave, which has the same speed as the incoming one, only the part across the surface can
change its sign. It is a reflection:

$$
\mathbf{k}_r = -\mathbf{n}\thinspace \mathbf{k}\thinspace \mathbf{n}
$$

The refracted wave has an $n$ times longer $\mathbf{k}$, since the crests are closer
together. If the angles are measured from the vertical, the equality of the parts along the
surface says $\sin\alpha = n\sin\beta$. This is the law of Snell.

```rust
/// The directions of the three rays at a surface.
struct Rays {
    incoming: Vector3,
    reflected: Vector3,
    /// `None` if no light gets through.
    refracted: Option<Vector3>,
}

impl Rays {
    /// `index` is the refractive index below the surface, divided by the one above.
    fn new(angle: f64, index: f64) -> Self {
        let incoming = Vector3::new(angle.sin(), 0.0, -angle.cos());
        // The part along the surface stays the same, for a wave of the length `index`.
        let along = Vector3::new(angle.sin() / index, 0.0, 0.0);
        let down = 1.0 - along.length_squared();
        Self {
            incoming,
            reflected: incoming.reflect(UP).unwrap_or(incoming),
            refracted: (down > 0.0).then(|| along - UP * down.sqrt()),
        }
    }
}
```

*Strengths.* In water, the equation for the field gets a factor $n$ at one place. The
charges in the molecules shift with the electric field, and their motion is a current. For
$G = n\mathbf{E} + I\mathbf{B}$, the result is

$$
\left(n\frac{\partial}{\partial t} + \nabla\right)G = 0
$$

which is Maxwell's equation for a slower light. A wave in water satisfies
$\hat{\mathbf{k}}\thinspace G = G$ as before, so its magnetic part is $n$ times as large as its
electric part.

What happens at the surface itself? Chapter 4 has the answer. At a wall with the source $S$
per area, the field jumps by $\mathbf{n}\thinspace S$. The surface of the water carries a charge,
because the molecules in the last layer have no neighbors above them. But it carries no
current. So $S$ is a number, and the jump is a vector perpendicular to the surface. All
other components of $F$ must fit together. The program tries this with all three waves:

```rust
/// The strength of the reflected and of the refracted wave.
///
/// `swing` gives the direction of the electric field for the direction of a ray.
fn at_surface(
    rays: &Rays,
    index: f64,
    swing: fn(Vector3) -> Vector3,
) -> Option<[f64; 2]> {
    let refracted = rays.refracted?;
    let [i, r, t] = [
        wave(rays.incoming, swing(rays.incoming), 1.0),
        wave(rays.reflected, swing(rays.reflected), 1.0),
        wave(refracted, swing(refracted), index),
    ];
    // Of the field `i + x r - y t`, only an electric part along `UP` may remain.
    // Two components are enough to find `x` and `y`: one of `E`, and one of `B`.
    let ([ei, bi], [er, br], [et, bt]) = (split(i), split(r), split(t));
    let electric = [ei, er, et].map(|e| e.x + e.y);
    let magnetic = [bi, br, bt].map(|b| b.x + b.y);
    let [[a, b, c], [d, e, f]] = [electric, magnetic];
    let determinant = b * -f + c * e;
    let x = (a * f - c * d) / determinant;
    let y = (a * e - b * d) / determinant;
    // The check with all components.
    let jump = i + r * x + t * -y;
    let charge = jump * Field::from(UP);
    let rest = charge + Field::from(-charge.scalar());
    assert!(rest.norm_squared() < 1e-20, "{rest}");
    Some([x, y])
}
```

Two components are enough to calculate the strengths of the reflected and the refracted
wave. Then the program verifies that the complete jump, multiplied by $\mathbf{n}$, is a
number and nothing else. That is the whole physics of the surface in one test.

## At work: the glare on the water

**Optics.** The result depends on how the light swings. Here is the reflected part of the
energy, for light that swings horizontally, parallel to the water, and for light that swings
in the vertical plane of the ray:

```text
angle   reflected: horizontal   vertical   both
    0°                   2.0%       2.0%    2.0%
   20°                   2.4%       1.7%    2.1%
   40°                   4.3%       0.6%    2.5%
53.12°                   7.8%       0.0%    3.9%
   65°                  15.7%       1.7%    8.7%
   75°                  31.4%      11.1%   21.2%
   85°                  67.4%      49.3%   58.4%
no vertical part at 53.12°
```

![On the left, a ray hits water at Brewster's angle. The reflected and the refracted ray are perpendicular to each other. On the right, the reflected part of the light against the angle from the vertical, for horizontal and for vertical swing.](../images/ch06-surface.svg)

If you look straight down, the water reflects only 2 percent, and you see the fish. At a
flat angle, it becomes a mirror. In between there is a special angle, where light with a
vertical swing is not reflected *at all*. It is called Brewster's angle. The program finds
it where $\tan\alpha = n$. At this angle, the reflected ray would be perpendicular to the
refracted one. The molecules in the water would have to send light in exactly the direction
in which they swing, and that is something a swinging charge cannot do.

This is why sunglasses for drivers and anglers have polarizing filters. Glare from wet roads
and lakes comes in at angles where most of it swings horizontally. A filter that lets only
the vertical swing pass removes nearly all of it. At $65°$, it lowers the 8.7 percent to
half of 1.7 percent, ten times less, while the rest of the world gets darker only by a
factor of two.

In the other direction, from the water into the air, something else happens. These are the
numbers for the horizontal swing:

```text
from the water into the air
    0°     2.0%
   30°     4.6%
   45°    22.7%
 48.5°    77.1%
   49°   everything is reflected
```

Beyond $48.6°$, no direction in the air fits to the wave in the water, and all light is
reflected. In an optical fiber, light bounces along for a hundred kilometers this way. When
you read this on a screen, the text has probably come to you by *total reflection*.

## What is missing

Our waves were infinitely wide. A wave that passes through a narrow slit spreads out behind
it, and two waves that meet can cancel. Diffraction and interference follow from the same
equation, and Chapter 7 will show both in a simulation. Geometric algebra has nothing
special to say about them beyond the equation itself, and a good book on optics has whole
chapters about them.

## Common confusions

**"The arrows of a light wave stick out into space like ropes."** The arrow in the picture
shows the electric field *at one point* of the axis. It has no extent. In a wide wave, there
is such an arrow at every point, and all of them in a wavefront are equal.

**"If $F^2 = 0$, there is no field."** For numbers this would follow, for multivectors it
does not. The size of the field is in $F\widetilde{F}$, and this is not zero.

**"Unpolarized light swings in all directions at once."** At each moment, the arrow has one
direction. But the direction changes at random, many times in a billionth of a second.
"Unpolarized" is a statement about averages.

**"The unit imaginary in optics is a mathematical trick, and in geometric algebra it is the
volume."** For a wave, the volume $I$ acts like the area $I\hat{\mathbf{k}}$, and this area
is the plane in which the arrow turns. That is the meaning. In a formula for an electric
circuit, the imaginary unit describes the delay between voltage and current, and nothing
turns in space.

## Summary

- A wave in the direction $\hat{\mathbf{k}}$ satisfies $\hat{\mathbf{k}}F = F$, and so
  $F_0 = (1 + \hat{\mathbf{k}})\mathbf{E}_0$. Its magnetic area is spanned by
  $\hat{\mathbf{k}}$ and $\mathbf{E}$.
- $F^2 = 0$ for light, and the energy density $\mathbf{E}^2$ travels with the speed 1.
- A factor $e^{I\varphi}$ turns the field in the wavefront. Two circular waves with opposite
  sense make all polarizations.
- A crystal with a delay of a quarter swing turns linear into circular light and back.
- The reflected ray has the direction $-\mathbf{n}\mathbf{k}\mathbf{n}$. The part of
  $\mathbf{k}$ along the surface never changes, and that is the law of refraction.
- At the surface of a transparent material, $F$ jumps only by a vector along $\mathbf{n}$.
  This determines how much light is reflected.
- At Brewster's angle, $\tan\alpha = n$, reflected light swings only parallel to the
  surface.

## Exercises

1. Two waves with the same frequency run in opposite directions, along $\mathbf{e}_3$ and
   $-\mathbf{e}_3$, with the same $\mathbf{E}_0$. What is $F$? Where is $\mathbf{E}$ always
   zero, and where is $\mathbf{B}$? *Hint:* add
   $(1 + \mathbf{e}_3)\cos(\omega t - \omega z)$ and
   $(1 - \mathbf{e}_3)\cos(\omega t + \omega z)$. This is the wave in a microwave oven, and
   the reason for the turntable.
2. Show that $\frac12(1 + \hat{\mathbf{k}})$ is equal to its own square. What does
   multiplication by it do with an arbitrary field $F_0$? *Hint:* an operation that changes
   nothing when it is repeated is a projection.
3. Put a third filter at $45°$ between a horizontal and a vertical one. How much light
   passes through all three, and how much without the one in the middle? *Hint:* use
   `tilted` and `polarizer`, or calculate with cosines. Think about what the filter in the
   middle does to the light.
4. Derive from `at_surface` that the reflected part at normal incidence is
   $((n-1)/(n+1))^2$. How much light is lost at the front and the back of a window with
   $n = 1.5$? *Hint:* for $\alpha = 0$, the two equations are $1 + x = y$ and $1 - x = ny$.
5. A coating with a refractive index between those of air and glass reduces the reflection
   of a lens. Calculate the best index for a layer in which the light makes a quarter of a
   swing. *Hint:* the reflections from the front and the back of the layer must have the
   same strength and opposite signs. For the strengths, use Exercise 4 twice.
