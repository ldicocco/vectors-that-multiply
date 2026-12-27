#!/usr/bin/env python3
"""Build tool for the books of the course, one per volume.

Sub-commands (each takes `--volume N`; without it, every volume)
    check [FILES...]   validate includes, anchors, image links, TeX, headings and
                       "Chapter N" references (default: every book/src)
    md                 expand includes -> volume-N/book/chapters/NN-slug.md (numbered titles)
    diagrams           render volume-N/book/diagrams/*.dot -> volume-N/book/images/*.svg
    figures            draw the geometric figures (cargo run in figures/)
    pdf [--only SLUG]  the whole volume's PDF (pandoc -> Typst); with --only, a preview of
                       one chapter in volume-N/book/.build/ instead (not kept)
    readme             refresh the contents of each volume's README.md and the list of
                       volumes in the top-level README.md
    all                figures + diagrams + md + pdf + readme

Markdown sources live in volume-N/book/src and use mdBook-style includes:
    {{#include ../../code/examples/ch05_x.rs:anchor}}
    {{#include ../../../bladeworks/src/plane.rs:anchor}}
    {{#include ../../code/output/ch05_x.txt}}
    {{#include ../../code/output/ch05_x.txt:3:8}}   (`:3` is line 3 alone, `:3:` the rest)
Anchors are delimited by `// ANCHOR: name` and `// ANCHOR_END: name` lines.

A chapter whose source starts with the marker `> **Sketch.**` (in its first callout) is a
sketch: it is built like any other chapter, and the README lists it as a sketch.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
import textwrap
from dataclasses import dataclass
from pathlib import Path

import volumes
from volumes import ROOT, TOOLS, Volume

INCLUDE_RE = re.compile(r"\{\{#include\s+([^}\s]+)\s*\}\}")
ANCHOR_RE = re.compile(r"^\s*(?://|#|--|/\*|\(\*)\s*ANCHOR(_END)?:\s*([A-Za-z0-9_\-]+)")
HARNESS_RE = re.compile(r"^\s*//\s*harness:")
IMAGE_RE = re.compile(r"!\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
FENCE_RE = re.compile(r"^(\s*)(`{3,}|~{3,})(.*)$")
SKETCH_MARK = "> **Sketch.**"
CHAPTER_REF_RE = re.compile(
    r"(?:(Volume (\d+)),\s+)?\bChapters?\s+(\d+(?:(?:\s*,\s*|\s*–\s*|,?\s+(?:and|to|or)\s+)\d+)*)")
APPENDIX_REF_RE = re.compile(r"(?:(Volume (\d+)),\s+)?\bAppendix\s+([A-Z])\b")

# TeX that pandoc cannot convert to Typst, or that GitHub's MathJax does not render.
FORBIDDEN_TEX = {
    "\\begin{align": "one display block per line",
    "\\begin{aligned}": "one display block per line",
    "\\textsc": "\\textsf{...}",
    "\\bm{": "\\mathbf{...}",
    "\\boldsymbol": "\\mathbf{...}",
    "\\lrcorner": "\\rfloor",
}


# --------------------------------------------------------------------------------------
# Book structure
# --------------------------------------------------------------------------------------

@dataclass
class Entry:
    kind: str          # "preface" | "chapter" | "appendix" | "part"
    file: str | None   # source file name in book/src (None for parts)
    title: str         # part title, or fallback chapter title
    label: str = ""    # "1", "2", ..., "A", "B", ...
    part_intro: str | None = None  # source file for a part introduction page


def read_summary(vol: Volume) -> list[Entry]:
    """Parse a volume's SUMMARY.md (mdBook format) into an ordered list of entries."""
    summary = vol.src / "SUMMARY.md"
    if not summary.exists():
        return []
    entries: list[Entry] = []
    chapter_no = 0
    appendix_no = 0
    in_appendix = False
    for raw in summary.read_text().splitlines():
        line = raw.strip()
        if not line or line == "# Summary":
            continue
        m_part = re.match(r"^#\s+(.*)$", line)
        if m_part:
            title = m_part.group(1).strip()
            in_appendix = title.lower().startswith("appendi")
            entries.append(Entry("part", None, title))
            continue
        m_link = re.match(r"^(?:[-*]\s+)?\[(.*?)\]\((.*?)\)\s*$", line)
        if not m_link:
            continue
        title, file = m_link.group(1), m_link.group(2)
        if file.startswith("part-"):
            # Part introduction text attached to the preceding part heading.
            if entries and entries[-1].kind == "part":
                entries[-1].part_intro = file
            continue
        if not line.startswith(("-", "*")):
            entries.append(Entry("preface", file, title))
        elif in_appendix:
            label = chr(ord("A") + appendix_no)
            appendix_no += 1
            entries.append(Entry("appendix", file, title, label))
        else:
            chapter_no += 1
            entries.append(Entry("chapter", file, title, str(chapter_no)))
    return entries


def written(vol: Volume, entry: Entry) -> bool:
    """Does the entry have a source file (a chapter or a sketch of one)?"""
    return entry.file is not None and (vol.src / entry.file).exists()


def is_sketch(vol: Volume, entry: Entry) -> bool:
    return written(vol, entry) and SKETCH_MARK in (vol.src / entry.file).read_text()[:600]


# --------------------------------------------------------------------------------------
# Include expansion
# --------------------------------------------------------------------------------------

class IncludeError(Exception):
    pass


def extract(path: Path, selector: str | None) -> str:
    if not path.exists():
        raise IncludeError(f"included file not found: {path}")
    lines = path.read_text().splitlines()
    if selector is None:
        body = lines
    elif re.fullmatch(r"\d+|\d*:\d*", selector):
        # As in mdBook: `7` is line 7 alone, `7:` everything from there on.
        a, colon, b = selector.partition(":")
        first = int(a) if a else 1
        last = int(b) if b else len(lines) if colon else first
        if not 1 <= first <= last <= len(lines):
            raise IncludeError(f"lines {selector} are not in {path} ({len(lines)} lines)")
        body = lines[first - 1:last]
    else:
        body, inside, found = [], False, False
        for ln in lines:
            m = ANCHOR_RE.match(ln)
            if m and m.group(2) == selector:
                if m.group(1):  # END
                    inside = False
                else:
                    inside, found = True, True
                continue
            if inside:
                body.append(ln)
        if not found:
            raise IncludeError(f"anchor '{selector}' not found in {path}")
        if inside:
            raise IncludeError(f"anchor '{selector}' has no ANCHOR_END in {path}")
    body = [ln for ln in body if not ANCHOR_RE.match(ln) and not HARNESS_RE.match(ln)]
    # Trim leading/trailing blank lines, then dedent.
    while body and not body[0].strip():
        body.pop(0)
    while body and not body[-1].strip():
        body.pop()
    return textwrap.dedent("\n".join(body))


def expand_includes(md_path: Path, text: str) -> str:
    def repl(m: re.Match) -> str:
        spec = m.group(1)
        parts = spec.split(":", 1)
        file_part = parts[0]
        selector = parts[1] if len(parts) > 1 else None
        target = (md_path.parent / file_part).resolve()
        code = extract(target, selector)
        # A directive indented inside a list item: indent every included line
        # like the directive, or the fence ends after the first line.
        line_start = text.rfind("\n", 0, m.start()) + 1
        indent = text[line_start : m.start()]
        if indent and not indent.strip():
            code = "\n".join(
                (indent + line) if line.strip() and i else line
                for i, line in enumerate(code.split("\n"))
            )
        return code

    return INCLUDE_RE.sub(repl, text)


def normalize_fences(text: str) -> str:
    """`rust,ignore` / `rust,no_run` -> `rust`; `wesl` -> `wgsl` (for highlighters)."""
    out = []
    for ln in text.splitlines():
        m = FENCE_RE.match(ln)
        if m and m.group(3).strip():
            info = m.group(3).strip()
            lang = info.split(",")[0].split()[0]
            if lang == "wesl":
                lang = "wgsl"
            if lang in ("console", "shell", "bash", "zsh"):
                lang = "sh"
            ln = f"{m.group(1)}{m.group(2)}{lang}"
        out.append(ln)
    return "\n".join(out) + ("\n" if text.endswith("\n") else "")


# --------------------------------------------------------------------------------------
# check
# --------------------------------------------------------------------------------------

def check_file(vol: Volume, md: Path) -> list[str]:
    errors: list[str] = []
    name = md.relative_to(ROOT)
    text = md.read_text()
    for m in INCLUDE_RE.finditer(text):
        spec = m.group(1)
        parts = spec.split(":", 1)
        target = (md.parent / parts[0]).resolve()
        try:
            content = extract(target, parts[1] if len(parts) > 1 else None)
            if not content.strip():
                errors.append(f"{name}: include '{spec}' is empty")
        except IncludeError as e:
            errors.append(f"{name}: {e}")
    for m in IMAGE_RE.finditer(text):
        ref = m.group(1)
        if re.match(r"^[a-z]+://", ref):
            continue
        p = (md.parent / ref).resolve()
        if not p.exists():
            dot = vol.diagrams / (p.stem + ".dot")
            if p.suffix == ".svg" and dot.exists():
                continue  # rendered at build time
            errors.append(f"{name}: image not found: {ref}")
    prose = strip_code(text)
    for cmd, fix in FORBIDDEN_TEX.items():
        if cmd in prose:
            errors.append(f"{name}: unsupported TeX {cmd} (use {fix})")
    for h in re.findall(r"^#{5,} .*$", prose, re.M):
        errors.append(f"{name}: heading deeper than H4: {h[:60]!r}")
    if sum(1 for ln in prose.splitlines() if ln.strip() == "$$") % 2:
        errors.append(f"{name}: unbalanced display math (a '$$' line has no partner)")
    for m in re.finditer(r'"\$[^$\n]{1,40}', prose):
        errors.append(f"{name}: GitHub shows no formula right after a quotation mark: {m[0]!r}")
    errors += [f"{name}: {p}" for p in math_line_problems(prose)]
    errors += [f"{name}: {p}" for p in broken_line_problems(prose)]
    errors += [f"{name}: {p}" for p in reference_problems(vol, prose)]
    # Unbalanced fences
    fences = sum(1 for ln in text.splitlines() if FENCE_RE.match(ln))
    if fences % 2:
        errors.append(f"{name}: odd number of code fences ({fences})")
    if not re.search(r"^# ", text, re.M):
        errors.append(f"{name}: missing H1 title")
    if len(re.findall(r"^# ", strip_code(text), re.M)) > 1:
        errors.append(f"{name}: more than one H1 heading")
    return errors


def math_line_problems(prose: str) -> list[str]:
    """Lines of display math that Markdown reads as a list, a quote or a heading."""
    problems, inside = [], False
    for line in prose.splitlines():
        text = re.sub(r"^\s*(> ?)?", "", line).strip()
        if text == "$$":
            inside = not inside
        elif inside and re.match(r"[-+*]\s|\d+[.)]\s|[>#]|[-=]+$", text):
            problems.append(f"display math line starts like a list or heading: {text[:60]!r}")
    return problems


def broken_line_problems(prose: str) -> list[str]:
    """Lines inside a paragraph that begin like a list, because the text was wrapped there."""
    problems, in_text = [], False
    for line in prose.splitlines():
        text = re.sub(r"^> ?", "", line)
        item = re.match(r"\s*([-+*]|\d+[.)])\s", text)
        if in_text and item and not text.startswith("  "):
            problems.append(f"a wrapped line starts like a list: {text[:60]!r}")
        # Lines that continue a list item are indented, so a new item may follow them.
        in_text = bool(text.strip()) and not item and not text.startswith((" ", "#", "$$"))
    return problems


def reference_problems(vol: Volume, prose: str) -> list[str]:
    """References to chapters and appendices that no SUMMARY.md lists."""
    problems = []

    def labels(number: str | None, kind: str) -> set[str]:
        target = volumes.get(int(number)) if number else vol
        return {e.label for e in read_summary(target) if e.kind == kind}

    # In a callout, a reference can continue after a line break and `> `.
    prose = re.sub(r"\n> ?", "\n", prose)
    for m in CHAPTER_REF_RE.finditer(prose):
        known = labels(m.group(2), "chapter")
        if any(n not in known for n in re.findall(r"\d+", m.group(3))):
            problems.append(f"reference to a chapter that does not exist: {m.group(0)!r}")
    for m in APPENDIX_REF_RE.finditer(prose):
        if m.group(3) not in labels(m.group(2), "appendix"):
            problems.append(f"reference to an appendix that does not exist: {m.group(0)!r}")
    return problems


def strip_code(text: str) -> str:
    out, inside = [], False
    for ln in text.splitlines():
        if FENCE_RE.match(ln):
            inside = not inside
            continue
        if not inside:
            out.append(ln)
    return "\n".join(out)


def cmd_check(vols: list[Volume], files: list[str]) -> int:
    if files:
        paths = []
        for f in files:
            p = Path(f).resolve()
            vol = volumes.containing(p)
            if vol is None:
                raise SystemExit(f"{f} is not in a volume's directory")
            paths.append((vol, p))
    else:
        paths = [(vol, p) for vol in vols for p in sorted(vol.src.glob("*.md"))]
    errors: list[str] = []
    checked = 0
    for vol, p in paths:
        if p.name == "SUMMARY.md" or p.name.startswith("part-"):
            continue
        errors += check_file(vol, p)
        checked += 1
    for e in errors:
        print("error:", e)
    print(f"checked {checked} file(s): {len(errors)} error(s)")
    return 1 if errors else 0


# --------------------------------------------------------------------------------------
# md
# --------------------------------------------------------------------------------------

def numbered_title(entry: Entry, text: str) -> str:
    def fix(m: re.Match) -> str:
        title = m.group(1).strip()
        if entry.kind == "chapter":
            return f"# Chapter {entry.label} · {title}"
        if entry.kind == "appendix":
            return f"# Appendix {entry.label} · {title}"
        return f"# {title}"

    return re.sub(r"^# (.*)$", fix, text, count=1, flags=re.M)


def render_md(vol: Volume, entry: Entry) -> str:
    src = vol.src / entry.file
    text = src.read_text()
    text = expand_includes(src, text)
    text = normalize_fences(text)
    return numbered_title(entry, text)


# GitHub's Markdown treats a backslash before punctuation as an escape, also inside
# formulas: `\,` arrives at MathJax as a comma. These commands mean the same in letters.
GITHUB_TEX = {r"\,": r"\thinspace ", r"\;": r"\enspace ", r"\!": r"\negthinspace ", r"\\": r"\cr "}
SPAN_RE = re.compile(r"(?P<code>(`+).+?(?<!`)\2(?!`))|(?P<display>\$\$.*?\$\$)|(?P<inline>\$[^$]+?\$)", re.S)


def github_math(text: str) -> str:
    """Rewrites the formulas of a chapter so that GitHub shows them correctly."""

    def rewrite(m: re.Match) -> str:
        if m["code"]:
            return m[0]
        tex = re.sub(r"\\[^A-Za-z\s]", lambda c: GITHUB_TEX.get(c[0], c[0]), m[0])
        if m["display"]:
            return tex
        # `}_{` can begin or end emphasis; after a space it can only begin it, so that no
        # pair is ever found. Inline formulas must also stay on one line.
        tex = re.sub(r"(?<=\S)_(?=[^A-Za-z0-9])", " _", tex)
        # Two stars in a paragraph, as in `$A^*$ … $B^*$`, are emphasis as well.
        tex = re.sub(r"\*(?=([A-Za-z])?)", lambda c: r"\ast " if c[1] else r"\ast", tex)
        return re.sub(r"\s*\n\s*(> ?)?", " ", tex)

    parts, prose, inside = [], [], False
    for line in text.splitlines(keepends=True):
        fence = bool(FENCE_RE.match(line))
        if fence and not inside:
            parts.append(SPAN_RE.sub(rewrite, "".join(prose)))
            prose = []
        (parts if fence or inside else prose).append(line)
        inside ^= fence
    parts.append(SPAN_RE.sub(rewrite, "".join(prose)))
    return "".join(parts)


def cmd_md(vol: Volume) -> int:
    n = 0
    for e in read_summary(vol):
        if e.kind == "part" or not written(vol, e):
            continue
        vol.chapters.mkdir(parents=True, exist_ok=True)
        (vol.chapters / Path(e.file).name).write_text(github_math(render_md(vol, e)))
        n += 1
    print(f"wrote {n} chapter file(s) to {vol.chapters.relative_to(ROOT)}")
    return 0


# --------------------------------------------------------------------------------------
# diagrams
# --------------------------------------------------------------------------------------

# One font with Latin, Greek and math symbols: the PDF's SVG renderer uses a single font
# per label. The sources keep `fontname="Helvetica"`; the substitution happens here.
DIAGRAM_FONT = "STIX Two Math"


def cmd_figures() -> int:
    """Draw every geometric figure with the library itself (deterministic SVGs)."""
    return subprocess.run(["cargo", "run", "--quiet", "--release"], cwd=volumes.FIGURES).returncode


def cmd_diagrams(vol: Volume) -> int:
    n = 0
    for dot in sorted(vol.diagrams.glob("*.dot")):
        vol.images.mkdir(parents=True, exist_ok=True)
        svg = vol.images / (dot.stem + ".svg")
        if svg.exists() and svg.stat().st_mtime >= dot.stat().st_mtime:
            continue
        source = re.sub(r'fontname\s*=\s*"[^"]*"', f'fontname="{DIAGRAM_FONT}"', dot.read_text())
        res = subprocess.run(["dot", "-Tsvg"], input=source, capture_output=True, text=True)
        if res.returncode != 0:
            raise SystemExit(f"dot failed on {dot.name}:\n{res.stderr}")
        svg.write_text(res.stdout.replace(
            f'font-family="{DIAGRAM_FONT}"', f'font-family="{DIAGRAM_FONT},serif"'))
        n += 1
    print(f"{vol.name}: rendered {n} diagram(s)")
    return 0


# --------------------------------------------------------------------------------------
# readme
# --------------------------------------------------------------------------------------

TOC_START, TOC_END = "<!-- toc:start -->", "<!-- toc:end -->"
VOLUMES_START, VOLUMES_END = "<!-- volumes:start -->", "<!-- volumes:end -->"


def replace_block(path: Path, start: str, end: str, lines: list[str]) -> None:
    block = start + "\n" + "\n".join(lines).strip("\n") + "\n" + end
    text = path.read_text()
    a, b = text.index(start), text.index(end) + len(end)
    path.write_text(text[:a] + block + text[b:])


def volume_toc(vol: Volume) -> list[str]:
    """The contents of one volume, with links relative to its README."""
    lines = []
    for e in read_summary(vol):
        if e.kind == "part":
            lines.append(f"\n**{e.title}**\n")
            lines.append("| | Chapter |")
            lines.append("|---|---|")
            continue
        md = f"book/chapters/{Path(e.file).name}"
        title = f"[{e.title}]({md})" if written(vol, e) else f"{e.title} (planned)"
        if is_sketch(vol, e):
            title += " *(sketch)*"
        if e.kind == "preface":
            lines.append(f"{title}\n")
        else:
            lines.append(f"| {e.label} | {title} |")
    return lines


def volume_status(vol: Volume) -> str:
    entries = [e for e in read_summary(vol) if e.kind in ("chapter", "appendix")]

    def count(kind: str, noun: str) -> str:
        of_kind = [e for e in entries if e.kind == kind]
        done = sum(written(vol, e) and not is_sketch(vol, e) for e in of_kind)
        if not of_kind:
            return ""
        if done == len(of_kind):
            return f"{len(of_kind)} {noun}"
        return f"{done} of {len(of_kind)} {noun} written"

    return ", ".join(filter(None, [count("chapter", "chapters"), count("appendix", "appendices")]))


def volumes_table() -> list[str]:
    """One row per volume, with links relative to the top-level README."""
    lines = ["| Volume | Title | Contents | Read |", "|---|---|---|---|"]
    for vol in volumes.VOLUMES:
        here = vol.dir.relative_to(ROOT)
        read = []
        if vol.pdf.exists():
            read.append(f"[PDF]({vol.pdf.relative_to(ROOT)})")
        if any(written(vol, e) for e in read_summary(vol) if e.kind != "part"):
            read.append(f"[chapters]({here}/README.md#contents)")
        lines.append(
            f"| [{vol.number}]({here}/README.md) | {vol.title} | {volume_status(vol)} | {' · '.join(read)} |"
        )
    return lines


def cmd_readme(vols: list[Volume]) -> int:
    for vol in vols:
        replace_block(vol.readme, TOC_START, TOC_END, volume_toc(vol))
        print(f"updated {vol.readme.relative_to(ROOT)}")
    replace_block(ROOT / "README.md", VOLUMES_START, VOLUMES_END, volumes_table())
    print("updated README.md")
    return 0


# --------------------------------------------------------------------------------------
# main
# --------------------------------------------------------------------------------------

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("check")
    c.add_argument("files", nargs="*")
    volumes.add_argument(c)
    volumes.add_argument(sub.add_parser("md"))
    volumes.add_argument(sub.add_parser("diagrams"))
    volumes.add_argument(sub.add_parser("figures"))
    p = sub.add_parser("pdf")
    p.add_argument("--only", help="preview only the chapter whose file name starts with this")
    volumes.add_argument(p)
    volumes.add_argument(sub.add_parser("all"))
    volumes.add_argument(sub.add_parser("readme"))
    a = ap.parse_args()
    vols = volumes.select(a.volume)
    if a.cmd == "figures":
        return cmd_figures()
    if a.cmd == "readme":
        return cmd_readme(vols)
    if a.cmd == "check":
        return cmd_check(vols, a.files)
    if a.cmd == "md":
        return max(cmd_md(vol) for vol in vols)
    if a.cmd == "diagrams":
        return max(cmd_diagrams(vol) for vol in vols)
    if a.cmd in ("pdf", "all"):
        sys.path.insert(0, str(TOOLS))
        import pdf_build
        status = 0
        if a.cmd == "all":
            if cmd_figures():
                return 1
            for vol in vols:
                cmd_diagrams(vol)
                cmd_md(vol)
            for vol in vols:
                status |= pdf_build.build(vol, read_summary(vol))
            cmd_readme(vols)  # last, because it links the PDFs that exist
            return status
        for vol in vols:
            status |= pdf_build.build(vol, read_summary(vol), only=a.only)
        return status
    return 1


if __name__ == "__main__":
    sys.exit(main())
