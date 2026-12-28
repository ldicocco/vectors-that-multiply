# Motion and Turning Frames

In 1851 Léon Foucault hung a heavy ball from the dome of the Panthéon in Paris, on a wire 67
meters long, and set it swinging. In the course of the day its plane of swing turned slowly
clockwise, although nothing pushed the ball sideways. The explanation is that nothing pushed
it at all: the floor turned.

We live in a turning laboratory. So does a satellite, and so does everything that is mounted
on a wheel. Measurements made in such a place have to be translated into a frame that does
not turn, because Newton's laws hold there. The translation is a rotor that depends on time.
All the strange forces of turning frames are what is left when this rotor is differentiated
twice.

**In this chapter you will learn:**

- how to differentiate a rotor, and why its rate of turning is a bivector;
- the difference between the rate seen from space and the rate seen from the body;
- where centrifugal and Coriolis forces come from, with their signs;
- how to compute Foucault's pendulum and the drift of a falling ball;
- how a phone turns the readings of its gyroscope into an attitude.

## The derivative of a rotor

A body turns, and at the time $t$ its attitude is the rotor $R(t)$. How does one describe
the *change* of a rotor? We cannot expect that $\dot R$ is a rotor. The difference between
two rotors is as little a rotor as the difference between two points of a circle is a point
of the circle.

But the condition $R\widetilde{R} = 1$ holds at every moment, so its derivative is zero:

$$
\dot R\,\widetilde{R} + R\,\dot{\widetilde{R}} = 0
$$

The second term is the reverse of the first. So $\dot R\widetilde{R}$ is an even element
that changes its sign under reversion. Numbers do not change under reversion, and bivectors
do. Therefore $\dot R\widetilde{R}$ has no number in it: it is a **bivector**. We call it
$-\frac12\Omega$, and multiply with $R$ from the right:

$$
\dot R = -\frac12\,\Omega\,R
$$

The factor $-\frac12$ is a convention, and it is the one that makes $\Omega$ easy to read.
If $\Omega$ is constant, the solution is

$$
R(t) = e^{-\Omega t/2}\,R_0
$$

which you can check by differentiating it. By Volume 1, Chapter 8, this is a rotation in the
plane of $\Omega$, by the angle $|\Omega|\,t$. So $\Omega$ is the **rate of turning**: its
plane is the plane in which the body turns, its direction is the sense of turning, and its
size is the angle per second.

Textbooks use a vector $\vec\omega$ along the axis instead. It is the normal of our plane,
$\Omega = I\vec\omega$. Nothing moves along the axis, and in the plane or in four dimensions
there is no such vector. The bivector exists everywhere.

### The velocity of a point

A point that is fixed in the body at $\mathbf{y}$ is at
$\mathbf{x} = R\,\mathbf{y}\,\widetilde{R}$ in space. Differentiate, with the product rule,
and insert $\dot R = -\frac12\Omega R$ and its reverse
$\dot{\widetilde{R}} = \frac12\widetilde{R}\,\Omega$:

$$
\dot{\mathbf{x}} = -\frac12\,\Omega\,\mathbf{x} + \frac12\,\mathbf{x}\,\Omega = \mathbf{x} \rfloor \Omega
$$

Half of the difference between $\mathbf{x}\Omega$ and $\Omega\mathbf{x}$ is the contraction
(Volume 1, Chapter 13). It takes the part of $\mathbf{x}$ in the plane of $\Omega$, turns it
by a right angle in the sense of $\Omega$, and multiplies it by the size. The part
perpendicular to the plane drops out, as it should: a point on the axis does not move.

## Seen from space, seen from the body

A gyroscope is a sensor that measures the rate of turning. The one in your phone is soldered
to its circuit board, so it knows nothing of the directions north and up. It gives the rate
in the directions *of the phone*. This is a different bivector, and the two are related by
the attitude:

$$
\Omega = R\,\Omega_B\,\widetilde{R}
$$

Insert this into the equation for the rotor. The factor $\widetilde{R}R = 1$ disappears, and
$\Omega_B$ ends up on the other side:

$$
\dot R = -\frac12\,\Omega\,R = -\frac12\,R\,\Omega_B
$$

> [!IMPORTANT]
> The rate seen from space stands on the **left** of $R$, the rate seen from the body on the **right**.
> This is worth memorizing. With rotors that act as $R\,\mathbf{x}\,\widetilde{R}$, there is
> no version with the sides exchanged. Books and libraries with other conventions differ
> (Volume 1, Appendix C).

Compare it with the composition of rotors. In $R_2R_1$ the left factor is applied last, to
the body as it stands in space. The right factor is applied first, before the body is
brought into its attitude, and so it is described in the body's own directions. A small
extra turn follows the same rule.

What about $\dot{\mathbf{x}} = \mathbf{x} \rfloor \Omega$? If you turn all three quantities
into the frame of the body, the formula remains as it is, with $\Omega_B$ in place of
$\Omega$ and with the velocity expressed in the directions of the body.

## The forces of a turning frame

Now let the point move in the turning frame, too. Somebody on a merry-go-round describes it
by $\mathbf{y}(t)$, and in space it is at $\mathbf{x} = R\,\mathbf{y}\,\widetilde{R}$. The
first derivative has three terms, one for each factor:

$$
\dot{\mathbf{x}} = R\left(\dot{\mathbf{y}} + \mathbf{y} \rfloor \Omega_B\right)\widetilde{R}
$$

The velocity in space is the velocity seen in the frame, plus the velocity of the place in
the frame where the point is. All of it is wrapped into the same two rotors.

This gives us a rule. *To differentiate something wrapped in rotors, differentiate the
inside, and add the contraction of the inside with* $\Omega_B$. We apply it a second time,
to the parenthesis:

$$
\ddot{\mathbf{x}} = R\left(\ddot{\mathbf{y}} + \dot{\mathbf{y}} \rfloor \Omega_B + \mathbf{y} \rfloor \dot\Omega_B + (\dot{\mathbf{y}} + \mathbf{y} \rfloor \Omega_B) \rfloor \Omega_B\right)\widetilde{R}
$$

The term $\dot{\mathbf{y}} \rfloor \Omega_B$ appears twice. Newton's law says
$m\ddot{\mathbf{x}} = \mathbf{F}$ in space. Turn the force into the frame,
$\mathbf{F}_B = \widetilde{R}\,\mathbf{F}R$, and solve for the acceleration that is observed
there:

$$
m\ddot{\mathbf{y}} = \mathbf{F}_B - 2m\,\dot{\mathbf{y}} \rfloor \Omega_B - m\,(\mathbf{y} \rfloor \Omega_B) \rfloor \Omega_B - m\,\mathbf{y} \rfloor \dot\Omega_B
$$

Seen from the frame, there are three forces that nobody exerts:

- the **Coriolis force** $-2m\,\dot{\mathbf{y}} \rfloor \Omega_B$ acts only on things that
  move in the frame, and always at a right angle to their motion;
- the **centrifugal force** $-m\,(\mathbf{y} \rfloor \Omega_B) \rfloor \Omega_B$ points away
  from the axis;
- the **Euler force** $-m\,\mathbf{y} \rfloor \dot\Omega_B$ appears when the rate changes.
  It presses you backward when the merry-go-round starts.

Always check a sign with the simplest example. Take $\mathbf{y} = \mathbf{e}_1$ and
$\Omega_B = \omega\,\mathbf{e}_{12}$. Then
$\mathbf{y} \rfloor \Omega_B = \omega\,\mathbf{e}_2$, and a second contraction gives
$\omega\,\mathbf{e}_2 \rfloor \omega\,\mathbf{e}_{12} = -\omega^2\mathbf{e}_1$. With the
minus sign in front, the centrifugal force is $+m\omega^2\mathbf{e}_1$: outward.

The usual formula with cross products, $-2m\,\vec\omega \times \vec v$ and so on, has the
same number of terms, and its derivation is as long as ours. What has changed is that no
right-hand rule is needed, and that the rotors stay outside from the first line to the last.

### A test on a turntable

Are the forces real? That depends on the word. They can be felt, and they are needed to
describe the motion in the turning frame. But they come from the description, and there is a
direct test of this. Let a puck slide over a turning table without friction. Seen from the
room, no force acts on it, and it moves in a straight line at constant speed. Seen from the
table, the two forces must produce the *same* motion, turned back by the attitude of the
table:

```rust
{{#include ../../code/examples/ch02_turntable.rs:forces}}
```

```rust
{{#include ../../code/examples/ch02_turntable.rs:compare}}
```

Note the velocity at the start. Seen from the table, the puck moves even if it rests in the
room. We have solved the first formula of this section for $\dot{\mathbf{y}}$.

```text
{{#include ../../code/output/ch02_turntable.txt}}
```

The left column comes from the forces, the right one from the straight line and a rotor.
They are equal. The path on the table makes a loop:

![A puck that slides straight across a turning table draws a loop on it; the numbers count the seconds.](../images/ch02-turntable.svg)

## At work: two proofs that the Earth turns

The Earth turns once in 23 hours, 56 minutes and 4 seconds with respect to the stars. This
is slow, and the centrifugal force is not noticed, because it is always there: what we call
"down", the direction of a plumb line, already contains it. What remains is the Coriolis
force.

At a place on the Earth we use the directions east, north and up. At the latitude $\lambda$,
the axis of the Earth is tilted toward the north by the angle $\lambda$ above the horizon.
The rate of turning is the plane perpendicular to it:

```rust
{{#include ../../code/examples/ch02_foucault.rs:earth}}
```

### Foucault's pendulum

The ball swings almost horizontally. Its rope pulls it back to the middle with the
acceleration $-\frac{g}{l}\,\mathbf{x}$, and also takes care of every vertical force. The
horizontal part of the Coriolis force remains:

```rust
{{#include ../../code/examples/ch02_foucault.rs:pendulum}}
```

Only the horizontal part of the Earth's turning, the component along $\mathbf{e}_{12}$, can
turn a horizontal velocity into another horizontal velocity. This component is
$\omega\sin\lambda$. If the floor turns in its own plane at this rate, the plane of swing
turns against the floor at the opposite one:

```text
{{#include ../../code/output/ch02_foucault.txt:1:6}}
```

At the pole the pendulum keeps its plane in space, and the Earth turns under it, 15 degrees
per hour. In Paris it is 11 degrees, and a full turn takes almost 32 hours. On the equator
nothing happens, since the floor there does not turn in its own plane but tips over. In the
southern hemisphere (the last line is Cape Town) the plane turns the other way.

> [!TIP]
> The bivector shows at a glance what the arrow hides. The question is always: how much of
> the Earth's turning takes place *in the plane of the floor*? It is the component of
> $\Omega$ in that plane, and at the latitude $\lambda$ its share is $\sin\lambda$.

### A ball that falls to the east

Drop a ball from a tower. During the fall, the Coriolis force pushes it sideways. The
velocity points down, and Newton already remarked that the ball must land to the *east* of
the plumb line. That is the direction in which the Earth turns: the top of the tower moves
faster than its foot, and the ball takes the extra speed along.

```rust
{{#include ../../code/examples/ch02_foucault.rs:tower}}
```

```text
{{#include ../../code/output/ch02_foucault.txt:8:10}}
```

The numbers are those of the drop tower in Bremen, where experiments fall freely for 110
meters in a tube without air. The shift is 1.5 cm. The formula in the program is
$\frac13\,\omega g t^3\cos\lambda$, and you can derive it in an exercise.

## At work: the gyroscope in your phone

**Computer science.** A phone contains a chip that measures its rate of turning a few
hundred times per second. From these readings the phone computes its attitude. The equation
is $\dot R = -\frac12 R\,\Omega_B$, and if $\Omega_B$ is nearly constant during a short time
$h$, the solution is a product:

$$
R(t + h) = R(t)\,e^{-\Omega_B h/2}
$$

One sample, one rotor, one multiplication. The order is where programs go wrong. The reading
belongs to the body, so the new factor stands on the right. The example turns a device in a
complicated way, simulates its gyroscope, and integrates the readings correctly, with the
factors exchanged, and with a realistic sensor:

```rust
{{#include ../../code/examples/ch02_gyroscope.rs:integrate}}
```

```text
{{#include ../../code/output/ch02_gyroscope.txt}}
```

The first column has an error of a hundredth of a degree after 50 seconds. The second one is
not slightly wrong but useless. And yet a test with a rotation in a *single* plane would
have accepted it, because rotations in one plane commute. **Test attitude programs with
motions that change their plane.**

The third column shows the fate of every real sensor. A tiny constant error of the rate, its *offset*,
adds up. Here it is a hundredth of a degree per second. Together with the noise, it turns
the attitude by a quarter of a degree within 50 seconds. No better integrator will help,
since the information is missing. A phone therefore compares the result with two other
sensors all the time: gravity tells it where *down* is, and the magnetic field where *north*
is. Volume 4, Chapter 12 shows how to combine them.

## Common confusions

**"Which rate does my library mean?"** If its documentation says *body rates*, or if the
numbers come from a sensor, multiply on the right. If it says *world* or *space*, multiply
on the left. If it says nothing, test it with two turns in different planes.

**"Is the centrifugal force real?"** In a frame that does not turn, there is no centrifugal
force. A stone on a string is pulled *inward*, and without the string it flies straight on.
In a turning frame, the stone rests, and something must balance the pull of the string. Both
descriptions are correct. Mixing them is not.

**"Does water in a sink turn the other way in Australia?"** Foucault's effect has a
different sign there, but for a sink it is far too weak. The rate of the Earth is one turn
per day, and any disturbance of the water is thousands of times larger. For a storm of a
thousand kilometers that lasts for days it is a different matter.

**"Why is $\dot R$ not a bivector?"** Because it is seen from where the rotor is.
$\dot R\widetilde{R}$ brings it back to the identity, where the small changes of rotors are
bivectors. In the picture of the unit circle, $\dot R$ is the tangent at the point $R$, and
$\Omega$ is the same tangent, turned back to the point 1.

## Summary

- The rate of turning is a bivector, defined by $\dot R = -\frac12\Omega R$. Its plane,
  sense and size are those of the motion.
- A point fixed in the body has the velocity $\mathbf{x} \rfloor \Omega$.
- The rate in the directions of the body is $\Omega_B = \widetilde{R}\,\Omega R$, and then
  $\dot R = -\frac12R\,\Omega_B$. Space on the left, body on the right.
- Two derivatives of $R\,\mathbf{y}\widetilde{R}$ give the Coriolis, centrifugal and Euler
  forces.
- Foucault's pendulum turns by $-\omega\sin\lambda$, the part of the Earth's turning in the
  plane of the floor.
- Gyroscope readings are integrated by a product of rotors, and the offset of the sensor
  limits the result.

## Exercises

1. A wheel of radius $r$ rolls along the first axis with the speed $v$. Its rate is
   $\Omega = -\frac{v}{r}\mathbf{e}_{12}$. Find the velocity of its highest and of its
   lowest point.
   *Hint:* add the velocity of the center to $\mathbf{y} \rfloor \Omega$, with
   $\mathbf{y} = \pm r\,\mathbf{e}_2$.

2. Derive the eastward shift $\frac13\omega g t^3\cos\lambda$ of a falling ball.
   *Hint:* to first order, the velocity in the Coriolis force is $-gt\,\mathbf{e}_3$.
   Integrate twice.

3. Show that a train that runs along a straight track in the northern hemisphere is pressed
   against the right rail, in whatever direction it goes. How large is the force for 400
   tons at 80 m/s and 50° north?
   *Hint:* only the component $\omega\sin\lambda\;\mathbf{e}_{12}$ matters.

4. A space station in the form of a ring with a radius of 100 m turns so fast that the
   centrifugal acceleration on its floor is 9.81 m/s². How far beside its target does a ball
   land that is dropped from a height of 2 m?
   *Hint:* do not use the Coriolis force. Seen from outside, the ball flies straight on.

5. The type `Bivector3` cannot tell a rate in space from a rate in the body. Define two
   structs `SpaceTurn` and `BodyTurn` for the small turns, and implement `Mul` for `Rotor3`
   in such a way that only the correct order compiles. *Hint:*
   `impl Mul<BodyTurn> for Rotor3` and `impl Mul<Rotor3> for SpaceTurn`. Both are allowed in
   your own program, although `Rotor3` and `Mul` are foreign: Rust only asks that one of the
   types in the `impl` is yours.

6. Give the sensor in `ch02_gyroscope` only the offset and no noise, and then only the noise
   and no offset. Which of the two errors grows faster?
   *Hint:* one grows like the time, the other one like its root.
