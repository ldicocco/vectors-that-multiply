# Contributing

Corrections and questions are welcome as GitHub issues. The most useful reports are:

- **a mistake**: a wrong sign, a step in a proof that does not follow, an output that your
  machine does not reproduce;
- **a passage that does not explain**: say where you got lost, and what you expected;
- **a claim that is too strong**: if another formalism does something as well or better, the
  text should say so.

Name the volume, the chapter and the section, or the file.

## Pull requests

- Edit the sources in `volume-N/book/src/`, never the generated files in `chapters/`,
  `images/` or the PDFs.
- `tools/AUTHORING.md` has the conventions: notation, signs, code style, sketches.
- Before you open a pull request:

  ```sh
  python3 tools/build_book.py check
  python3 tools/run_examples.py
  cd bladeworks && cargo test && cargo clippy --all-targets && cargo fmt --check
  ```

- Chapters marked as sketches are planned by the author. Please open an issue before you
  write one.

By contributing you agree that your code is licensed under MIT or Apache-2.0, and your text
under CC BY-NC-SA 4.0, like the rest of the repository.
