# bladeworks

A geometric algebra library in Rust, built step by step in the book
[*Vectors That Multiply*](../README.md). It has no dependencies.

It is written to be read: clarity comes before speed, and every module names the
chapters that build it.

| Module | Contents | Built in |
|---|---|---|
| `plane` | vectors, bivectors and rotors of the plane | Volume 1, Chapters 2–6 |
| `space` | vectors, bivectors, trivectors and rotors of space | Volume 1, Chapters 7–9 |
| `blade` | basis blades as bit patterns | Volume 1, Chapter 10 |
| `algebra` | signatures, and algebras as types | Volume 1, Chapter 11 |
| `scalar`, `multivector` | general multivectors over any algebra | Volume 1, Chapters 12–13 |
| `subspace` | duality, meet and join, projection, reciprocal frames | Volume 1, Chapter 14 |
| `linear` | linear maps of vectors, areas and volumes; principal axes | Volume 1, Chapter 15 |
| `versor` | mirrors, exponentials and all the motions they make | Volume 1, Chapter 16 |
| `dual` | dual numbers: exact derivatives | Volume 1, Chapter 20 |
| `mechanics` | integrators, rigid bodies, phase space | Volume 2 |
| `approx`, `random` | support for tests and examples | Volume 1, Chapter 2 |

```rust
use bladeworks::plane::Vector2;

let a = Vector2::new(3.0, 0.0);
let b = Vector2::new(1.0, 2.0);

// The geometric product: a number (how parallel) plus an area (how perpendicular).
assert_eq!((a * b).to_string(), "3 + 6 e12");
```

Licensed under either the MIT license or the Apache License 2.0, at your option.
