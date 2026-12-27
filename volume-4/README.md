# Vectors That Multiply, Volume 4: Geometric Computing

The fourth volume of [*Vectors That Multiply*](../README.md) puts the algebra of Volume 1 to
work in computer science. Part I makes the library fast: a type for every grade, generated
code, data laid out for SIMD and the GPU, and geometric tests whose sign is always right.
Part II uses it for cameras, meshes, robot arms, pose estimation and distances. Part III
looks at optimization over motions, at neural networks that respect geometry, and at qubits
and other places where the algebra appears without a space around it. The capstone is a
simulated inspection cell with a robot arm and a camera.

The volume builds on Volume 1 alone. Every chapter compares its solution with the ordinary
one, and says so when the ordinary one is better.

**Status:** planned. All chapters are sketches: an opening in draft prose, the sections with
their key formulas, the programs, and the open questions. The two appendices, a survey of
geometric algebra libraries and a guide to measuring performance, are drafted in full. The
[outline](book/OUTLINE.md) has the scope of every chapter. There is no code yet; it will live
in `volume-4/code/`, with a crate of its own for each chapter that needs third-party crates.

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md) *(sketch)*


**Part I — Engines**

| | Chapter |
|---|---|
| 1 | [Anatomy of a Geometric Algebra Library](book/chapters/01-anatomy.md) *(sketch)* |
| 2 | [A Type for Every Grade](book/chapters/02-types-for-grades.md) *(sketch)* |
| 3 | [Generating Code](book/chapters/03-generating-code.md) *(sketch)* |
| 4 | [Data Layout, SIMD and the GPU](book/chapters/04-simd-gpu.md) *(sketch)* |
| 5 | [Robust Geometry](book/chapters/05-robust-geometry.md) *(sketch)* |

**Part II — Images, Shapes and Robots**

| | Chapter |
|---|---|
| 6 | [Cameras and Rays](book/chapters/06-cameras-rays.md) *(sketch)* |
| 7 | [Meshes](book/chapters/07-meshes.md) *(sketch)* |
| 8 | [Interpolating Motion](book/chapters/08-interpolating-motion.md) *(sketch)* |
| 9 | [Robot Arms](book/chapters/09-robot-arms.md) *(sketch)* |
| 10 | [Finding a Pose](book/chapters/10-finding-a-pose.md) *(sketch)* |
| 11 | [Spheres, Distances and Collisions](book/chapters/11-spheres-distances.md) *(sketch)* |

**Part III — Learning and Information**

| | Chapter |
|---|---|
| 12 | [Optimizing over Motions](book/chapters/12-optimizing-motions.md) *(sketch)* |
| 13 | [Networks That Respect Geometry](book/chapters/13-equivariant-networks.md) *(sketch)* |
| 14 | [Qubits](book/chapters/14-qubits.md) *(sketch)* |
| 15 | [Algebra without Geometry](book/chapters/15-algebra-without-geometry.md) *(sketch)* |
| 16 | [Capstone: An Inspection Cell](book/chapters/16-capstone-inspection-cell.md) *(sketch)* |

**Appendices**

| | Chapter |
|---|---|
| A | [Libraries for Geometric Algebra](book/chapters/A-library-survey.md) |
| B | [Measuring Performance](book/chapters/B-measuring.md) |
<!-- toc:end -->
