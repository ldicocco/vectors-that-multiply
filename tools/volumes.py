"""The volumes of the course, and where each one keeps its files.

The course is one series in four volumes, and every volume has the same layout:

    volume-N/README.md          the volume's page: its contents (generated) and how to run it
    volume-N/book/OUTLINE.md    the volume's outline: the scope of every chapter
    volume-N/book/src/          chapter sources, part introductions and SUMMARY.md
    volume-N/book/chapters/     generated: one .md per chapter, code included
    volume-N/book/diagrams/     Graphviz sources of the concept diagrams
    volume-N/book/images/       rendered diagrams, and the figures drawn by figures/
    volume-N/book/Vectors-That-Multiply-Volume-N.pdf   generated: the whole volume
    volume-N/code/              the volume's examples (a Cargo package)

Outside the volumes, `bladeworks/` is the library that the whole course builds,
`figures/` draws the geometric figures with it, and `viewer/` shows it in 3D with Bevy.

Every tool takes `--volume N`; without it, it works on every volume. Paths inside a
volume's text (`code/examples/...`) are relative to the volume's directory; paths that
start with `bladeworks/`, `figures/` or `viewer/` are relative to the repository.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOOLS = ROOT / "tools"
LIBRARY = ROOT / "bladeworks"
FIGURES = ROOT / "figures"
VIEWER = ROOT / "viewer"

# Also in tools/typst/book.typ, which typesets them.
SERIES_TITLE = "Vectors That Multiply"
SERIES_SUBTITLE = "Geometric Algebra for Physics and Computer Science, Built Step by Step in Rust"
AUTHOR = "Luciano Di Cocco"


@dataclass(frozen=True)
class Volume:
    number: int
    title: str

    @property
    def name(self) -> str:
        return f"Volume {self.number}"

    @property
    def dir(self) -> Path:
        return ROOT / f"volume-{self.number}"

    @property
    def readme(self) -> Path:
        return self.dir / "README.md"

    @property
    def book(self) -> Path:
        return self.dir / "book"

    @property
    def src(self) -> Path:
        return self.book / "src"

    @property
    def chapters(self) -> Path:
        return self.book / "chapters"

    @property
    def images(self) -> Path:
        return self.book / "images"

    @property
    def diagrams(self) -> Path:
        return self.book / "diagrams"

    @property
    def build(self) -> Path:
        return self.book / ".build"

    @property
    def pdf(self) -> Path:
        return self.book / f"Vectors-That-Multiply-Volume-{self.number}.pdf"

    @property
    def code(self) -> Path:
        return self.dir / "code"

    @property
    def has_code(self) -> bool:
        return (self.code / "Cargo.toml").exists()

    @property
    def output(self) -> Path:
        """Snapshots of the examples' output, included by the book."""
        return self.code / "output"

    @property
    def compile_fail(self) -> Path:
        """Programs that must be rejected, with their diagnostics."""
        return self.code / "compile_fail"


VOLUMES = [
    Volume(1, "The Algebra of Space"),
    Volume(2, "Mechanics: Newton, Lagrange, Hamilton"),
    Volume(3, "Fields, Spacetime and Quanta"),
    Volume(4, "Geometric Computing"),
]


def get(number: int) -> Volume:
    for vol in VOLUMES:
        if vol.number == number:
            return vol
    raise SystemExit(f"there is no volume {number}")


def select(number: int | None) -> list[Volume]:
    """The volume given with `--volume`, or every volume."""
    return [get(number)] if number is not None else list(VOLUMES)


def containing(path: Path) -> Volume | None:
    """The volume whose directory contains `path`, if any."""
    path = path.resolve()
    for vol in VOLUMES:
        if path == vol.dir or vol.dir in path.parents:
            return vol
    return None


def add_argument(parser: argparse.ArgumentParser, help: str = "only this volume (default: every volume)") -> None:
    parser.add_argument("--volume", "-v", type=int, choices=[v.number for v in VOLUMES], help=help)
