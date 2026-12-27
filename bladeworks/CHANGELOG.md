# Changelog

The changes that matter to users of `bladeworks`. While the version begins with 0, a change of
its second number may break code that uses the library, and a change of the third may not.

## Unreleased

The first version, 0.1.0, is not published yet.

### Added

- Points, lines, planes and rigid motions: `pga2`, `pga3`.
- Spheres, circles, scalings and inversions: `cga3`.
- Curvature and the vector derivative: `calculus`.
- Orbits and attitudes: `orbit`.
- `dual::derivative` and `dual::find_root`.
- Conversions between `Vector2`, `Vector3` and arrays.

### Changed

- `Dual<T = f64>` has a type parameter, so that dual numbers can be nested.
- Dual numbers with equal values are ordered by their slopes. Before, `<`, `>` and `==` could
  all be false for two finite numbers.
- The signs of products come from a table that is computed at compile time.
