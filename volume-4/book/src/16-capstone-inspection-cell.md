# Capstone: An Inspection Cell

A machined part lies on a table. A robot arm carries a camera around it, and at the end a
report says whether every hole is where the drawing wants it, to a tenth of a millimeter.
Between the first motion and the last number lie most of the chapters of this volume: the arm,
the camera, the mounting of one on the other, the way around the obstacles, the fit.

In a real cell, each of these comes from a different supplier, with its own idea of what a pose
is. It may be a matrix by rows, a matrix by columns, a quaternion with the number first or last,
or three angles in one of twelve orders. Many errors sit in the conversions. Our cell is a
simulation, so it can afford to use one language from end to end. Does this make the program
better? We write the central part twice to find out.

**In this chapter you will learn:**

- how to divide a measuring system into parts that can be tested alone;
- how to put all unknowns into one problem, whatever they are;
- how to tell a good calibration from one that only fits its own data;
- how errors travel from a joint angle to a reported diameter;
- where geometric algebra made this program better, and where it made no difference.

## The cell

The arm is the one from Chapter 9, and the camera sits on its hand. On the table lie a board
with a pattern of marks, and the part. A bolt holds the part. It stands in the way of the
camera, and a lamp stands in the way of the arm.

![The part with its six holes, the board, and the six places from which the camera will look at the part.](../images/ch16-cell.svg)

There are five frames: table, hand, camera, board and part. What do we know about them?

![The five frames, and what is known about the motions between them.](../images/ch16-frames.svg)

The name of a motion says what it maps. `hand_from_camera` turns places in the frame of the
camera into places in the frame of the hand. In a product, equal names meet, as in
`table_from_hand * hand_from_camera`. If they do not, there is a mistake, and one can see it
without thinking. This costs nothing, and it has nothing to do with geometric algebra. But it
catches a mistake against which no algebra helps: the product of two poses that do not belong
together.

The program is divided into two halves. One of them is the *world*. It knows the truth, and
takes photos with errors. The other one is the inspection, and it gets nothing but this:

```rust
{{#include ../../code/src/cell/mod.rs:photo}}
```

The errors are 0.2 pixels for a place in the image, and 0.00003 radians for an angle that the
arm reports. At the end of an outstretched arm, this is a few hundredths of a millimeter. A
place in the photo is found by another program in real life. We skip this step, and simulate
its result.

## Everything that is unknown

One could now go step by step. First find the mounting of the camera (Chapter 10), then the pose
of the part, then the plane of its face, and then each hole. Every step takes the results of the
previous one for exact, and passes its errors on.

We do what Chapter 12 recommends, and put all unknowns into *one* problem:

```rust
{{#include ../../code/src/cell/mod.rs:unknowns}}
```

Look at the angles. The arm has reported them, and still they are unknowns, because the reports
have errors. A report is an equation like any other. It says that the angle is close to the
reported value, and how close.

The unknowns of the part are the numbers on the drawing. This is no accident. The drawing
measures from the first hole, and the second one gives the direction of the x-axis. So the
frame of the part is not at a corner or at the center of mass, but exactly there:

```rust
{{#include ../../code/src/cell/mod.rs:datum}}
```

If you ask for the numbers that you want to report, you get their uncertainties for free. With
any other choice, you would have to convert them, and the errors of $x$ and $y$ are not
independent of each other.

## Two kinds of equations

A mark on the board must appear at the pixel where it was seen. That is the equation of
Chapter 12. For a hole, it is a bit different. The camera sees the rim, but no point of the rim
has a name. We know only that the ray through the pixel touches the circle *somewhere*. So we
take the point of the rim that is closest to the ray, and ask by how much the two miss each
other. This gives one equation for each pixel.

To solve such equations, we need slopes. How does the error change if an unknown changes a
little? There are ten kinds of unknowns here: turns and shifts of the camera on the hand, of the
board and of the part, the angles of the joints, and three numbers for each hole. And now comes
the point where the language helps. **Everything that moves something is a line.** The axis of a
joint is a line. A small error of the mounting is a line, or a sum of lines. A small motion of
the board or the part, too. So there is one list, with a line for each unknown:

```rust
{{#include ../../code/src/cell/mod.rs:equations}}
```

A line, read as a motion, gives each point its velocity (Chapter 8). The rest of the program
does not care which unknown it was:

```rust
{{#include ../../code/src/cell/mod.rs:rim}}
```

Read the first half as geometry. The face is a plane, and the ray meets it. The direction
`across` is perpendicular to the ray and to the tangent of the rim. In this direction, the two
lines miss each other. The second half treats all unknowns alike: the velocity of the rim, and
how much of it goes across.

The other method, `after`, makes a step. Poses are multiplied by $e^{-\eta/2}$, and numbers are
added:

```rust
{{#include ../../code/src/cell/mod.rs:after}}
```

The formulas for slopes are the most dangerous part of such a program. If one of them is wrong,
the iteration often still finds an answer, only more slowly, and the uncertainties are wrong
without any warning. So test them alone. The test changes each of the unknowns by a tiny amount
in both directions, and compares the change of the sum with the prediction:

```rust
{{#include ../../code/src/cell/mod.rs:test}}
```

## Calibrate, and do not believe it

At first, only the board is photographed, from twelve directions. The unknowns are the
mounting, the pose of the board and the angles. The first guess comes from the drawing of the
bracket that holds the camera. If there is no such drawing, Chapter 10 shows how to find a start.

Is the result good? The usual answer is to look at the errors that are left. If the program puts
the marks where they were seen, up to 0.2 pixels, then all is well. But this answer is wrong, as
the following experiment shows. We calibrate four times. The camera is tilted by at most 2°, 5°,
15° and 35°. Then we take twelve more photos, tilted by up to 34°, which the calibration has not
seen. How well does it predict them?

```rust
{{#include ../../code/examples/ch16_calibration.rs:calibrate}}
```

```text
{{#include ../../code/output/ch16_calibration.txt}}
```

The first column says that all four calibrations are perfect. The second one says that the first
is useless. With a tilt of only 2°, the camera has seen the board from practically one direction.
Several mountings explain these photos equally well, and the program has chosen one of them. As
soon as the camera looks from the side, it is wrong by nearly two pixels.

The last column is a luxury that only a simulation has. It uses the true mounting. The 0.31
pixels that remain are the errors of the arm and of the image. So a tilt of 15° is almost enough,
and 35° is as good as the truth.

**Hold some data back.** It costs a few photos, and it is the only honest test of a calibration.
You know the same rule from the networks in Chapter 13.

## Where to look

The camera shall see each hole from five directions, as different as possible. This is what
determines the height of the face. If the program believes that the face is higher than it is,
the circles from the left and from the right do not coincide.

There are 24 candidates, in three rings around the part. For each of them, the program calculates
the angles of the arm (Chapter 9), the distance to the bolt and to the lamp (Chapter 11), and
which holes are not hidden by the bolt. Then it chooses. A photo is worth more if it shows a hole
from a direction that is still missing:

```rust
{{#include ../../code/src/cell/plan.rs:plan}}
```

This is a *greedy* choice. It takes the best next step, and never looks back. There may be a
better selection, but nobody would notice the difference here.

Then the arm has to get from one place to the next. It goes to the nearest one that is left. The
check of Chapter 11 makes sure that the arm keeps a margin of 20 millimeters, also between two
positions. If the direct way is blocked, the arm is lifted a little, and then more.

```text
{{#include ../../code/output/ch16_tour.txt}}
```

Three of the 24 places are not possible, because the lamp stands there. Six photos are enough. Four
of them show only five holes, since the bolt hides the sixth. The narrowest gap that was measured
on the whole tour is 63 millimeters.

## The report

Now all photos go into one calculation, those of the board and those of the part. It has 144
unknowns: 12 for mounting and board, 108 angles in 18 photos, 6 for the pose of the part, and 18
for its six holes. What does the report say?

One is tempted to print "good" or "bad" for each hole. But every measured value has an error,
and near the limit, a verdict without an error is a coin toss. So there is a third verdict:

```rust
{{#include ../../code/examples/ch16_inspection.rs:judge}}
```

```rust
{{#include ../../code/examples/ch16_inspection.rs:inspect}}
```

The spread comes from the equations themselves, by the method of Chapter 11. This is a report:

```text
{{#include ../../code/output/ch16_inspection.txt:1:7}}
```

![Three results with twice their spread on both sides. Only for the hole in the middle, the limit lies inside.](../images/ch16-verdicts.svg)

Holes 3 and 4 are bad. The first of them has the wrong diameter, and the second is in the wrong
place. For hole 6, the program says that it does not know. That is not a weakness of the program.
Somebody has to decide what happens to such a part. One can measure again with more photos, or
one can treat it as bad, if a mistake would be expensive. The program cannot take this decision
from anyone, but it can show that it has to be taken.

## At work: one part, a hundred runs

Is the spread right? A single report cannot tell. So we inspect the part a hundred times. Each
time, the bracket is bent a little differently, board and part lie in other places, and all
errors are new:

```text
{{#include ../../code/output/ch16_inspection.txt:9:15}}
```

There is not a single wrong verdict. Hole 6 is truly 0.092 millimeters off, just inside the
limit. The program calls it good 7 times and leaves it open 93 times, but it never calls it bad.

And the spread itself? We compare what the reports claim with the errors that they really have, in
micrometers:

```text
{{#include ../../code/output/ch16_inspection.txt:17:23}}
```

For the diameter, the claim is right. For the place, the report claims rather too much, because the
program takes the larger one of the uncertainties along the two axes. That is the safe side.

And which errors matter? In a simulation, one can switch them off. This is hole 6 again:

```text
{{#include ../../code/output/ch16_inspection.txt:25:29}}
```

The error of an angle is 0.00003 radians. Half a meter away, this moves the camera by about 15
micrometers, and there are six joints. In the report, only 1.7 of them are left, and 0.9 in the
diameter. Where has the rest gone? A wrong angle moves the whole photo. All holes in it move
together, and the distance *between* two holes hardly changes. The other photos do not agree with
this motion, and so the calculation finds a better value for the angle.

This works only because the angles are unknowns. The last row shows what happens if the program
believes the arm. The error of the place is almost twice as large. It is the same data, and the
same camera. The diameter does not change, since it depends only on the image.

What the simulation does *not* show are the errors that nobody has thought of. Aluminum expands
by 23 micrometers for each meter and each degree. If the part is still 10° warmer than the
drawing assumes, its 120 millimeters have become longer by 28 micrometers. This is more than
three times the spread that the report claims for the second hole, and the program will not
notice anything. Neither will it notice a board whose marks are not where they should be. The
spread in a report is the uncertainty that follows from the *known* errors. A person has to think
about the others.

## The second version

Now to the question from the beginning. The module `matrices` contains the same calculation, as it
would be written with a usual textbook of robotics. A pose is a rotation matrix with a vector. A
joint has a direction and a point through which it goes, and the velocity of a point is a cross
product. Turns are made with the formula of Rodrigues. It is written with the same care, and it
uses the same solver.

```text
{{#include ../../code/output/ch16_two_versions.txt}}
```

Both find the same holes. (They need a different number of steps, because they measure the size
of a step in different ways.) The number of lines is similar. In `add_mark` the matrices need
more, since they calculate the image and its slope by hand. In `after` they need less, since they
move a pose by two vectors, and need not build a motion first.

And the time for one set of equations?

| Version | Median | Spread of 21 samples |
|:--|--:|--:|
| motors and lines | 753 µs | 688 to 965 µs |
| matrices and cross products | 720 µs | 631 to 878 µs |

*Apple M4 Pro, Rust 1.101, one thread.* The matrices are slightly ahead, but the ranges overlap.
By the rule of Appendix B, this is a tie.

You may object that the author of both versions is the same person, and that they knew the first
one when they wrote the second. That is true. Both are in the repository. If you can improve one
of them, please do.

## Where did the algebra help?

Here is the balance for the whole cell:

| Task | Chapter | What geometric algebra contributes |
|:--|:-:|:--|
| Poses and frames | 2 | one type for all, no conversions |
| Joints and their velocities | 9 | an axis is a line, and the line is the velocity |
| Slopes for all unknowns | 12 | one list of lines, one function |
| The image of a point | 6 | nothing: it is a division by the depth |
| Rays and circles | 6, 11 | little: vectors do the same |
| Distances to obstacles | 11 | nothing |
| Solving the equations | 9, 12 | nothing: this is linear algebra |

So the program did not become shorter, and it did not become faster. What it gained is that there
is *less to keep in mind*. In the version with matrices, a velocity needs three vectors: a
direction, a point and a shift. For each of the three bodies, one has to decide about which point
it turns, and along which axes it is shifted, and `after` has to make the same choice again. In one
place a comment points this out, because the reader would not guess it. In the version with motors
there is nothing to choose, and so there is nothing to note.

People who work with robots know this advantage well. Many of them use screws, and write them as
columns of six numbers. This is the same idea with other symbols. If your team does this already,
geometric algebra offers you a more uniform notation, and not much more. If your team uses three
angles in one of twelve orders, it offers you a lot.

## Looking back

This is the last chapter of the course. It began with the question of how two arrows can be
multiplied, and with a product that contains the angle and the area. The same product turned
vectors, and became a rotor. With one more basis vector, it moved bodies, and with two more it
drew circles. In Volume 2, it was the motion of a spinning top, and in Volume 3 the field of a
light wave and the spin of an electron. Here it was an arm with a camera.

Along the way, we have kept an account. Here is how it closes. Geometric algebra has
predicted nothing that was not known before. It makes some programs shorter, and a few of them
faster. In many places there is an older tool that is just as good, and that more people can read.
What remains is the *one* language. Someone who has understood what $e^{-B/2}$ does has understood
a turn, a screw, a boost and a gate, and needs no new table of signs for any of them.

And there is the engine. It has multiplied two bit rows since Volume 1, slowly and correctly. It
has checked most of the faster formulas in this volume. If you take one thing from this course into
your own work, in whatever field, take this: write the obvious version first, keep it, and let it
test the clever one.

## Common confusions

**"Small errors that remain mean a good calibration."** They mean that the unknowns can explain
the data. If many different values can do that, the data were not good enough. Look at the
variances, and hold some data back.

**"The arm is exact to 0.05 millimeters, so the report cannot be better."** The report is about
distances within the part. An error that is common to a whole photo does not matter for them.

**"With enough photos, the uncertainty becomes zero."** The part of it that is random does. A part
that is too warm stays too warm.

**"'Open' is a cowardly verdict."** It is the only correct one if the limit lies within the
uncertainty. If it occurs too often, the measuring device is not suited for this limit.

## Summary

- Separate the world from the program. Give the program only what a real one would get.
- Put all unknowns into one problem, also those that were reported with errors. Choose them so that
  the results you want are among them.
- Every small motion is a line, and a line gives each point its velocity. So the slopes for
  joints, mounting, board and part come from the same few lines of code.
- Test slopes by small steps, calibrations by data that was held back, and uncertainties by many
  repetitions.
- A result near its limit is open. Say so.
- Motors and matrices gave the same results in about the same time, with about as many lines. The
  motors left fewer decisions, and so fewer places for mistakes.

## Exercises

1. Let the real arm differ from its description: move the axis of the elbow by 0.2 millimeters in
   the world, but not in the program. What do the remaining errors say, and what the held-back
   photos? *Hint:* the sum of the squares should be close to the number of equations minus the
   number of unknowns.

2. Make the focal length of the camera an unknown. *Hint:* it changes a pixel by its distance from
   the middle, divided by the focal length. Can the board alone determine it if all photos are taken
   from the same distance?

3. Let the part be 10° warmer. Then add its temperature to the unknowns, with a thermometer that is
   exact to 1°. *Hint:* the reading is one more equation, and the drawing is stretched.

4. In real photos, a few points are completely wrong, for example at a scratch near a rim. Add some
   to the world. How do you protect the result? *Hint:* give a pixel with a large error a smaller
   weight, and repeat.

5. How many photos of the board and of the part does one need until hole 6 is called good in 90 of 100 runs? *Hint:*
   estimate it first. The spread falls with the root of the number of photos.

6. Choose a task from your own work that uses poses, and write its central calculation twice. Count
   the lines, measure the time, and note every place where you had to look up a sign.
