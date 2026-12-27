# Chapter 16 · Capstone: An Inspection Cell

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 2, 5 to 10
> and 12. *Library:* everything so far. *Programs:* the crate `inspection-cell`: `cell`
> (headless report), and a viewer scene.

A machined part lies on a table. A robot arm carries a camera around it, and at the end a
report says whether every hole is where the drawing wants it, to a tenth of a millimeter.
Between the first motion and the last number lie most of the chapters of this volume: the
arm, the camera, the mounting of one on the other, the mesh of the part, the path, the fit.

In a real cell each of these comes from a different supplier, with its own idea of what a
pose is: a matrix by rows, a matrix by columns, a quaternion with the number first or last,
three angles in one of twelve orders. Much of the effort, and most of the errors, sit in the
conversions. The capstone is a simulation, so it can afford to use one language from end to
end. Whether that makes the program shorter, and at what cost, is the question it answers.

**In this chapter you will learn:**

- how to divide a measuring system into parts that can be tested alone;
- how errors travel from a joint angle to a reported diameter;
- how to plan a motion that sees every feature and touches nothing;
- where geometric algebra made this program better, and where it made no difference.

## The cell

One simulated world with a known truth, and one program that sees only what the sensors
report: joint angles with noise, images with noise. A list of poses and who knows them. The
frames as motors, named by what they map: `table_from_part`, `hand_from_camera`.

## Calibrate

Find the camera's mounting from a calibration board (Chapter 10), then refine everything at
once (Chapter 12). How to tell a good calibration from one that merely fits its own data: hold
some poses back.

## Plan

Choose viewpoints that see each hole at a good angle, order them, connect them with smooth
motions (Chapter 8), solve for the joints (Chapter 9), and keep clear of the part and the
fence (Chapter 11).

## Measure

Take the images (Chapter 6), find the rims of the holes, turn pixels into rays, and
intersect the rays with the surface. Fit circles, compare with the model (Chapter 7), and
decide. Decisions near the limit are where uncertainty matters: report a measured value with
its spread, not a bare pass.

## Look back

A table with one row per task: lines of code, run time, special cases, for this program and
for a version with matrices and quaternions. The second version is written too, at least for
the tasks where a difference is claimed.

## At work: one part, a hundred runs

The headless program inspects the same part with a hundred different noise seeds and prints
how often it decides rightly. The viewer shows one run, with the rays and the fitted circles.

## Open questions

- The scope is large. Which steps may be simplified: detecting rims in images could be
  replaced by simulated measurements with realistic noise.
- Is the second version, with matrices, written by the same author fair? Publish both and
  invite corrections.
- Does the viewer reuse scenes from Chapter 9, or need a crate of its own?
