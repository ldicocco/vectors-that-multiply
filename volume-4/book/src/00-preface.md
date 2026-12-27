# Preface

> [!NOTE]
> **Sketch.** Every chapter of this volume is a sketch: a plan with draft prose, not a
> finished chapter. The two appendices are drafted in full.

Volume 1 builds a geometric algebra library and, on the way, a way of thinking: write the
geometry down as one product, and let the product do the work. The library it builds is
written to be read. It multiplies multivectors with a double loop over all coefficients,
and it counts the swaps for every pair of blades, every time.

This volume asks what happens when the same ideas have to earn their living in a program.
Can the double loop be made to disappear, so that rotating a point costs no more than it
does with a hand-tuned matrix? Do the formulas for cameras, meshes, robot arms and
measurements really become simpler, or only shorter? What does the algebra contribute to
optimization, to machine learning and to the simulation of quantum computers, and what is
only a change of notation?

Those questions have different answers, and the volume tries to give each one plainly.
Geometric algebra is a fine language for rigid motions, lines and planes. In other places
it is one good notation among several, and in some it is the slower or the less familiar
one. Every chapter compares its solution with the ordinary one, by a measurement or by
counting operations, and says who wins.

## Who this volume is for

You need Volume 1. Volumes 2 and 3 are not needed: Chapter 12 points to the first and
Chapter 14 to the second, for readers who have them. More Rust is assumed than before.
Procedural macros, data layout, SIMD and a little GPU programming are introduced where
they are used, but quickly.

The examples come from metrology, robotics, mapping, molecules and inspection. Unlike the
earlier volumes, this one may use third-party crates; a chapter that does keeps them in a
crate of its own, so that you download nothing for the chapters you skip.

## How to read a sketch

Each sketch has a card that says what it builds on, an opening, the sections in order with
the key formulas, the programs it will contain, and a list of open questions. The formulas
marked "(check)" have not been verified yet; the others were, by hand or against the
library. The open questions are planning notes. They will disappear when the chapter is
written.
