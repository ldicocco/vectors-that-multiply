# Preface

Volume 1 builds a geometric algebra library and, on the way, a way of thinking: write the
geometry down as one product, and let the product do the work. The library it builds is
written to be read. It multiplies multivectors with a double loop over all coefficients, and
it looks up a sign for every pair of blades, every time.

This volume asks what happens when the same ideas have to earn their living in a program.
Can the double loop be made to disappear, so that rotating a point costs no more than it
does with a hand-tuned matrix? Do the formulas for cameras, meshes, robot arms and
measurements really become simpler, or only shorter? What does the algebra contribute to
optimization, to machine learning and to the simulation of quantum computers, and what is
only a change of notation?

Those questions have different answers, and the volume tries to give each one plainly.
Geometric algebra is a fine language for rigid motions, lines and planes. In other places it
is one good notation among several, and in some it is the slower or the less familiar one.
Every chapter compares its solution with the ordinary one, where possible by a measurement or
by counting operations, and says who wins.

## Who this volume is for

You need Volume 1. Volumes 2 and 3 are not needed: Chapter 12 points to the first and
Chapter 14 to the second, for readers who have them. More Rust is assumed than before.
Generated code, data layout, vector instructions and a little GPU programming are introduced
where they are used, but quickly.

The examples come from metrology, robotics, mapping, molecules and inspection.

## How to read it

This volume is complete in its first edition. Chapters 1 and 2 come first, since everything
else uses the types for planes, lines, points and motors. After that you can choose:

- For **fast programs**, read Chapters 3 and 4. For geometric decisions that must not be wrong,
  read Chapter 5.
- For **graphics**, read Chapters 6 to 8.
- For **robots and measurements**, read Chapters 6 and 8 to 12. The capstone, Chapter 16, puts
  them together.
- For **learning**, read Chapters 12 and 13.
- Chapters 14 and 15, on **qubits and bits**, need only Volume 1.

The programs are in `volume-4/code/`. Run them from there:

```sh
cargo run --example ch09_reach
```

The programs for the graphics card in Chapter 4 are in `volume-4/gpu/`, a package of its own,
since they need third-party crates. All others need nothing but the library of this course.

## About the measured times

A time depends on the computer, on the compiler and on the day. Every table of times in this
volume therefore names the machine, and gives the spread together with the median. If the
ranges of two versions overlap, the text calls it a tie. Appendix B explains how the times are
measured. Programs that can measure do so if you ask them:

```sh
cargo run --release --example ch16_two_versions -- times
```

Your numbers will be different. The counts of operations, and the results, will not.
