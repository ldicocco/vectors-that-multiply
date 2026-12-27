# Vectors That Multiply

*Geometric Algebra for Physics and Computer Science, Built Step by Step in Rust*

by Luciano Di Cocco

[![CI](https://github.com/ldicocco/vectors-that-multiply/actions/workflows/ci.yml/badge.svg)](https://github.com/ldicocco/vectors-that-multiply/actions/workflows/ci.yml)

Vectors can be added. This course is about what happens when they can also be
**multiplied and divided**. The answer, geometric algebra, puts dot products, cross
products, complex numbers, quaternions, rotation matrices and the spin matrices of quantum
mechanics into one system with one product. In four volumes, the course develops it from
the mathematics you know from the end of high school, puts it to work in physics and
computer science, and builds a library for it in idiomatic Rust along the way.

Every idea appears three times: as a picture, as algebra, and as code that compiles, runs
and is tested. The course also asks, and answers, where geometric algebra does *not* help.

## The volumes

<!-- volumes:start -->
| Volume | Title | Contents | Read |
|---|---|---|---|
| [1](volume-1/README.md) | The Algebra of Space | 16 of 23 chapters written, 9 appendices | [PDF](volume-1/book/Vectors-That-Multiply-Volume-1.pdf) · [chapters](volume-1/README.md#contents) |
| [2](volume-2/README.md) | Mechanics: Newton, Lagrange, Hamilton | 2 of 21 chapters written, 1 of 3 appendices written | [PDF](volume-2/book/Vectors-That-Multiply-Volume-2.pdf) · [chapters](volume-2/README.md#contents) |
| [3](volume-3/README.md) | Fields, Spacetime and Quanta | 0 of 20 chapters written, 2 appendices | [PDF](volume-3/book/Vectors-That-Multiply-Volume-3.pdf) · [chapters](volume-3/README.md#contents) |
| [4](volume-4/README.md) | Geometric Computing | 0 of 16 chapters written, 2 appendices | [PDF](volume-4/book/Vectors-That-Multiply-Volume-4.pdf) · [chapters](volume-4/README.md#contents) |
<!-- volumes:end -->

- **Volume 1, *The Algebra of Space*,** builds the algebra and the library: the plane, space
  and its rotors, a general engine for every geometric algebra, points and lines, rigid
  motions, spheres, and first derivatives.
- **Volume 2, *Mechanics: Newton, Lagrange, Hamilton*,** tests the algebra on analytical
  mechanics: orbits and rigid bodies, Lagrangians whose coordinates are rotors, and phase
  space as a geometric algebra. Its question is where this works better than the usual
  formulation, and where it does not.
- **Volume 3, *Fields, Spacetime and Quanta*,** goes on to electromagnetism, special
  relativity, spin and Lagrangians for fields.
- **Volume 4, *Geometric Computing*,** turns to computer science: fast code, code generation,
  graphics, robotics, estimation, learning and qubits. It needs Volume 1 only.

**Status: first edition, in progress.** Chapters 1 to 16 of Volume 1 and its appendices
are written, and so are two pilot chapters of Volume 2: Chapter 11 (Lagrangians with rotors)
and Chapter 15 (Hamilton's equations in the phase plane). Every other chapter has a *sketch*: its
opening, its sections and key formulas, its programs and its open questions. Sketches are
marked as such on their first line.

## What you need to know

Mathematics and physics from the end of high school, the dot product and 2×2 matrices, and
enough Rust to read structs, traits, generics and iterators. Volume 1's
[Appendix D](volume-1/book/chapters/D-mathematics.md) refreshes the mathematics.

## Running the code

With [rustup](https://rustup.rs) installed, the right compiler is downloaded the first time
you run Cargo here (`rust-toolchain.toml`). The library and the examples have no
dependencies and build in seconds:

```sh
cd volume-1/code
cargo run --example ch01_first_product      # examples: chNN_*.rs

cd ../../bladeworks
cargo test                                  # the library's tests
cargo doc --open                            # its documentation
```

The interactive 3D views use [Bevy](https://bevy.org) and are optional; the first build
takes a few minutes on most machines. See [`viewer/`](viewer/README.md):

```sh
cd viewer
cargo run --example rotor
```

## Repository layout

```text
bladeworks/       the library the course builds (no dependencies)
volume-N/
  README.md       the volume's page, with its contents
  book/
    src/          chapter sources (Markdown with {{#include}} directives) + SUMMARY.md
    chapters/     generated: one .md per chapter, code included
    diagrams/     Graphviz sources of the concept diagrams
    images/       generated: diagrams and figures
    OUTLINE.md    the scope of every chapter
    Vectors-That-Multiply-Volume-N.pdf   generated: the whole volume
  code/           the volume's examples, rejected programs and output snapshots
figures/          draws the geometric figures, with the library itself
viewer/           interactive 3D views with Bevy, a package of its own
tools/            build the books, verify the programs; AUTHORING.md has the conventions
```

## Rebuilding and checking

```sh
python3 tools/build_book.py check            # includes, links, math, references
python3 tools/build_book.py all              # figures, diagrams, chapters, READMEs, PDFs
python3 tools/build_book.py pdf --volume 1 --only 04    # a preview of one chapter
python3 tools/run_examples.py                # every example against its snapshot
```

Requirements: Python 3.11+, [pandoc](https://pandoc.org) 3.x, [Typst](https://typst.app)
0.13+ and Graphviz (`dot`). The figures use the font STIX Two Math, which macOS includes and
which is [free for other systems](https://www.stixfonts.org).

Corrections are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

- **Code** (`bladeworks/`, `figures/`, `viewer/`, `tools/` and each volume's `code/`): under
  either the [MIT license](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your
  option.
- **Books** (each volume's `book/`: text, diagrams, figures and the generated Markdown and
  PDFs): [CC BY-NC-SA 4.0](LICENSE-CC-BY-NC-SA). Code excerpts in the books are also
  available under the code license.

This course is an independent work and is not affiliated with the Rust project or the Bevy
project.
