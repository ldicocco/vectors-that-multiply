# Preface

Volume 1 built a geometric algebra and Volume 2 moved bodies with it. This volume lets the
algebra fill space. A field gives every point a number, a vector or an area, and to work
with fields we need one more operator, the vector derivative $\nabla$. Because $\nabla$
behaves like a vector, it can be multiplied, and that small fact organizes the whole book:
the four Maxwell equations become one, the theorems of Gauss, Green, Stokes and Cauchy
become one, and changing to a moving observer becomes a rotation.

The road leads from calculus (Part I) to electromagnetism (Part II), to spacetime (Part
III), to spin and the Dirac equation (Part IV), and finally back to the ideas of Lagrange
and Hamilton, now for fields (Part V).

The computer comes along all the way. A program finds the field inside a region from its
values on the boundary, sends light through two slits, flies a rocket to the center of the
galaxy, flips a spin with a radio wave, and lets two solitons run through each other. At the
end stands one of the most precise experiments of physics, a single electron in a trap, and
a program that repeats the principle of its measurement.

## What you need

Volume 1, and for Part V also Volume 2, Chapters 9 to 12 and Chapter 15. From physics:
charge and current, waves, and the idea of special relativity. Partial derivatives are
introduced in Chapter 1.

## How to read it

This volume is complete in its first edition. Read Part I first: nearly everything else uses
$\nabla$. Chapter 3, on grids, prepares Chapter 7 and parts of Chapters 17 to 19.

After Part I there are two roads. Parts II and III belong together, and Chapter 11 brings
them to one point. For spin, Volume 1 is almost enough: you can read Chapters 13 and 14
right after Chapter 4, and come back to the rest later. Chapter 15 needs both roads.

The programs are in `volume-3/code/`. Run them from there:

```sh
cargo run --example ch05_four_in_one
```

A few of them simulate waves and take some seconds.

## What to expect of the algebra

Geometric algebra changes how these theories are *written*. It does not change what they
*predict*. The single Maxwell equation has exactly the content of the four; the Dirac
equation in this form gives the same energies and the same magnetic moment. The gain is of
another kind: fewer symbols, products that can be undone, rotors that work the same way for
a spinning top, a moving observer and an electron's spin. Where the literature claims more
than that, the text says so and says who disputes it.

## Conventions

Chapters 1 to 7 use the algebra of space, with bold vectors as in Volume 1. From Chapter 8
on, vectors of spacetime are written in plain italics ($x$, $p$, $A$), and bold letters are
the vectors that one observer sees. The signature is $(+,-,-,-)$, and $c = 1$. Appendix A
has the details, and the way back to SI units.
