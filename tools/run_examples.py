#!/usr/bin/env python3
"""Verify every program of the course.

    tools/run_examples.py                    every volume
    tools/run_examples.py --volume 1         one volume
    tools/run_examples.py --only ch05        one chapter (or any name prefix)
    tools/run_examples.py --bless            rewrite the snapshots from the current output

Two kinds of programs are checked:

volume-N/code/examples/chNN_*.rs
    // harness: run [timeout=SECONDS]   must exit with code 0; its standard output is
                                        compared with volume-N/code/output/<name>.txt
volume-N/code/compile_fail/chNN_*.rs
    // harness: compile-fail E0308      must be rejected with these error codes; the
                                        diagnostics are compared with <name>.stderr

A volume's examples are compiled with one `cargo build`, and the programs then run in
parallel. Compiler warnings count as failures.
"""

from __future__ import annotations

import argparse
import difflib
import os
import re
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path

import volumes
from volumes import LIBRARY, ROOT, Volume

HARNESS_RE = re.compile(r"^//\s*harness:\s*(\S+)\s*(.*)$")
TRAILER_RE = re.compile(
    r"^(error: aborting due to .*|For more information about (this|an) error.*|"
    r"Some errors have detailed explanations.*)$")
ENV = {**os.environ, "CARGO_TERM_COLOR": "never"}


@dataclass
class Result:
    kind: str
    name: str
    problem: str = ""
    seconds: float = 0.0


def run(cmd: list[str], cwd: Path, **options) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, env=ENV, **options)


def directive(path: Path) -> tuple[str, list[str]]:
    match = HARNESS_RE.match(path.read_text().split("\n", 1)[0])
    return (match.group(1), match.group(2).split()) if match else ("", [])


def compare(snapshot: Path, actual: str, bless: bool) -> str:
    """The problem with an output, or an empty string."""
    if bless:
        snapshot.parent.mkdir(parents=True, exist_ok=True)
        snapshot.write_text(actual)
        return ""
    if not snapshot.exists():
        return f"no snapshot {snapshot.relative_to(ROOT)} (run with --bless)"
    expected = snapshot.read_text()
    if expected == actual:
        return ""
    lines = difflib.unified_diff(expected.splitlines(), actual.splitlines(),
                                 "snapshot", "actual", lineterm="", n=1)
    return "\n".join(list(lines)[:30])


def run_example(vol: Volume, path: Path, bless: bool) -> Result:
    start = time.time()
    name = path.stem
    mode, options = directive(path)
    if mode != "run":
        return Result("example", name, "line 1 must be '// harness: run'")
    timeout = next((float(o[8:]) for o in options if o.startswith("timeout=")), 60.0)
    try:
        done = run([str(vol.code / "target" / "debug" / "examples" / name)], vol.code, timeout=timeout)
    except subprocess.TimeoutExpired:
        return Result("example", name, f"timed out after {timeout:.0f} s", timeout)
    if done.returncode:
        problem = f"exit code {done.returncode}\n{done.stdout[-1500:]}{done.stderr[-1500:]}"
    else:
        problem = compare(vol.output / f"{name}.txt", done.stdout, bless)
    return Result("example", name, problem, time.time() - start)


def run_compile_fail(vol: Volume, path: Path, bless: bool) -> Result:
    start = time.time()
    mode, codes = directive(path)
    if mode != "compile-fail" or not codes:
        return Result("compile-fail", path.stem, "line 1 must be '// harness: compile-fail E0xxx'")
    library = LIBRARY / "target" / "debug" / "libbladeworks.rlib"
    with tempfile.TemporaryDirectory() as tmp:
        done = run(["rustc", "--edition", "2024", "--crate-type", "lib", "--emit=metadata",
                    "--color", "never", "-A", "warnings", "--out-dir", tmp,
                    "--extern", f"bladeworks={library}",
                    # Paths in diagnostics must not depend on the machine.
                    "--remap-path-prefix", f"{ROOT}/=", str(path.relative_to(vol.code))], vol.code)
    missing = [code for code in codes if f"error[{code}]" not in done.stderr]
    if done.returncode == 0:
        problem = "compiled, but must be rejected"
    elif missing:
        problem = f"expected {', '.join(missing)}; got:\n{done.stderr[-2000:]}"
    else:
        text = done.stderr.replace(f"{ROOT}/", "")
        lines = [ln.rstrip() for ln in text.splitlines() if not TRAILER_RE.match(ln)]
        problem = compare(path.with_suffix(".stderr"), "\n".join(lines).rstrip() + "\n", bless)
    return Result("compile-fail", path.stem, problem, time.time() - start)


def orphans(vol: Volume) -> list[Result]:
    """Snapshots left behind by a renamed or deleted program."""
    pairs = [(vol.output, "*.txt", vol.code / "examples"),
             (vol.compile_fail, "*.stderr", vol.compile_fail)]
    return [Result("snapshot", snap.name, "no program produces this snapshot; delete it")
            for folder, pattern, programs in pairs
            for snap in sorted(folder.glob(pattern))
            if not (programs / f"{snap.stem}.rs").exists()]


def report(result: Result) -> None:
    print(f"{'FAIL' if result.problem else 'ok  '} {result.kind:<13}{result.name:<34}{result.seconds:6.2f}s")
    if result.problem:
        print("     " + result.problem.replace("\n", "\n     "))


def check_volume(vol: Volume, only: str, bless: bool) -> list[Result]:
    if not vol.has_code:
        return []
    print(f"{vol.name}")
    built = run(["cargo", "build", "--quiet", "--examples"], vol.code)
    library = run(["cargo", "build", "--quiet"], LIBRARY)
    if built.returncode or built.stderr.strip() or library.returncode:
        results = [Result("build", vol.name, (built.stderr + library.stderr)[-4000:])]
    else:
        examples = [p for p in sorted((vol.code / "examples").glob("*.rs")) if p.stem.startswith(only)]
        rejected = [p for p in sorted(vol.compile_fail.glob("*.rs")) if p.stem.startswith(only)]
        with ThreadPoolExecutor() as pool:
            results = list(pool.map(lambda p: run_example(vol, p, bless), examples))
            results += pool.map(lambda p: run_compile_fail(vol, p, bless), rejected)
        if not only:
            results += orphans(vol)
    for result in results:
        report(result)
    return results


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    volumes.add_argument(parser)
    parser.add_argument("--only", default="", help="only programs whose name starts with this")
    parser.add_argument("--bless", action="store_true", help="rewrite the snapshots")
    args = parser.parse_args()
    results = [r for vol in volumes.select(args.volume) for r in check_volume(vol, args.only, args.bless)]
    failed = sum(bool(r.problem) for r in results)
    print(f"\n{len(results) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
