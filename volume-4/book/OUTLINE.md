# Volume 4 · Geometric Computing — Outline

**Reader.** Volume 1. Volumes 2 and 3 are not needed; Chapter 12 points to Volume 2 and
Chapter 14 to Volume 3. More Rust is assumed than in Volume 1: procedural macros, `std::simd`
or its stable substitutes, a little `wgpu`, all introduced where used.

**Library.** `bladeworks` gets specialized types and a code generator. This volume may use
third-party crates; each chapter that does has a crate of its own. **Status.** All chapters
are sketches. No game examples: inspection, metrology, robotics, molecules, mapping.

## Part I — Engines

1. **Anatomy of a Geometric Algebra Library.** Dense, sparse and typed multivectors; tables,
   generated code, matrices; how to compare; measured baselines of `bladeworks`.
2. **A Type for Every Grade.** Planes, lines, points and motors of `Pga3` as types of their
   own; which operator implementations to write; compile-time shapes on stable Rust.
3. **Generating Code.** From blade tables to Rust source: a build script, a procedural macro,
   symbolic simplification; reading the generated assembly.
4. **Data Layout, SIMD and the GPU.** Structure of arrays; sandwich products on many points;
   the same kernel in WGSL.
5. **Robust Geometry.** Signs that must be right: orientation tests, error bounds, expansion
   arithmetic, exact fallbacks.

## Part II — Images, Shapes and Robots

6. **Cameras and Rays.** Projection by join and meet; ray–plane, ray–triangle, ray–sphere;
   a small path tracer for a measuring instrument.
7. **Meshes.** Areas, volumes, normals and moments as sums of outer products; discrete
   curvature; winding numbers.
8. **Interpolating Motion.** Motor logarithms; screw interpolation; splines on motions;
   comparison with matrices and dual quaternions.
9. **Robot Arms.** Forward kinematics as a product of exponentials; the Jacobian as a list of
   lines; inverse kinematics; dynamics (recursive Newton–Euler).
10. **Finding a Pose.** Rotation from vector pairs (Wahba's problem); point clouds; averaging
    rotations; calibration of a camera on a robot.
11. **Spheres, Distances and Collisions.** `Cga3` at work: spheres, circles, tangency,
    trilateration; bounding volumes; when conformal algebra is worth its 32 coefficients.

## Part III — Learning and Information

12. **Optimizing over Motions.** Gradients on rotors and motors; Gauss–Newton; bundle
    adjustment in small.
13. **Networks That Respect Geometry.** Equivariance; geometric algebra layers and
    transformers; a tiny equivariant network trained in Rust.
14. **Qubits.** One qubit as a rotor, several as a tensor product of algebras; gates; an honest
    comparison with state vectors.
15. **Algebra without Geometry.** Bits, signs and anticommutation: stabilizer codes, fermions
    (Jordan–Wigner), hyperdimensional computing.
16. **Capstone: An Inspection Cell.** A robot arm, a camera and a CAD model: calibrate, plan,
    measure, visualize.

## Appendices

A Libraries for Geometric Algebra · B Measuring Performance.
