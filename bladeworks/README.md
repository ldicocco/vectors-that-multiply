# bladeworks

A geometric algebra library in Rust, built step by step in the book
[*Vectors That Multiply*](https://github.com/ldicocco/vectors-that-multiply). It has no
dependencies.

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
| `pga2` | points, lines and motions of the plane | Volume 1, Chapter 17 |
| `pga3` | points, lines, planes and rigid motions of space | Volume 1, Chapter 18 |
| `cga3` | spheres, circles, scalings and inversions | Volume 1, Chapter 19 |
| `dual` | dual numbers: exact derivatives, roots | Volume 1, Chapter 20 |
| `calculus` | curvature, the vector derivative of fields, derivatives by multivectors | Volume 1, Chapter 21; Volume 2, Chapter 10; Volume 3, Chapter 1 |
| `table` | the signs of all products, computed by the compiler | Volume 1, Chapter 22 |
| `orbit` | orbits and attitudes of satellites; the square root of an orbit | Volume 1, Chapter 23; Volume 2, Chapters 5–6 |
| `mechanics` | integrators, rigid bodies, the phase plane | Volume 2, Chapters 3, 7, 15, 17, 18 |
| `screws` | velocity, momentum and force of a body that turns and flies | Volume 2, Chapter 8 |
| `lagrange` | equations of motion from a Lagrangian, for any coordinates | Volume 2, Chapter 9 |
| `modes` | the normal modes of small oscillations | Volume 2, Chapter 14 |
| `phase` | phase space with many degrees of freedom; brackets | Volume 2, Chapters 16, 18 |
| `satellite` | a satellite in the gradient of gravity | Volume 2, Chapter 20 |
| `grid` | fields on a grid, with a derivative whose square is exactly zero | Volume 3, Chapters 3, 7 |
| `fields` | electric and magnetic fields as one multivector | Volume 3, Chapters 4–5 |
| `spacetime` | events, observers, boosts, momentum, and charges in a field | Volume 3, Chapters 8–12 |
| `spinor` | spin, two-state systems, and the states of Dirac's electron | Volume 3, Chapters 13–15 |
| `rigid` | planes, lines, points and motors as types of their own | Volume 4, Chapter 2 |
| `sparse` | multivectors as lists of terms, for large algebras | Volume 4, Chapter 1 |
| `symbolic`, `generated` | products as formulas, and the code made from them | Volume 4, Chapter 3 |
| `batch` | many points at once | Volume 4, Chapter 4 |
| `exact` | signs that are always right | Volume 4, Chapter 5 |
| `camera` | cameras and rays | Volume 4, Chapter 6 |
| `mesh` | triangle meshes: area, volume, curvature, inside and outside | Volume 4, Chapter 7 |
| `path` | motions between poses, and along many of them | Volume 4, Chapter 8 |
| `linkage` | robot arms | Volume 4, Chapter 9 |
| `least_squares` | many equations with few unknowns | Volume 4, Chapters 9, 11, 12 |
| `fit` | the best rotation or motion between measured things | Volume 4, Chapter 10 |
| `round` | balls, distances and capsules | Volume 4, Chapter 11 |
| `adjust` | many unknowns at once, step by step | Volume 4, Chapter 12 |
| `tape` | slopes for many inputs, by walking backward | Volume 4, Chapter 13 |
| `qubit` | gates and registers | Volume 4, Chapter 14 |
| `strings` | Pauli strings, and states that they describe | Volume 4, Chapter 15 |
| `approx`, `random` | support for tests and examples | Volume 1, Chapter 2 |

```rust
use bladeworks::plane::Vector2;

let a = Vector2::new(3.0, 0.0);
let b = Vector2::new(1.0, 2.0);

// The geometric product: a number (how parallel) plus an area (how perpendicular).
assert_eq!((a * b).to_string(), "3 + 6 e12");
```

## Conventions

The literature does not agree on signs. This library uses the following ones everywhere:

- `*` is the geometric product. The outer product is a method, `wedge`, because the operator
  `^` binds more weakly than `+` in Rust.
- A positive angle turns `e1` toward `e2`. The rotor for the angle θ in the unit plane `B` is
  `e^(-θB/2)`, and it acts as `R x R̃`.
- `second * first` is the motion that does `first`, then `second`.
- `a × b = -I (a ∧ b)`, the usual right-handed cross product.
- The dual is `A I⁻¹`. In the projective algebras, `wedge` intersects and `vee` joins.
- Spacetime has the signature (+, -, -, -).

Angles are in radians. An operation that can fail returns an `Option`.

## Versions

The version is 0.1: the interface may still change. The changes are listed in
[CHANGELOG.md](https://github.com/ldicocco/vectors-that-multiply/blob/main/bladeworks/CHANGELOG.md).
The oldest compiler that the library is tested with is named in `Cargo.toml`.

Licensed under either the MIT license or the Apache License 2.0, at your option.
