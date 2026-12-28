# Appendix A · Setup

You need Rust and the repository. Everything else in this appendix is optional.

## Rust

Install Rust with [rustup](https://rustup.rs), the official installer. On macOS and Linux it
is one command that the website shows. On Windows it is a program, which also explains how
to get the C++ build tools that Rust needs there. Then check that it works:

```sh
cargo --version
```

The repository contains the file `rust-toolchain.toml`, which names an exact compiler
version. The first time you run Cargo inside the repository, rustup downloads that version.
Your other projects keep theirs. The version is fixed because the book shows compiler
messages, and their wording changes from release to release. The library itself also works
with older compilers: the oldest one it is tested with is the `rust-version` in
`bladeworks/Cargo.toml`.

## The repository

```sh
git clone https://github.com/ldicocco/vectors-that-multiply.git
cd vectors-that-multiply/volume-1/code
cargo run --example ch01_first_product
```

The library and the examples depend on no other crates, so after the compiler is installed
no network is needed. Only the last two packages of the following table download others.

There is no single Cargo workspace. These directories are separate packages, and Cargo
commands are run inside them:

| Directory | What it is | Try |
|---|---|---|
| `bladeworks/` | the library | `cargo test`, `cargo doc --open` |
| `volume-1/code/` | the examples of this volume | `cargo run --example ch08_attitude` |
| `volume-2/code/` | the examples of Volume 2 | `cargo run --example ch15_pendulum` |
| `volume-3/code/` | the examples of Volume 3 | `cargo run --example ch06_polarization` |
| `volume-4/code/` | the examples of Volume 4 | `cargo run --example ch16_tour` |
| `figures/` | the program that draws the figures | `cargo run --release` |
| `volume-4/gpu/` | programs for the graphics card, with other crates | `cargo run --release` |
| `viewer/` | figures in three dimensions, with other crates | `cargo run --example rotor` |

## An editor

Any editor works. With Visual Studio Code, install the extension *rust-analyzer*, and open
the directory of the whole repository: its settings already tell the extension where the
packages are. It shows types as you type, which is helpful in this book. Hover over a
product, and you see whether it is a vector, a number plus an area, or something else.

## Working on the exercises

Exercises ask you to change an example or to write a new one. Put your own programs into
`volume-1/code/examples/`, for example as `my_ch04_rope.rs`. Cargo finds them without any
configuration:

```rust
use bladeworks::plane::Vector2;

fn main() {
    println!("{}", Vector2::E1 * Vector2::E2);
}
```

Tests for the library belong at the end of the module they test. Run one by a part of its
name with `cargo test associative`.

If you want to keep your changes and still receive corrections to the book, work on a branch
of your own: `git switch -c exercises`.

## Rebuilding the book

Only needed if you change the text or the figures. The tools are Python scripts and need
Python 3.11 or later, [pandoc](https://pandoc.org) 3, [Typst](https://typst.app) 0.13 or
later, and Graphviz:

```sh
python3 tools/run_examples.py          # every example against its recorded output
python3 tools/build_book.py check      # included files, formulas, references
python3 tools/build_book.py all        # figures, chapters, PDFs
```

## When something does not work

**"no example target named …"** You are in the wrong directory. The examples of Volume 1 run
in `volume-1/code/`.

**The compiler is downloaded again.** That happens once for each version named in a
`rust-toolchain.toml`.

**A last digit differs from the book.** Functions such as the sine may differ in the last
bit between operating systems. The examples print few enough digits to hide this. If you
find one that does not, please report it.
