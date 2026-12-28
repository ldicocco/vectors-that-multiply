# The Library at a Glance

This appendix is a map of `bladeworks`. The full documentation of every item is a command
away: `cargo doc --open` in the directory `bladeworks/`.

## Modules

| Module | Contents | Chapters |
|---|---|---|
| `plane` | `Vector2`, `Bivector2`, `Even2`, `Rotor2`, `polygon_area` | 2 to 6 |
| `space` | `Vector3`, `Bivector3`, `Trivector3`, `Even3`, `Odd3`, `Rotor3` | 7 to 9 |
| `blade` | `Blade`: a basis blade as a bit pattern | 10 |
| `algebra` | the trait `Algebra`, the macro `algebra!`, `G2`, `G3`, `Pga2`, `Pga3`, `Sta`, `Cga3` | 11 |
| `multivector` | `Multivector<A, T>`, the general engine | 12, 13 |
| `scalar` | the traits `Scalar` and `Real` | 12, 20 |
| `subspace` | `dual`, `complement`, `vee`, `inverse`, `along`, `join`, `meet`, `reciprocal_frame` | 14 |
| `linear` | `LinearMap`, `PrincipalAxes` | 15 |
| `versor` | `Versor`, and `exp` for multivectors | 16 |
| `pga2` | points, lines and motions of the plane, for `Multivector<Pga2>` and `Versor<Pga2>` | 17 |
| `pga3` | the same for space, with planes, and `Screw` | 18 |
| `cga3` | spheres, circles, scalings, inversions, for `Multivector<Cga3>` and `Versor<Cga3>` | 19 |
| `dual` | `Dual`, `derivative`, `gradient`, `find_root` | 20 |
| `calculus` | `Moment`, `derivative_along`, `vector_derivative` | 21 |
| `table` | the signs of all products as a constant | 22 |
| `orbit` | `Orbit`, `State`, `aim` | 23 |
| `mechanics` | time steps, `Inertia`, `RigidBody` | Volume 2 |
| `screws`, `lagrange`, `modes`, `phase`, `satellite` | mechanics with motors, Lagrangians, Hamiltonians | Volume 2 |
| `grid`, `fields`, `spacetime`, `spinor` | fields on a grid, electromagnetism, relativity, spin | Volume 3 |
| `rigid`, `camera`, `mesh`, `path`, `linkage` | planes, lines, points and motors as types; images, surfaces, robot arms | Volume 4 |
| `fit`, `round`, `least_squares`, `adjust`, `tape` | poses, distances, and optimization | Volume 4 |
| `sparse`, `symbolic`, `generated`, `batch`, `exact` | other engines: large, generated, fast, exact | Volume 4 |
| `qubit`, `strings` | qubits, and rows of bits that multiply | Volume 4 |
| `approx` | the trait `Approx`, the macro `assert_close!` | 2 |
| `random` | `Random`: reproducible random numbers for tests | 2 |

`Algebra`, `Approx`, `Blade`, `Dual`, `LinearMap`, `Multivector`, `Real`, `Scalar` and
`Versor` can also be imported directly from `bladeworks`.

## Which type is it?

The types of the plane and of space record in their name what an element contains. The
operator `*` chooses the result:

| Left | Right | Result in the plane | Result in space |
|---|---|---|---|
| vector | vector | `Even2` | `Even3` |
| even | vector | `Vector2` | `Odd3` |
| vector | even | `Vector2` | `Odd3` |
| even | even | `Even2` | `Even3` |
| vector | bivector | `Vector2` | `Odd3` |
| rotor | rotor | `Rotor2` | `Rotor3` |

An odd element of space has two parts, a vector and a volume, and they are the fields
`vector` and `trivector` of `Odd3`. If you know that one of them is zero, take the other:
`(a * b * a).vector`.

## A tour

The program `code/examples/appf_tour.rs` uses the most important functions once. First, the
plane:

```rust
{{#include ../../code/examples/appf_tour.rs:plane}}
```

```text
{{#include ../../code/output/appf_tour.txt:1:6}}
```

Space:

```rust
{{#include ../../code/examples/appf_tour.rs:space}}
```

```text
{{#include ../../code/output/appf_tour.txt:8:14}}
```

The engine, with whole numbers and with another algebra:

```rust
{{#include ../../code/examples/appf_tour.rs:engine}}
```

```text
{{#include ../../code/output/appf_tour.txt:16:20}}
```

A derivative:

```rust
{{#include ../../code/examples/appf_tour.rs:dual}}
```

```text
{{#include ../../code/output/appf_tour.txt:22:22}}
```

And geometry with the engine:

```rust
{{#include ../../code/examples/appf_tour.rs:geometry}}
```

```text
{{#include ../../code/output/appf_tour.txt:24:28}}
```

Points, planes and motions of space, and two spheres:

```rust
{{#include ../../code/examples/appf_tour.rs:places}}
```

```text
{{#include ../../code/output/appf_tour.txt:30:34}}
```

## Conventions of the code

- **`Option` for what can fail.** `inverse`, `normalized`, `along`, `reflect`, `Rotor3::new`
  and `Rotor3::between` return `None` where the mathematics has no answer, usually for a
  zero vector.
- **Elements are `Copy`.** Vectors, rotors, multivectors and versors behave like numbers,
  and their methods take `self`. A `LinearMap` stores a list and is passed by reference.
- **Public fields where every value is valid,** as in `Vector3`. Private fields where not,
  as in `Rotor3`.
- **`Display` for people, `Debug` for programmers.** `{}` prints `3 e1 + 2 e12`, and `{:.2}`
  sets the number of decimals.
- **Name the algebra.** `Pga3` and `Cga3` both have a function `plane`. Write
  `Multivector::<Pga3>::plane`, or define a type alias.
- **No unsafe code** and no dependencies.

## From one type to another

| From | To | How |
|---|---|---|
| angle | `Rotor2` | `Rotor2::new(angle)` |
| plane and angle | `Rotor3` | `Rotor3::new(plane, angle)` |
| bivector whose size is the angle | `Rotor3` | `Rotor3::exp(turn)`, and back with `log` |
| vector | its perpendicular plane | `v.plane()`, and back with `dual` |
| `Rotor3` | matrix, quaternion | `to_matrix()`, `to_quaternion()` |
| quaternion `[w, x, y, z]` | `Rotor3` | `Rotor3::from_quaternion(q)` |
| any type of `plane` or `space`, except rotors | `Multivector` | `Multivector::from(value)` |
| normal vector | `Versor` | `Versor::mirror(normal)` |
| bivector of any algebra | `Versor` | `Versor::exp(turn)` |
| `Rotor3` | `Versor<G3>` | `Versor::from(rotor)` |
| `Versor` | `LinearMap`, `Multivector` | `LinearMap::from(versor)`, `Multivector::from(versor)` |
| `LinearMap` that keeps lengths | `Versor` | `Versor::from_map(&map)` |
| `Rotor2`, `Rotor3` | `Even2`, `Even3` | `Even3::from(rotor)`, and then as above |
| `Rotor3` | `Versor<Pga3>`, `Versor<Cga3>` | `Versor::from(rotor)` |
| vector | translation | `Versor::<Pga3>::translation(v)` |
| `Versor<Pga3>` | matrix, `Screw` | `to_matrix()`, `Screw::of(motor)`; back with `from_matrix(rows)`, `Versor::from(screw)` |
| `Vector2`, `Vector3` | array, point | `<[f64; 3]>::from(v)`, `Multivector::<Pga3>::point(v)` |
| point | array | `point.position()` |
| `f64` | `Dual` | `Dual::variable(x)`, `Dual::from(x)` for a constant |
