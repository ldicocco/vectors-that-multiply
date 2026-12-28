# Capstone: A Mechanics Laboratory

A long, thin satellite in a low orbit does not tumble at random. The end that is closer to
the Earth is pulled a little more strongly than the other one, and this tiny difference
tries to turn the satellite until it points at the ground. Engineers have used the effect
since the 1960s. A satellite with a long boom keeps one side toward the Earth, without fuel
and without electronics, if it is released gently enough. Released less gently, it tumbles,
and the tumbling can be chaotic.

This makes a good final project. It has a moving frame, a torque, a potential, a conserved
quantity that is not the energy, and a question that a customer might ask: how gently is
gently enough? We build it three times, once in the style of each part of this volume, and
then let the three versions compete.

The competition matters more than the satellite. This volume has made claims about methods,
and a claim about methods should be tested on a problem that was not chosen to make one of
them look good, with rules that are fixed before the race.

**In this chapter you will learn:**

- how gravity turns an extended body, in one line with two bivectors;
- why a satellite in orbit does not conserve its energy, and what it conserves instead;
- how to answer the customer with a proof instead of a simulation;
- how the same system looks to Newton, to Lagrange and to Hamilton, behind one interface;
- how to compare programs fairly, and how the result depends on what you count.

## The model

Every model begins with things to leave out. The satellite is rigid. It is small compared
with its distance from the center of the Earth, ten meters against seven thousand
kilometers. The Earth is a sphere, the air is neglected, and the orbit is a circle in the
plane $B = \mathbf{e}_{12}$.

One omission deserves a second look. Gravity turns the satellite, so the satellite must act
back on its orbit. When it swings, its center of mass must move a little to keep the total
energy and the total angular momentum constant. How much? The energy of turning is of the
order $m\ell^2 n^2$, where $\ell$ is the size of the satellite and $n$ the rate of the
orbit. The energy of the orbit is of the order $m r^2 n^2$. The ratio is $(\ell/r)^2$, about
two parts in a million million. We leave the reaction out and treat the orbit as given. The
price is that the energy of the satellite alone is no longer conserved. We will come back to
that.

So the state consists of an attitude $R$, an angular momentum, and the time, which says
where on the circle the satellite is. For the circle, Newton's law gives $n^2 = k/r^3$,
where $k$ is the constant of the Earth's gravity.

## The torque of a gradient

Let $\mathbf{X} = r\,\hat{\mathbf{x}}$ be the center of mass, with the unit vector
$\hat{\mathbf{x}}$ along the vertical, and $\mathbf{y}$ the place of a mass point $m$
relative to it. Gravity pulls this point with

$$
\mathbf{F} = -\frac{k\,m}{\lvert\mathbf{X}+\mathbf{y}\rvert^3}\,(\mathbf{X}+\mathbf{y}) \approx -\frac{k\,m}{r^3}\left(1 - 3\,\frac{\hat{\mathbf{x}}\cdot\mathbf{y}}{r}\right)(\mathbf{X}+\mathbf{y})
$$

to first order in the small ratio $\lvert\mathbf{y}\rvert/r$. For the torque, take
$\mathbf{y}\wedge\mathbf{F}$ and add up over all points. The part
$\mathbf{y}\wedge\mathbf{y}$ vanishes. The part with the 1 contains $\sum m\,\mathbf{y}$,
which is zero, because $\mathbf{y}$ is measured from the center of mass. What remains is

$$
N = 3n^2 \sum m\,(\hat{\mathbf{x}}\cdot\mathbf{y})\;\mathbf{y}\wedge\hat{\mathbf{x}}
$$

Only points that lie both *above or below* and *to the side* of the center contribute. A
body that is symmetric about the vertical feels nothing.

This sum looks like an inertia, but not quite like the one of Chapter 7. There we found
$\mathcal{I}(\Omega) = \sum m\,\mathbf{y}\wedge(\mathbf{y}\rfloor\Omega)$, a map from planes
to planes. The vertical is a vector. Textbooks now introduce a second map, for vectors. We
can avoid it with an old habit of this course: describe a direction by the plane across it.
Let

$$
H = I\,\hat{\mathbf{x}}
$$

be the *horizon*, the horizontal plane through the satellite. Put it into the inertia, and
take the commutator product of the result with $H$. A commutator with a bivector follows the
product rule, and acts on a vector as $\mathbf{y}\times H = \mathbf{y}\rfloor H$. So

$$
\big(\mathbf{y}\wedge(\mathbf{y}\rfloor H)\big)\times H = (\mathbf{y}\rfloor H)\wedge(\mathbf{y}\rfloor H) + \mathbf{y}\wedge\big((\mathbf{y}\rfloor H)\rfloor H\big)
$$

The first term is zero. In the second, two contractions with a unit plane turn a vector
twice by a quarter turn in the plane and remove the part across it. The result is
$-\mathbf{y}_H$, minus the horizontal part of $\mathbf{y}$. Since
$\mathbf{y} = (\hat{\mathbf{x}}\cdot\mathbf{y})\,\hat{\mathbf{x}} + \mathbf{y}_H$, the term
is $(\hat{\mathbf{x}}\cdot\mathbf{y})\;\mathbf{y}_H\wedge\hat{\mathbf{x}}$, and that is the
summand of the torque. Therefore

$$
N = 3n^2\;\mathcal{I}(H)\times H
$$

The torque vanishes exactly when $\mathcal{I}(H)$ is a multiple of $H$, that is, when the
horizon is a principal plane of the body.

Now put it into the equation of motion of Chapter 7, seen from the body:

$$
\dot M = \Omega\times\mathcal{I}(\Omega) - 3n^2\;H\times\mathcal{I}(H)
$$

The same expression stands there twice, once for the plane in which the body turns and once
for the plane of the horizon. The first term belongs to centrifugal effects: a turning body
tends to spread out *into* the plane of its rotation. The second has the opposite sign and
does the opposite. Gravity tends to pull the mass *out of* the horizontal plane, toward the
vertical. The tides are the same effect in water: the sea is high on the side of the Moon
and on the far side, and low all around in between.

The potential energy fits the pattern. Expand $-km/\lvert\mathbf{X}+\mathbf{y}\rvert$ to
second order and drop everything that does not depend on the attitude. With
$H\cdot\mathcal{I}(H) = \sum m\,\lvert\mathbf{y}_H\rvert^2$, the positive product of
bivectors from Chapter 7, the rest is

$$
V = 3n^2\cdot\tfrac12\,H\cdot\mathcal{I}(H)
$$

This is three times the kinetic energy that the body would have if it turned in the plane of
the horizon at the rate of the orbit. The library needs no new formula at all, only
`Inertia::momentum` and `Inertia::energy`, applied to the horizon:

```rust
{{#include ../../../bladeworks/src/satellite.rs:satellite}}
```

An approximation should be compared with the thing it approximates. A test of the module
places forty random mass points within about a meter of their center, 7000 kilometers from
the center of the Earth, adds up all torques one by one, and compares. The formula is right
to better than one part in a million, as expected for such a small ratio of the sizes. A
second test turns the satellite by small angles and checks that the torque is the slope of
the potential.

## A budget instead of an energy

The horizon turns with the orbit, so $V$ depends on the time, and the energy
$\frac12\,M\cdot\Omega + V$ is not constant. The orbit can feed energy into the satellite
and take it out again. Is anything conserved?

Ask for a symmetry, as in Chapter 12. Shifting the motion in time is not one, because the
vertical has moved on. Turning the satellite in the plane of the orbit is not one either.
But *both together* are a symmetry: wait for a time $\delta$, and turn the satellite by the
angle $n\delta$ along with the vertical. Then everything looks the same as before. A shift
in time belongs to the energy, a rotation in $B$ to the part of the angular momentum $L$ in
this plane, and the combination belongs to

$$
K = \tfrac12\,M\cdot\Omega + V - n\,L\cdot B
$$

We call it the *budget* of the satellite, for a reason that will be clear in a moment. (In
celestial mechanics, a constant of this kind is called a Jacobi integral.)

```rust
{{#include ../../../bladeworks/src/satellite.rs:conserved}}
```

The budget answers the customer. Write $\Omega = nB + \Omega'$, where $\Omega'$ is the rate
that a passenger notices who takes the vertical as fixed. Both $L\cdot B$ and
$\frac12 M\cdot\Omega$ are easy to expand, and the mixed terms cancel:

$$
K = \tfrac12\,\Omega'\cdot\mathcal{I}(\Omega') + \tfrac32\,n^2\,H\cdot\mathcal{I}(H) - \tfrac12\,n^2\,B\cdot\mathcal{I}(B)
$$

The first term is a kinetic energy and never negative. The other two depend only on the
attitude. They are a landscape, and the satellite can never climb higher in it than its
budget allows.

The lowest point has the horizon in the plane of the *smallest* moment and the orbit in the
plane of the *largest*. For our satellite, with moments 0.2, 1.0 and 1.1 in the planes
$\mathbf{e}_{23}$, $\mathbf{e}_{31}$ and $\mathbf{e}_{12}$ and the long axis $\mathbf{e}_1$,
this means that the long axis points at the Earth. The Moon has this attitude too, and that
keeps the same side of it turned toward us.

To tumble, the long axis must pass through the horizontal plane at some moment. Then $H$
contains $\mathbf{e}_1$, so that $H\cdot\mathcal{I}(H)$ is at least 1.0, the smaller of the
two large moments. And $B\cdot\mathcal{I}(B)$ is at most 1.1. So a satellite that tumbles
has at least the budget

$$
K_{\text{min}} = \tfrac32\,n^2\,I_{31} - \tfrac12\,n^2\,I_{12} = 0.95\,n^2
$$

and one that is released with less *cannot* tumble, not in ten orbits and not in ten
thousand years. No simulation could tell us that.

## One laboratory, three versions

A comparison is fair if the competitors play by the same rules. In a program, rules are a
trait:

```rust
{{#include ../../code/examples/ch20_compare.rs:version}}
```

A version may store whatever it likes. It must be able to take a step, and to say where it
is in terms that all versions share. Everything else, the experiments, the budget, the
table, is written once and does not know which version it is looking at. The constant says
what a step costs. We will have to talk about it.

The model is separate as well. All versions use the same moments and the same formula for
the torque or the potential. If two of them disagree, the reason is the method.

### Newton

Newton's version asks for the present torque and the present rates of change:

```rust
{{#include ../../code/examples/ch20_compare.rs:newton}}
```

There is one decision in it that looks like a matter of taste. The angular momentum can be
written down as seen from space, where only the torque changes it, or as seen from the body,
where the term $\Omega\times M$ is added. The physics is the same. The first form is shorter
and seems more natural. We keep both and let the table decide.

The rates go to `rk4_step` from Chapter 3, the standard method for equations of any kind. It
adds and scales states, so the rotor is stored as a general even multivector and brought
back to length 1 after every step. The two trait implementations that `rk4_step` needs,
`Add` and `Mul<f64>`, are not shown. They are the least interesting lines of the program,
and there are almost thirty of them.

### Lagrange

Lagrange's version needs coordinates, and no torque. To make it a real alternative and not a
variation of the first version, we take the coordinates that an engineer would take: three
angles relative to the vertical. *Pitch* turns the satellite in the plane of the orbit, *tilt*
turns it out of this plane, and *spin* turns it about its long axis.

```rust
{{#include ../../code/examples/ch20_compare.rs:angles}}
```

The attitude is a product of three rotors, and that is all the geometry we write down. Its
rate of change comes from dual numbers (Volume 1, Chapter 20), whose slope follows the
product rule through all three factors. In a textbook, the formulas for the rate in terms of
the three angles and their rates fill half a page of sines and cosines. Here they do not
appear.

Then the Lagrangian is the kinetic energy minus the potential:

```rust
{{#include ../../code/examples/ch20_compare.rs:lagrangian}}
```

The last line is the whole physics of the satellite: the energy of the rate, minus three
times the energy of the horizon. The function `lagrange::accelerations` from Chapter 9 does
the rest, and `rk4_step` moves the angles.

The Lagrangian does not contain the time, because the angles are measured from the vertical.
By Chapter 12, the quantity $\sum p_i\,v_i - L$ is then conserved. It is not the energy of
the satellite. The program prints it next to the budget:

```text
{{#include ../../code/output/ch20_compare.txt:1:2}}
```

They are the same number. We needed an idea to find the budget. Lagrange's method found it
by itself.

### Hamilton

Hamilton's version splits the energy into parts that can be solved exactly, as in Chapter 18.
Under the kinetic energy alone, the satellite turns freely, and `free_step` does this with
five rotations. Under the potential alone, the attitude stays where it is and the momentum
receives a kick:

```rust
{{#include ../../../bladeworks/src/satellite.rs:step}}
```

The time has become a part of the state that moves on during the free rotation and stands
still during the kick. That is all the care that a potential with a moving horizon needs.
And since this is a symmetric step of second order, the pattern of Chapter 17 turns it into
one of fourth order:

```rust
{{#include ../../code/examples/ch20_compare.rs:hamilton}}
```

## The results

Now the race. Each version gets 240 evaluations of the torque per orbit, or of the
accelerations in Lagrange's case. For the Runge–Kutta methods this means 60 steps per orbit,
for the simple splitting 240, and for the fourth-order one 80. The first two columns show
the error of the attitude after three orbits, compared with a run at very small steps, for
240 and for 480 evaluations. The third shows the largest drift of the budget during ten
orbits.

```text
{{#include ../../code/output/ch20_compare.txt:1:10}}
```

All versions approach the same motion. With twice the work, the error of the fourth-order
methods becomes about sixteen times smaller, and that of the simple splitting four times, as
it should be. The best and the worst differ by a factor of fifty. But look at who is where.
The first two lines are the same physics, the same style and the same integrator, and they
differ by a factor of eight, only because the momentum is written down in another frame.
Lagrange's version uses the same integrator again and is better still. *Which variables you
choose* matters more here than whose name is on the method.

The second experiment is less friendly. The satellite is released with a fast tilt, more
than twice the rate of the orbit. It tumbles, and its long axis comes close to the direction
perpendicular to the orbit, which is the pole of our angles:

```text
{{#include ../../code/output/ch20_compare.txt:12:23}}
```

Lagrange's version loses its lead and later its life. At a tilt of 90°, pitch and spin turn
in the same plane, and no combination of the three rates describes a turn in the third. In
the eighth orbit the satellite comes within two degrees of this pole. The rates become very
large, the steps are too coarse for them, and before the twentieth orbit the numbers are no
longer finite. Nothing special happens to the satellite there. Only the coordinates fail.
The versions with rotors do not notice.

The third experiment is about long runs. The satellite is released almost at rest, close to
the vertical, and we watch the budget for 1, 10 and 100 orbits, always with 240 evaluations
per orbit:

```text
{{#include ../../code/output/ch20_compare.txt:25:31}}
```

For all three versions with Runge–Kutta, the drift is about ten times larger after ten times
as many orbits. For the two splittings it stays the same. This is what Chapter 17 promised.
It does not depend on the variables but on the structure of the step.

## What did we count?

The table counts evaluations of the torque. That is the usual measure, and for a solar
system it is the right one: computing the forces between all pairs of planets takes most of
the time. Is it right here?

The torque of the satellite is a handful of multiplications. Hamilton's step contains two
half steps of free rotation, with five turns each, and every turn needs a sine and a cosine.
So we measured the time as well. On our computer, in optimized programs, one evaluation
together with everything around it takes about 0.04 microseconds in Newton's version, 0.3 in
Hamilton's and 6 in Lagrange's. The last number is the price of the comfort: to find three
accelerations, the program calculates the Lagrangian many times over, with numbers that
carry derivatives of derivatives.

For the time that Hamilton's version needs, Newton's can take seven times as many steps.
Then the comparison looks like this:

```text
{{#include ../../code/output/ch20_compare.txt:33:36}}
```

Even after ten thousand orbits, almost two years of flight, the standard method is still
ahead. Its drift grows and that of the splitting does not, so the lines must cross. But for
this quiet motion they cross only beyond the end of the table.

This does not contradict Chapter 17. Both statements are correct: the splitting step has the
better long-term behavior, and for this problem you may never live long enough to need it.
If somebody shows you a table in which a method wins, ask what was counted. We could have
ended this chapter with the previous section.

## The log

Speed and accuracy can be measured. The effort of writing and the risk of mistakes cannot,
but one can keep an honest log. Here is ours.

- **The torque.** Our first version had a separate linear map for vectors, the *spread* of
  the mass, with its own formula and its own test. It worked. Only when we wrote the text
  did we see that the horizon makes it superfluous. Geometric algebra did not prevent the
  detour, but it made the shortcut easy to see: two terms of one equation had the same
  shape.
- **The frame of the momentum.** The version with the momentum in space was written first,
  and its error puzzled us. We were sure that the reason was the rotation of the orbit, and
  that measuring the attitude from the vertical would help. We tried it. It did not help at
  all. Storing the momentum in the body did. A guess about numerical errors is worth as much
  as the experiment that follows it.
- **A sign.** The general multivectors of the library store the blade $\mathbf{e}_{13}$, and
  `Bivector3` stores $\mathbf{e}_{31}$. Lagrange's version uses the general type because it
  must work with dual numbers, so one minus sign is needed when the results are translated.
  The comparison of the budgets was the test for it.
- **A second computer.** At first we measured the long runs with the release of the first
  experiment. On another computer, the program printed other digits. Its sine and cosine
  differ from ours in the sixteenth digit, and that was enough, because the motion after
  that release is chaotic in the sense of Chapter 19. A change of the start by $10^{-15}$
  had the same effect. The quiet release of the third experiment is regular, and its digits
  are the same everywhere. A number that depends on the last digit of the sine does not
  belong in a table.
- **The size.** Without the shared parts, Hamilton's version has about 45 lines, and that
  includes the step that is now in the library. Newton's and Lagrange's have about twice as
  many. Newton's needs addition and scaling for its state, Lagrange's a translation from
  angles to the shared terms.

If you need one number for one afternoon, write Lagrange's version: no torque, no idea
needed, and the energy comes for free. If the satellite can turn in all directions, take a
version with rotors. The one we kept in the library is Hamilton's. It is the shortest, and
its errors do not grow.

## At work: how gently is gently enough?

Back to the customer. The satellite is to fly 700 km above the ground. How fast may it turn
when it is released?

```text
{{#include ../../code/output/ch20_laboratory.txt:1:3}}
```

To keep pointing at the Earth, the satellite must make one turn per orbit, 3.65 degrees per
minute. This is the state of rest. If it is released with the long axis exactly vertical and
an additional pitch in the plane of the orbit, the budget is large enough for tumbling from 5.39
degrees per minute on. That is the speed of a clock's minute hand, or a little less.
"Gently" is meant seriously.

The figure shows two releases, one on each side of this limit, which is 1.48 times the rate
of the orbit:

![A satellite drawn as a line at 24 places on its orbit; on the left it swings about the vertical, and on the right it turns over.](../images/ch20-satellite.svg)

On the left, the dot marks the outer end of the satellite, and it stays outside. On the
right, the inner and the outer end have changed places on the left side of the orbit.

If the release also has a tilt out of the plane, the motion is no longer that of a pendulum,
and we have to try. The program releases the satellite with 325 different combinations and
follows each for ten orbits:

```rust
{{#include ../../code/examples/ch20_laboratory.rs:map}}
```

The unit of the rates is the rate of the orbit. A dot means that the budget is below the
threshold, so that nothing needs to be calculated. The other marks are the result of a
simulation: `#` has tumbled, and `o` has not tumbled yet.

```text
{{#include ../../code/output/ch20_laboratory.txt:5:19}}
```

Only a few cases are open. The budget would allow them to tumble, but they have not found
the way within ten orbits. Do some of them stay safe forever? We let all of them run for
longer:

```text
{{#include ../../code/output/ch20_laboratory.txt:20:21}}
```

Every single one above the threshold tumbles sooner or later, some of them only after a
hundred orbits. Which orbit it will be depends on the tiniest details of the calculation, as
in Chapter 19. *Whether* it will happen depends, for all 325 starts, on one conserved
number. The chaotic motion tries everything that its budget permits.

So the answer for the customer is the budget, and not the map. And one thing should be
added: "settle" is the wrong word. Without friction, a satellite that swings will swing
forever. Real satellites of this kind carry a damper, for example a weight in a viscous
liquid. Exercise 3 adds one.

In the 3D viewer, you can release the satellite yourself: `cargo run --example tumble`.

## Common confusions

**"In orbit everything is weightless, so gravity cannot turn anything."** Gravity acts on
the satellite at almost full strength. What is missing is the *difference* between the
satellite and things that fall along with it. For a point, this difference is exactly zero.
For an extended body it is not, and what is left is what turns it.

**"The heavier end is pulled down."** Both ends may have the same mass. A dumbbell with two
equal weights is turned toward the vertical just as well. That is why it has two stable
attitudes, one the reverse of the other, and why the torque belongs to a plane and not to an
arrow.

**"The version with the conserved budget is the most accurate one."** A small drift says
that the calculated motion lies close to the right surface in phase space. It may still be
at the wrong place on that surface. In the second table, the simple splitting has half the
drift of Newton's version in the body, and seven times its error.

**"All three versions gave the same result, so the model is right."** They share the model.
If we had made a mistake in the potential, all three would agree on the wrong satellite.
Only the test with forty mass points, which knows nothing of the formula, checks the model,
and only a real satellite could check the assumptions behind it.

## Summary

- The torque of gravity on a small body in a circular orbit is
  $N = 3n^2\,\mathcal{I}(H)\times H$, and its potential is
  $V = 3n^2\cdot\frac12 H\cdot\mathcal{I}(H)$, where $H$ is the horizontal plane.
- In an orbit, the energy of turning is not conserved. Energy minus $n$ times the angular
  momentum in the plane of the orbit is.
- This conserved budget gives a strict guarantee against tumbling. In our experiment, every
  start without the guarantee tumbled in the end.
- Behind one trait, versions after Newton, Lagrange and Hamilton can be compared by the same
  code. They differ less by their names than by their variables and their steps.
- Angles fail at their poles. Runge–Kutta methods drift in proportion to the time,
  splittings do not.
- Counted in torques, the splitting wins. Counted in time, the standard method wins for the
  quiet release over ten thousand orbits. Always ask what was counted.

## Exercises

1. A flat square plate has the moments 1, 1 and 2, the last one for turning in its own
   plane. Which attitude in the orbit has the smallest budget? How large is the budget for
   tumbling?
   *Hint:* the horizon wants the smallest moment, the orbit the largest.

2. Let the satellite move in the plane of the orbit only, with the angle $\theta$ between
   its long axis and the vertical. Derive the equation of motion for $\theta$, and the time
   for a small swing. How many minutes is it for the orbit of 700 km?
   *Hint:* the horizon seen from the body is
   $\cos\theta\,\mathbf{e}_{23} - \sin\theta\,\mathbf{e}_{31}$, and $L\cdot B$ is
   $I_{12}(\dot\theta + n)$. The answer is about 67 minutes.

3. Add a damper: a torque $-c\,\Omega'$, where $\Omega' = \Omega - nB$ is the rate that a
   passenger notices. Show that the budget can then only decrease. Which starts end up
   pointing at the Earth, and does the end that points down always stay the same?
   *Hint:* the torque does the work $-c\,\Omega'\cdot\Omega'$ per time in the frame of the
   vertical. In the program, it is a second kick.

4. Replace the circle by an ellipse with the eccentricity 0.1, with `orbit::Orbit` for the
   position. Which conserved quantity is lost? Find a release that is safe on the circle and
   tumbles on the ellipse.
   *Hint:* the factor $n^2$ becomes $k/r^3$ with a changing $r$. Saturn's moon Hyperion is a
   natural example: it is far from round, its orbit is elliptic, and Wisdom, Peale and
   Mignard predicted in 1984 that it tumbles chaotically.

5. Write a fifth version that stores the momentum in the body and takes its steps with
   `midpoint_step`. Predict its line in the table before you run it.
   *Hint:* second order, two evaluations per step, no special structure.

6. The accelerations of Lagrange's version become very large near the pole. Print the
   largest one per orbit next to the tilt. Then give the version a second set of angles,
   with the pole in another place, and switch between the two. How many lines does the
   repair need, compared with a rotor?
   *Hint:* the attitude as a rotor is the common language for the change of coordinates.
   `Lagrange::satellite` gives you one direction of the translation, and you need the other
   one.
