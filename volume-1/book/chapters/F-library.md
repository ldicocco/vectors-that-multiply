# Appendix F · The Library at a Glance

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
let (a, b) = (Vector2::new(3.0, 1.0), Vector2::new(1.0, 2.0));
println!("product     {}", a * b);
println!("parts       {} and {}", a.dot(b), a.wedge(b));
println!("along b     {:.3}", a.along(b).ok_or("b is zero")?);
println!("mirrored    {:.3}", a.reflect(b).ok_or("b is zero")?);
println!("rotated     {:.3}", Rotor2::new(0.5).rotate(a));
println!("as complex  {:.3}", Even2::from_polar(2.0, 0.5));
```

```text
product     5 + 5 e12
parts       5 and 5 e12
along b     1.000 e1 + 2.000 e2
mirrored    1.000 e1 - 3.000 e2
rotated     2.153 e1 + 2.316 e2
as complex  1.755 + 0.959 e12
```

Space:

```rust
let (u, v) = (Vector3::new(1.0, 2.0, 2.0), Vector3::E3);
let plane = u.wedge(v);
println!("\nplane       {plane}, normal {}", plane.dual());
let turn = Rotor3::new(plane, 0.5).ok_or("u and v are parallel")?;
println!("rotor       {turn:.3}");
println!("applied     {:.3}", turn.rotate(u));
println!("logarithm   {:.3}", turn.log());
let shortest = Rotor3::between(u, v).ok_or("u and v are opposite")?;
println!("u to v      {:.3}", shortest.rotate(u));
let half = Rotor3::IDENTITY.interpolate(shortest, 0.5);
println!("halfway     {:.3}", half.rotate(u));
println!("same plane  {:.3}", half.rotate_plane(Bivector3::E12));
```

```text
plane       2 e23 - e31, normal 2 e1 - e2
rotor       0.969 - 0.221 e23 + 0.111 e31
applied     0.449 e1 + 0.898 e2 + 2.827 e3
logarithm   0.447 e23 - 0.224 e31
u to v      3.000 e3
halfway     0.548 e1 + 1.095 e2 + 2.739 e3
same plane  -0.183 e23 - 0.365 e31 + 0.913 e12
```

The engine, with whole numbers and with another algebra:

```rust
let [e1, e2, e3] = [0, 1, 2].map(Multivector::<G3, i64>::basis);
let m = (e1 + e2 * 2) * (e2 + e3) * e1;
println!("\nM           {m}");
println!("grade 3     {}", m.grade(3));
println!("reverse     {}", m.reverse());
println!("e1 ⌋ M      {}", e1.contract(m));
let g0 = Multivector::<Sta>::basis(0);
println!("in Sta      {}", g0 * g0 * 1.5);
```

```text
M           2 e1 - e2 - e3 + 2 e123
grade 3     2 e123
reverse     2 e1 - e2 - e3 - 2 e123
e1 ⌋ M      2 + 2 e23
in Sta      1.5
```

A derivative:

```rust
let x = Dual::variable(2.0);
let y = x * x + x.sqrt();
println!("\nx² + √x     {:.4}, slope {:.4}", y.value, y.slope);
```

```text
x² + √x     5.4142, slope 4.3536
```

And geometry with the engine:

```rust
let [e1, e2, e3] = [0, 1, 2].map(Multivector::<G3>::basis);
let (floor, wall) = (e1.wedge(e2), e2.wedge(e3));
println!("\nnormal      {}", floor.dual());
println!("meet        {}", floor.vee(wall));
let slope = (e1 + e3).along(floor).ok_or("the floor is zero")?;
println!("shadow      {slope}");
let double = LinearMap::from_fn(|v: Multivector<G3>| v * 2.0);
println!("volumes     grow by {}", double.determinant());
let mirror = Versor::mirror(e1).ok_or("the normal is zero")?;
let motion = Versor::exp(floor * 0.5) * mirror;
println!("motion      {:.3}", motion.apply(e1));
```

```text
normal      e3
meet        e2
shadow      e1
volumes     grow by 8
motion      -0.878 e1 - 0.479 e2
```

Points, planes and motions of space, and two spheres:

```rust
type P = Multivector<Pga3>;
let [p, q, r] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(P::point);
let plane = p.vee(q).vee(r).normalized().ok_or("points on a line")?;
println!("\nplane       {plane:.3}");
println!(
    "distance    {:.3}",
    plane.vee(P::point([1.0, 1.0, 1.0])).scalar()
);
let lift = Versor::<Pga3>::translation([0.0, 0.0, 2.0]);
let turn = Versor::<Pga3>::rotation(p.vee(q), 1.0).ok_or("no axis")?;
println!("motor       {:.3}", lift * turn);
let balls = [0.0, 6.0].map(|x| Multivector::<Cga3>::sphere([x, 0.0, 0.0], 5.0));
let circle = balls[0].wedge(balls[1]);
println!(
    "center      {}",
    Vector3::from(circle.center().ok_or("no circle")?)
);
println!(
    "radius²     {}",
    circle.radius_squared().ok_or("no circle")?
);
```

```text
plane       -0.577 e0 + 0.577 e1 + 0.577 e2 + 0.577 e3
distance    1.155
motor       0.878 + 0.339 e01 + 0.339 e02 - 1.217 e03 + 0.339 e13 + 0.339 e23
center      3 e1
radius²     16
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
