# Authoring guide — *Vectors That Multiply*

The conventions the course is written with, in all four volumes. Each volume's
`book/OUTLINE.md` defines the scope of its chapters. The README explains how to build the
books and run the code.

## 1. The reader and the tone

- The reader knows mathematics and physics from the **end of high school** and **very basic
  linear algebra**. Do not assume determinants beyond 2×2, partial derivatives, complex
  numbers beyond the name, or any Lagrangian mechanics. Appendix D of Volume 1 refreshes the
  rest; point to it instead of apologizing.
- The reader uses **Rust** but is not an expert. Explain associated types, macros by example,
  zero-sized types, and similar features where they first appear.
- **Three forms of every idea:** the *picture* (what it means geometrically), the *algebra*
  (definition, rules, a proof short enough to follow) and the *code* (Rust that implements
  it, a test that checks it). Not every section needs all three; every chapter does.
- **At work:** every chapter uses its idea in physics, and in computer science where that is
  natural. No games: laboratories, surveying, satellites, optics, circuits, robots.
- **Why before how.** Say what problem a definition solves before giving it. Prefer one
  example worked out completely to three sketched ones.
- **Be honest about limits.** Geometric algebra has enthusiasts; this course is for readers
  who want to know what it does better, what it does equally well, and what other tools do
  better. Never call an equivalent formulation a new result.
- Voice: clear, friendly, precise, second person ("you"; "we" for what we do together),
  American spelling. No hype, no filler, no emojis, no HTML.

## 2. Accuracy

1. Every Rust snippet that claims to be working code is **included from a file that
   compiles** (`{{#include}}`). Anything else uses the fence `rust,ignore`, and the text says
   that it is not compiled.
2. Every output shown is included from a **snapshot** in `code/output/`, and every diagnostic
   from a `.stderr` snapshot in `code/compile_fail/`. `tools/run_examples.py --bless` writes
   them from real runs.
3. Every formula that the library implements has a **test**. When a chapter proves something
   by hand, say where the test is.
4. Cite only works you are sure of (author, title, year). No invented page numbers or links.
5. If something cannot be made to work, simplify it or explain the limitation.

## 3. Where things go

```text
bladeworks/src/                      the library; anchors mark what the book shows
volume-N/book/src/NN-slug.md         chapter sources (file names from SUMMARY.md)
volume-N/book/diagrams/chNN-*.dot    Graphviz sources of concept diagrams
volume-N/book/images/chNN-*.svg      rendered diagrams, and figures drawn by figures/
volume-N/code/examples/chNN_*.rs     runnable examples
volume-N/code/compile_fail/chNN_*.rs programs that must be rejected (+ .stderr)
volume-N/code/output/chNN_*.txt      snapshots of the examples' output
figures/src/                         the program that draws the geometric figures
viewer/                              interactive 3D views with Bevy, a workspace of its own
```

`volume-N/book/chapters/`, the PDFs, the images and the contents in the READMEs are generated.

- `bladeworks` has **no dependencies**, and neither have the examples in
  `volume-N/code/`. The programs for the graphics card are in a package of their own,
  `volume-4/gpu/`.
- **Only `viewer/` depends on Bevy.** No chapter needs the viewer to be understood: a view
  is an invitation ("turn it yourself"), never the only place where something is shown.
- Later chapters extend the library; they do not rewrite what an earlier chapter shows. If
  code that a chapter includes must change, reread that chapter.

## 4. Markdown format

GitHub-flavored Markdown, one H1 without a chapter number (the build adds it), H2–H4 below.

```markdown
# Oriented Area

Opening: one to three paragraphs of motivation.

**In this chapter you will learn:**

- 4 to 6 bullets

## First section
...
## At work: <physics or computer science example>
## Common confusions            <- optional
## Summary                      <- bullet list
## Exercises                    <- 4 to 6, numbered, each with a "*Hint:* ..." line; mix
                                   pen and paper with Rust
```

- **Length:** about 2,500 to 5,000 words of prose per chapter.
- Include code with a path relative to the Markdown file:
  `{{#include ../../code/examples/ch03_land_survey.rs:area}}` or
  `{{#include ../../../bladeworks/src/plane.rs:bivector}}`.
- Callouts, sparingly: `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`.
- Figures: an image alone in its paragraph; the alt text is the caption, a full sentence.
- Other volumes: always "Volume 2, Chapter 11". The build checks chapter references.

### Mathematics

TeX between dollars, readable both on GitHub (MathJax) and in the PDF (pandoc → Typst).
Display math has `$$` on lines of its own. No `aligned`, `align` or `\boldsymbol`: write one
display block per line of a calculation.

GitHub's Markdown interferes with formulas. The build repairs `\,`, `*` and line breaks
inside `$…$` for `book/chapters/`. You must avoid the rest, and `check` finds most of it: a formula
right after a quotation mark, a formula inside `*emphasis*`, and a line of display math that
begins with `+ `, `- ` or a number and a period. Text has the same trap: a
sentence that ends in "is 1." must not be wrapped before the number, or the rest becomes a list.

| Object | Written | Example |
|---|---|---|
| number | italic lower case, Greek | $s$, $\theta$ |
| vector | bold lower case | $\mathbf{a}$ |
| basis vector | $\mathbf{e}_1$; products $\mathbf{e}_{12}$ | |
| bivector, rotor, general multivector | italic capital | $B$, $R$, $M$ |
| unit volume of the algebra at hand | $I$ | $I = \mathbf{e}_{12}$ in the plane |
| geometric product | nothing between the factors | $\mathbf{a}\mathbf{b}$ |
| outer product, contraction, commutator product | $\wedge$, $\rfloor$, $\times$ between bivectors | |
| reverse | $\widetilde{R}$ | |
| part of grade $k$ | $\langle M \rangle_k$, $\langle M \rangle$ for $k = 0$ | |
| dual, complement | $A^* = A\,I^{-1}$, $\overline{A}$ with $A \wedge \overline{A} = I$ | |
| meet | $A \vee B = B^* \rfloor A$ | `vee` |
| linear map, adjoint | $F$, $\overline{F}$ | |
| versor | $V$; acts by $V M V^{-1}$, with $\widehat{M}$ if odd | |
| algebra | $\mathcal{G}(p,q,r)$ | |

Volume 3 writes spacetime vectors in plain italics ($x$, $p$), and says so.

**Conventions that must not vary:** a positive angle turns $\mathbf{e}_1$ toward
$\mathbf{e}_2$; rotors are $R = e^{-\theta B/2}$ and act as $R\,\mathbf{x}\,\widetilde{R}$;
$R_2 R_1$ does $R_1$ first; the cross product is $\mathbf{a} \times \mathbf{b} = -I(\mathbf{a}
\wedge \mathbf{b})$; between bivectors $A \times B = \frac12(AB - BA)$, which is *minus* the
plane of the cross product; spacetime has signature $(+,-,-,-)$.

## 5. Code

- Line 1 of an example is the harness directive, `// harness: run`, then a doc comment with
  the command to run it. Examples exit by themselves within seconds, are deterministic and
  print at most about 40 lines. Print floating-point numbers with a fixed precision.
- Line 1 of a program that must be rejected: `// harness: compile-fail E0308`. It may use
  `bladeworks`.
- **Idiomatic Rust:** standard traits over look-alike methods (`From`, `Display`,
  `FromIterator`, operator traits); iterators over index loops, unless the index arithmetic
  is the lesson; `Option` for operations that can fail (the inverse of zero), not `NaN` and
  not a panic; private fields for types with an invariant (`Rotor3`); lossless conversions
  over `as`; parameter structs over long argument lists.
- **Operators:** `*` is the geometric product. The outer product is `wedge`, not `^`: in Rust
  `^` binds more weakly than `+`, so `a ^ b + c` would silently mean `a ^ (b + c)`.
- `cargo fmt`, and no warnings from `cargo clippy --all-targets`.

## 6. Figures and views

- Geometric figures are drawn by `figures/`, with the library itself, as deterministic SVG:
  `python3 tools/build_book.py figures`. Coordinates are rounded, so CI can compare them.
- Graphviz is for concept diagrams only. Colors: vector `#1d4ed8`, bivector `#15803d`,
  trivector `#7e22ce`, rotor or motion `#c2410c`, neutral `#475569`.

## 7. Sketches

A chapter that is not written yet has a sketch under its final file name, so that the
volume's PDF and contents are complete. It contains, in this order:

1. The card, a callout that starts with the marker the build looks for:

   ```markdown
   > [!NOTE]
   > **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 4 and 6.
   > *Library:* `plane`. *Programs:* `ch14_x` (headless).
   ```

2. An opening of one to three paragraphs of draft prose, meant to survive.
3. "In this chapter you will learn", as in a finished chapter.
4. The sections (`##`) in order, each with the key formula where it is known, and what it
   will say: draft prose or a short list.
5. `## At work`: the programs and what they show.
6. `## Open questions`: what to verify before writing, and the risks.

A sketch has no code that claims to compile, and between about 400 and 900 words. A formula
in a sketch is a promise: check it, or mark it "(check)".

## 8. Checklist

1. `python3 tools/run_examples.py --volume N` passes; new snapshots were read before blessing.
2. `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` in `bladeworks/`.
3. `python3 tools/build_book.py check` passes; `all` was run; the PDF was looked at.
4. Notation and signs follow section 4.
