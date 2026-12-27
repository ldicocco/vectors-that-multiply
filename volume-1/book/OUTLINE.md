# Volume 1 · The Algebra of Space — Outline

**Reader.** Mathematics and physics from the end of high school (trigonometry, the
exponential function, derivatives of one variable; forces, energy, circular motion) and
very basic linear algebra (vectors as lists of numbers, the dot product, what a 2×2 matrix
does). Rust at the level of the first half of *The Rust Programming Language*: structs,
enums, traits, generics, iterators. Everything beyond that is explained where it appears;
Appendix D refreshes the mathematics.

**Method.** Every idea appears in three forms: the **picture** (what it means), the
**algebra** (definition, rules, short proofs) and the **code** (Rust that implements it,
tests that check it). Every chapter then puts the idea to work in **physics** and, where it
applies, in **computer science**.

**The library.** `bladeworks/` grows by a module or a few functions per chapter. Parts I and
II write the plane and space by hand; Part III builds a general engine and tests the
hand-written types against it; Parts IV and V use the engine.

**Threads.** *One product*: everything comes from one rule, `a² = |a|²`. *Two mirrors make a
rotation*: from Chapter 6 to spacetime in Volume 3. *Tests as proofs' little siblings*: laws
are checked on random input, exactly where possible.

All chapters and appendices are written.

## Part I — The Plane

1. **Vectors That Multiply** (`01-vectors-that-multiply.md`). The gap: vectors can be added
   but not divided. One axiom, and what it forces: perpendicular vectors anticommute, a new
   object e₁e₂ appears, and it squares to −1. History in one page. The map of the course.
   *Code:* `ch01_first_product.rs`.
2. **Vectors in Rust** (`02-vectors-in-rust.md`). `Vector2` with operator traits; the dot
   product; `Display`; floating-point comparison, seeded randomness and property tests.
   *Physics:* adding velocities, work. *Code:* `plane`, `approx`, `random`;
   `ch02_ferry.rs`; compile-fail `ch02_vector_plus_number.rs`.
3. **Oriented Area** (`03-oriented-area.md`). The outer product from three rules; the
   determinant; polygon areas. *Physics:* equal areas in equal times. *CS:* the orientation
   test and segment intersection. *Code:* `ch03_land_survey.rs`, `ch03_equal_areas.rs`.
4. **The Geometric Product** (`04-geometric-product.md`). ab = a·b + a∧b; the multiplication
   table; associativity; inverses; along and across; solving equations. *Physics:* a crate on
   a slope. *CS:* what an algebra asks of operator overloading, and why `^` is not the outer
   product. *Code:* `ch04_products.rs`, `ch04_slope.rs`.
5. **Rotations and Complex Numbers** (`05-rotations-complex-numbers.md`). Even elements;
   polar form; the exponential. *Physics:* circular motion without sines, damped
   oscillation, an AC circuit. *Code:* `ch05_circular_motion.rs`, `ch05_resonance.rs`.
6. **Mirrors** (`06-mirrors.md`). Reflection as a sandwich; two mirrors; half angles; `Rotor2`
   and its invariant. *Physics:* the sextant. *CS:* newtypes. *Code:* `ch06_sextant.rs`.

## Part II — Space

7. **Planes, Volumes and the Cross Product** (`07-planes-and-volumes.md`). Three areas, one
   volume; the dual; what the cross product hides; contraction. *Physics:* torque, the
   magnetic field as a bivector, mirrors. *Code:* `ch07_mirror_test.rs`.
8. **Rotors** (`08-rotors.md`). The sandwich in space; exponential and logarithm;
   composition; interpolation; −R. *Physics:* attitude of a satellite. *CS:* gimbal lock,
   drift. *Code:* `ch08_attitude.rs`; viewer `rotor`.
9. **Quaternions, Matrices and Spin** (`09-quaternions-matrices-spin.md`). Quaternions are
   rotors with other names; matrices; the Pauli matrices as a representation; what "spin ½"
   has to do with half angles. *Code:* `ch09_three_languages.rs`, `ch09_pauli.rs`.

## Part III — The Engine

10. **Basis Blades as Bits** (`10-blades-as-bits.md`). XOR is the product, counting swaps is
    the sign. *Code:* `blade`; `ch10_bits.rs`.
11. **Algebras as Types** (`11-algebras-as-types.md`). Signatures; squares +1, −1, 0; zero-sized
    types, associated types and constants, a declarative macro. *Physics:* spacetime at a
    glance. *Code:* `algebra`; `ch11_small_algebras.rs`; compile-fail `ch11_mixed_algebras.rs`.
12. **Multivectors** (`12-multivectors.md`). Generic storage; `FromIterator`; the product loop;
    scalars as a trait; exact tests with integers; agreement with Parts I and II.
    *Code:* `scalar`, `multivector`; `ch12_engine.rs`.
13. **A Family of Products** (`13-family-of-products.md`). Outer product, contraction and
    scalar product as filters; reverse, involution; the identities that matter, tested in
    every algebra. *Code:* `ch13_identities.rs`.

## Part IV — Geometry

14. **Subspaces** (`14-subspaces.md`). Blades as subspaces; duality; meet and join;
    projection; factoring blades; reciprocal frames; linear systems by outer products.
    *Physics:* X-rays and crystals. *Code:* `subspace`; `ch14_planes_and_lines.rs`,
    `ch14_linear_system.rs`; compile-fail `ch14_dual_needs_squares.rs`.
15. **Linear Maps** (`15-linear-maps.md`). Outermorphisms; the determinant as the factor of the
    pseudoscalar; adjoint and inverse; eigenvectors and eigenplanes; the inertia map.
    *Computer science:* meshes, normals, fitting a plane to points. *Code:* `linear`;
    `ch15_determinant.rs`, `ch15_inertia.rs`.
16. **Versors** (`16-versors.md`). Every orthogonal map is a product of reflections; Pin and
    Spin; exponentials of bivectors in any signature: rotation, boost, translation.
    *Physics:* moving clocks, reflectors on the Moon. *Code:* `versor`;
    `ch16_exponentials.rs`, `ch16_mirrors.rs`.
17. **The Projective Plane** (`17-projective-plane.md`). `Pga2`: lines as vectors, points as
    bivectors; crossing and joining without special cases; distances; every motion has a
    center; centers of mass. *Physics:* surveying by bearings. *CS:* exact segment
    intersection. *Code:* `pga2`; `ch17_points_and_lines.rs`, `ch17_survey.rs`.
18. **Rigid Motions in Space** (`18-rigid-motions.md`). `Pga3`: planes, lines, points; motors;
    screws and the theorem of Chasles; interpolation; comparison with matrices and dual
    quaternions. *Code:* `pga3`; `ch18_screw.rs`, `ch18_formats.rs`; viewer `screw`.
19. **Circles and Spheres** (`19-circles-spheres.md`). `Cga3`: distance as a dot product,
    spheres as vectors, circles as intersections, scaling, inversion, precision. *Physics:*
    image charges. *CS:* trilateration. *Code:* `cga3`; `ch19_trilateration.rs`,
    `ch19_inversion.rs`; viewer `spheres`.

## Part V — Change

20. **Dual Numbers and Derivatives** (`20-dual-numbers.md`). ε² = 0; forward-mode automatic
    differentiation; Newton's method; second derivatives; gradients. *Physics:* errors of
    measurements, vibrating atoms. *Code:* `dual`; `ch20_derivatives.rs`,
    `ch20_error_bars.rs`.
21. **Curves, Fields and a First Look at ∇** (`21-curves-and-fields.md`). Curvature as a
    bivector; two frames along a curve; gradient, divergence and curl as one product.
    *Physics:* railway curves, whirlpools. *Code:* `calculus`; `ch21_track.rs`,
    `ch21_frames.rs`, `ch21_whirlpool.rs`.
22. **Fast, Tested and Public** (`22-fast-and-public.md`). Counting and timing; a table made by
    the compiler; doc tests; what a public interface promises; a checklist before publishing.
    *Code:* `table`; `ch22_measure.rs`; compile-fail `ch22_private_field.rs`.
23. **Capstone: A Satellite** (`23-capstone-satellite.md`). Orbit, attitude, line of sight and
    ground track of a satellite, checked in several independent ways. *Code:* `orbit`;
    `ch23_satellite.rs`; viewer `satellite`.

## Appendices

A Setup · B Formulas · C Notation and Dictionary · D Mathematics Refresher · E Multiplication
Tables (printed by the library) · F The Library at a Glance · G Glossary · H Further Reading ·
I Answers to Selected Exercises.
