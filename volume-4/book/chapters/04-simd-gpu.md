# Chapter 4 · Data Layout, SIMD and the GPU

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 2 and 3;
> Appendix B. *Library:* `rigid`, new module `batch`. *Programs:* `ch04_point_cloud`
> (headless), a crate of its own with `wgpu`.

A laser scanner delivers a point cloud: millions of points, all to be moved by the same
rigid motion. The motor is one object, the points are many, and the interesting question is
no longer how to write the product but how to feed it.

A processor core can apply one instruction to several numbers at once, and a graphics card
does the same for thousands of points. Both ask for the same thing: the data in long,
regular rows. Whether the motion is written as a motor or a matrix matters less than people
on either side of that argument like to say. For one motion and many points the best plan is
often to convert the motor to a matrix once and use that. The chapter measures where the
border lies.

**In this chapter you will learn:**

- arrays of structures and structures of arrays, and when each is better;
- how a sandwich product becomes a loop that the compiler can vectorize;
- how to run the same kernel on the GPU in WGSL;
- when to convert a motor to a matrix, and why that is no defeat.

## Rows and columns

A `Vec<Point>` stores x, y, z, w, x, y, z, w; a structure of arrays stores all x first. The
second lets one instruction load neighboring x values. The first keeps a point together,
which suits code that jumps around. A hybrid with small blocks serves both.

## Letting the compiler do it

Slices of equal length, `chunks_exact`, no early exits, no bounds checks inside the loop.
How to find out whether a loop was vectorized: read the assembly, do not guess. Then the same
with an explicit SIMD type, for the cases where the compiler gives up.

## One motion, many points

Expand $M X \widetilde{M}$ for a fixed $M$: the result is linear in $X$, so it *is* a matrix.
Its entries are quadratic in the coefficients of $M$ and can be computed once. For many
different motors applied to a few points each, as in molecular dynamics, the balance shifts.

## On the graphics card

The same kernel as a compute shader: buffers, alignment, dispatch, reading the result back.
Single precision only, in general; the chapter checks what that does to a motor after many
compositions. The transfer time belongs to the measurement.

## At work: registering a scan

`ch04_point_cloud` moves a synthetic scan with five implementations (engine, typed,
vectorized, matrix, GPU) and checks that all of them agree to a stated error.

## Open questions

- Is `std::simd` stable when this chapter is written? If not, use a crate such as `wide`, or
  arrays that the compiler vectorizes.
- CI machines have no GPU. Test the shader against the CPU version on a software adapter,
  or only locally?
- Does Bevy's `glam` matter as a baseline, since the viewer depends on it anyway?
