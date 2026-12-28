# Volume 4 · Geometric Computing — Outline

**Reader.** Volume 1. Volumes 2 and 3 are not needed; Chapter 12 points to Volume 2 and
Chapter 14 to Volume 3. More Rust is assumed than in Volume 1: generic traits, loops that the
compiler vectorizes, a little `wgpu`, all introduced where used.

**Library.** `bladeworks` gets specialized types and a code generator. Only the
programs for the graphics card (Chapter 4) need third-party crates; they are in `volume-4/gpu/`. **Status.** Complete in the
first edition. No game examples: inspection, metrology, robotics, molecules, mapping.

## Part I — Engines

1. **Anatomy of a Geometric Algebra Library.** Dense, sparse and typed multivectors; tables,
   generated code, matrices; how to compare; measured baselines of `bladeworks`.
2. **A Type for Every Grade.** Planes, lines, points and motors of `Pga3` as types of their
   own; which operator implementations to write; compile-time shapes on stable Rust.
3. **Generating Code.** From products as formulas to Rust source: a polynomial type, a generated
   file with a test that keeps it up to date, sandwiches as matrices.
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
    rotations; calibration of a camera on a robot. Library: `fit`.
11. **Spheres, Distances and Collisions.** `Cga3` at work: spheres, circles, tangency,
    trilateration; capsules; when conformal algebra is worth its 32 coefficients. Library:
    `round`.

## Part III — Learning and Information

12. **Optimizing over Motions.** Gradients on rotors and motors; Gauss–Newton; an attitude
    filter; bundle adjustment in small. Library: `adjust`.
13. **Networks That Respect Geometry.** Equivariance; layers made of geometric products; reverse
    mode; a small network trained in Rust (`volume-4/code/src/net.rs`). Library: `tape`.
14. **Qubits.** One qubit as a rotor, several as a tensor product of algebras; gates; an honest
    comparison with state vectors. Library: `qubit`.
15. **Algebra without Geometry.** Bits, signs and anticommutation: stabilizer codes, fermions
    (Jordan–Wigner), hyperdimensional computing. Library: `strings`.
16. **Capstone: An Inspection Cell.** A robot arm, a camera and a part: calibrate, plan,
    measure, decide; the central part once more with matrices (`volume-4/code/src/cell/`).

## Appendices

A Libraries for Geometric Algebra · B Measuring Performance.
