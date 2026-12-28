# Changelog

The changes that matter to users of `bladeworks`. While the version begins with 0, a change of
its second number may break code that uses the library, and a change of the third may not.

## 0.1.0 (2026-12-28)

The first version on crates.io. *Changed* lists what was different while the book was being
written.

### Added

- Points, lines, planes and rigid motions: `pga2`, `pga3`.
- Spheres, circles, scalings and inversions: `cga3`.
- Curvature and the vector derivative: `calculus`.
- Orbits and attitudes: `orbit`, with `Root`, the square root of an orbit.
- More steps in time: `mechanics::euler_step`, `midpoint_step` and `fourth_order_step`, and
  the types `Motion` and `Many` for the states of points.
- Bodies made of boxes and mass points, and torques: `Inertia::of_box`, `Inertia::of_points`,
  `RigidBody::kick` and `RigidBody::step`.
- Bodies that turn and fly, with motors: `screws`.
- Equations of motion from a Lagrangian: `lagrange`. Normal modes: `modes`.
- Phase space with many degrees of freedom, and Poisson brackets: `phase`.
- A satellite in the gradient of gravity: `satellite`.
- Derivatives by multivectors: `calculus::multivector_derivative`.
- The derivative of the derivative: `calculus::laplacian`; and `calculus::value_at`.
- Fields on a grid of any dimension: `grid`.
- Static fields, field lines and the energy of a field: `fields`.
- Spacetime: `spacetime`, with observers, boosts, momentum and travelers in a field.
- Spin and two-state systems: `spinor`.
- Planes, lines, points and motors as types of their own: `rigid`, with the traits `Meet`,
  `Join` and `Movable`.
- Other engines: `sparse` for large algebras, `symbolic` and `generated` for code that is
  written by a program, `batch` for many points, `exact` for signs that are always right.
- Cameras, rays, meshes, paths and robot arms: `camera`, `mesh`, `path`, `linkage`.
- Fitting and optimization: `least_squares`, `fit`, `round`, `adjust`, `tape`.
- Qubits and Pauli strings: `qubit`, `strings`.
- `Scalar` for `f32`, and normally distributed random numbers.
- Multivectors can be divided by a number, and `sum()` and `product()` work on iterators of
  them. `sum()` also works for the vectors, bivectors, lines and other types that can be
  added.
- `dual::partials` and `dual::second_partials`.
- `dual::derivative` and `dual::find_root`.
- Conversions between `Vector2`, `Vector3` and arrays.

### Changed

- `Dual<T = f64>` has a type parameter, so that dual numbers can be nested.
- Dual numbers with equal values are ordered by their slopes. Before, `<`, `>` and `==` could
  all be false for two finite numbers.
- The signs of products come from a table that is computed at compile time.
- `assert_close!` fails if one of the values is `NaN`.
- `Multivector::inverse` finds the inverse of elements far away from the origin.
- `Blade::vector` panics for an index of 32 or more.
