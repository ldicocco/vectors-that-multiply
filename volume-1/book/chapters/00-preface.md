# Preface

At school you learn to add vectors. Two forces pull on a boat, and the parallelogram tells
you where it goes. Then somebody asks how to multiply them, and the answers become strange.
There is a dot product, but it returns a number, and the vectors are gone. There is a cross
product, but it works only in three dimensions, it depends on which hand you use, and
$(\mathbf{a} \times \mathbf{b}) \times \mathbf{c}$ is not $\mathbf{a} \times (\mathbf{b} \times \mathbf{c})$. Division does not exist at all. If you go on to university, more
objects arrive to repair what is missing: complex numbers for rotations in the plane,
matrices and quaternions for rotations in space, tensors for relativity, spinors for quantum
mechanics. Each has its own rules, and much of the work consists of translating.

There is another way to begin. In the 1840s Hermann Grassmann, a school teacher in Stettin,
worked out an algebra of oriented lengths, areas and volumes, and hardly anyone read it. In
1878 William Kingdon Clifford joined Grassmann's algebra to Hamilton's quaternions, and
called the result *geometric algebra*. He died the next year, at 33. The subject survived
in pure mathematics under his name, as Clifford algebra, and as matrices in quantum
mechanics. From the 1960s on, David Hestenes argued that it is what Clifford had thought it
was: a language for all of geometry and physics.

This course teaches that language, from the mathematics you have at the end of high school.
It has one product of vectors. The product is associative, it can be undone, and the dot
product, the cross product, complex numbers, quaternions and spin matrices all turn out to
be parts of it.

## Why Rust

You understand an algebra when you can compute with it, and you can be sure that you
understand it when a program computes with it and the tests pass. The course therefore
builds a library, `bladeworks`, one chapter at a time, beginning with a struct with two
fields.

Rust suits the task. Its types can say that the product of two vectors is not a vector, or
that a multivector of spacetime must not be added to one of space, and the compiler checks
it. Its traits let `a * b` mean the geometric product. And it is fast enough that the clear
version of an algorithm is usually good enough. Nothing in the library depends on another
crate: you will have seen every line.

## Who this book is for

You need:

- **mathematics from the end of high school:** trigonometry, the exponential function,
  derivatives of functions of one variable, and vectors as arrows and as lists of numbers;
- **a little linear algebra:** the dot product, and what a 2×2 matrix does to a vector;
- **physics from the end of high school:** force, energy, momentum, circular motion, and a
  first idea of electric and magnetic fields;
- **Rust** at the level of someone who has read half of a Rust book and written some
  programs: structs, enums, traits, generics, closures, iterators.

You do not need complex numbers, determinants beyond 2×2, or any physics beyond school:
they appear when the algebra produces them. Appendix D refreshes the school mathematics, and
less common features of Rust are explained where they are first used.

If you already know linear algebra well, or quaternions, or Pauli matrices, you will meet
old friends in unexpected company. If you know none of them, you have less to unlearn.

## What this course claims, and what it does not

Geometric algebra has enthusiasts, and some of them promise too much. It predicts nothing
that other formulations of the same physics do not predict. A calculation with matrices or
differential forms that is done correctly gives the same answer. What geometric algebra
offers is a language in which many formulas become shorter, keep their geometric meaning and
stay the same in two, three and four dimensions.

It also has costs: its objects have more components than you sometimes need, its conventions
differ from book to book, and most of the world writes something else. The course says so
where it matters, and Volume 2 is organized around the question of how far the approach
carries into the mechanics of Lagrange and Hamilton.

## How the volume is organized

**Part I, The Plane** (Chapters 1–6), develops the geometric product, complex numbers and
rotations in two dimensions.

**Part II, Space** (Chapters 7–9), adds the third dimension: planes, rotors, quaternions.

**Part III, The Engine** (Chapters 10–13), builds a program that multiplies in every
geometric algebra.

**Part IV, Geometry** (Chapters 14–19), and **Part V, Change** (Chapters 20–23), use it for
subspaces, rigid motions, spheres and derivatives.

> [!NOTE]
> This volume is complete in its first edition. Chapters of the later volumes that are not
> written yet are *sketches*: their opening, their sections with the key formulas, and their
> open questions. The first line of a sketch says that it is one.

Read Parts I and II in order. If you are impatient to see the engine, you can read
Chapters 10 to 13 right after Chapter 7. Volume 2 needs Parts I to III, and later chapters
of this volume only where it says so. Volume 4 needs nothing beyond this volume.

## Conventions

Code that you can run is part of the repository, and the text names its file. Paths such as
`code/examples/ch04_slope.rs` are relative to the volume's directory; paths that start with
`bladeworks/` are relative to the repository. Listings are copied from these files when the
book is built, so the code you read is the code that compiles.

Commands look like this, and are run from `volume-1/code/`:

```sh
cargo run --example ch01_first_product
```

The output shown after a program was captured from a real run, and the repository's tools
check that it still is what the program prints.

Vectors are bold and lower case, $\mathbf{a}$; areas, rotations and general multivectors are
capitals, $B$, $R$, $M$; numbers are italic, $s$ or $\theta$. Two symbols next to each other,
$\mathbf{a}\mathbf{b}$, are multiplied with the geometric product. Appendix C has the
complete list, with the notation of other books beside it.

## Acknowledgments

This course stands on the books that rebuilt the subject, above all those of David Hestenes,
of Chris Doran and Anthony Lasenby, and of Leo Dorst, Daniel Fontijne and Stephen Mann.
Appendix H says what each of them is good for.
