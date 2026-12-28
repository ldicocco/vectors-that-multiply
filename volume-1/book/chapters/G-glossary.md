# Appendix G · Glossary

**Adjoint.** The partner $\overline{F}$ of a linear map, with
$\mathbf{a} \cdot F(\mathbf{b}) = \overline{F}(\mathbf{a}) \cdot \mathbf{b}$. For matrices,
the transpose. Chapter 15.

**Algebra.** A set of things that can be added, scaled and multiplied, with the usual rules
except that the order of factors may matter. Chapter 1.

**Anticommute.** Two elements anticommute if exchanging them changes the sign: $ab = -ba$.
Perpendicular vectors do. Chapter 1.

**Associated type, associated constant.** A type or a constant that belongs to a trait's
implementation. Chapter 11.

**Associative.** $(ab)c = a(bc)$: brackets are not needed. Chapters 4 and 10.

**Attitude.** The way in which a body is oriented in space. It is described by the rotor
that turns the body from a reference position into the present one. Chapter 8.

**Automatic differentiation.** Computing the derivative of a program by applying the chain
rule to each of its steps, for example with dual numbers. Chapter 20.

**Axial vector.** A vector that stands for a turning or an area, such as a torque or a
magnetic field, and that behaves differently from an arrow in a mirror. In geometric algebra
it is a bivector. Chapter 7.

**Basis blade.** A product of different basis vectors, such as $\mathbf{e} _{13}$. An algebra
with $n$ basis vectors has $2^n$. Chapter 10.

**Bivector.** An element of grade 2: an oriented area, with a plane, a size and a sense of
turning. Chapter 3.

**Blade.** An outer product of vectors. It stands for the line, the plane or the space that
they span. In space every bivector is a blade, in four dimensions not. Chapters 10 and 14.

**Boost.** A change of velocity in relativity; a "rotation" in a plane that contains time.
Chapter 11, and Volume 3.

**Commutator product.** Half of the difference $AB - BA$. For two bivectors it is a
bivector. Chapter 13.

**Complement.** The missing factors of a blade: $A \wedge \overline{A} = I$. It replaces the
dual in algebras with a zero square. Chapter 14.

**Conformal.** Keeping all angles. The conformal algebra `Cga3` contains spheres, scalings
and inversions. Chapter 19.

**Contraction.** $A \rfloor B$: what remains of $B$ when $A$ is taken out of it. Chapters 7
and 13.

**Curl.** The vector $-I(\nabla \wedge F)$ of a field in space. This course uses the
bivector $\nabla \wedge F$, the rotation of the field. Chapter 21.

**Curvature.** One over the radius of the circle that fits a curve best; with the plane of
this circle, a bivector. Chapter 21.

**Determinant.** The factor by which a linear map changes areas or volumes; the outer
product of the columns of its matrix. Chapters 3, 13 and 15.

**Divergence.** The number $\nabla \cdot F$: how strongly a field flows out of a point.
Chapter 21.

**Doc test.** An example in a documentation comment that `cargo test` compiles and runs.
Chapter 22.

**Dot product.** The number $|\mathbf{a}||\mathbf{b}|\cos\theta$; the symmetric part of the
product of two vectors. Chapters 2 and 4.

**Dual.** The perpendicular counterpart: in space, the normal of a plane or the plane of a
normal; in general, everything perpendicular to a blade. $A^\ast = A\thinspace I^{-1}$. Chapters 7 and 14.

**Dual number.** $a + b\varepsilon$ with $\varepsilon^2 = 0$. It calculates derivatives. Not
related to the *dual* above. Chapters 11 and 20.

**Eigenvector, eigenvalue.** A vector that a linear map only stretches, and the factor. The
same can be said of a plane. Chapter 15.

**Even element.** A sum of terms with even grades: products of an even number of vectors.
Chapter 4.

**Field.** A quantity that has a value at every point, such as a temperature or a velocity.
Chapter 21.

**Geometric product.** The associative product in which a vector times itself is the square
of its length. Chapter 1.

**Gimbal lock.** The loss of one direction of motion when a rotation is described by three
angles and two of the axes coincide. Chapter 8.

**Gradient.** The vector $\nabla f$ that contains the slopes of $f$ in all directions.
Chapters 20 and 21.

**Grade.** The number of vectors in a blade: 0 for numbers, 1 for vectors, 2 for areas, 3
for volumes. Chapters 3 and 10.

**Grade involution.** Replaces every vector by its opposite, so that odd grades change their
sign. Chapter 13.

**Homogeneous coordinates.** Coordinates of a point with one number more than necessary, a
weight by which the others are divided. Chapter 17.

**Impedance.** The ratio of voltage and current in a circuit with alternating current, an
even element. Chapter 5.

**Invariant.** A condition that all values of a type satisfy, such as "the length is 1".
Chapter 6.

**Inverse.** $\mathbf{a}^{-1}$ with $\mathbf{a}\mathbf{a}^{-1} = 1$. Chapter 1.

**Inversion.** The reflection in a sphere, $\mathbf{x} \mapsto r^2\mathbf{x}/\mathbf{x}^2$.
It exchanges inside and outside. Chapter 19.

**Join.** The smallest subspace that contains two others. Chapter 14.

**Linear map.** A map that respects sums and multiples of vectors. Chapter 15.

**Marker trait.** A trait without methods that records a fact about a type, such as
`Nondegenerate`. Chapter 14.

**Meet.** The subspace that two others have in common. Chapter 14.

**Motor.** A rigid motion of space as an even versor of `Pga3`: rotation and translation in
one element. Chapter 18.

**Multivector.** A sum of terms of any grades; the general element of a geometric algebra.
Chapter 12.

**Nabla.** The symbol $\nabla$, a vector of derivatives. Chapter 21.

**Newton's method.** Finds a zero of a function by following its tangent. Chapter 20.

**Newtype.** A struct with a single field that gives an existing type a new meaning or an
invariant. Chapters 6 and 10.

**Normal.** A vector perpendicular to a line or to a plane. Chapter 6.

**Null vector.** A vector that is not zero but squares to zero. Chapters 11 and 19.

**Orientation.** The sense of turning of an area, or the handedness of a volume. It is the
sign. Chapter 3.

**Outer product.** $\mathbf{a} \wedge \mathbf{b}$, the area that two vectors span; for more
factors, the volume and so on. Zero if the factors are linearly dependent. Chapters 3 and 13.

**Outermorphism.** A linear map of vectors, extended to all blades by
$F(\mathbf{a} \wedge \mathbf{b}) = F(\mathbf{a}) \wedge F(\mathbf{b})$. Chapter 15.

**Point at infinity.** Where parallel lines meet; a direction. In projective algebra, a
point with the weight zero. Chapter 17.

**Principal planes, principal axes.** The perpendicular planes in which a body turns without
wobbling, and their normals. Chapter 15.

**Property test.** A test that checks a law on many random values. Chapter 2.

**Pseudoscalar.** The usual name for multiples of $I$, the elements of the highest grade.
This course says "unit area" or "unit volume" where it can. Chapter 7.

**Quaternion.** A number $w + xi + yj + zk$ with Hamilton's rules; an even element of the
algebra of space. Chapter 9.

**Rapidity.** The "angle" $\eta$ of a boost; the speed is $\tanh\eta$ in units of the speed
of light. Chapter 16.

**Reciprocal frame.** Vectors $\mathbf{b}_i$ that read off the components in a frame
$\mathbf{a}_j$ that need not be perpendicular: $\mathbf{b}_i \cdot \mathbf{a}_j$ is 1 for
$i = j$ and otherwise 0. Chapter 14.

**Representation.** A set of concrete objects, often matrices, that multiply like the
elements of an algebra. Chapter 9.

**Reverse.** Writes all products backward. For rotors it is the inverse, for complex numbers
the conjugate. Chapters 5 and 13.

**Rotor.** A product of an even number of unit vectors. It rotates by
$R\thinspace \mathbf{x}\thinspace \widetilde{R}$. Chapters 6 and 8.

**Sandwich.** A product of the form $R\thinspace \mathbf{x}\thinspace \widetilde{R}$ or
$\mathbf{n}\thinspace \mathbf{x}\thinspace \mathbf{n}^{-1}$. Chapter 6.

**Scalar.** A number, when it is contrasted with vectors; an element of grade 0. Also the
library's trait for types of coefficients. Chapter 12.

**Screw.** A turn around a line combined with a slide along it. Every rigid motion of space
is one. Chapter 18.

**Semantic versioning.** The convention that the first number of a version grows if a change
can break programs that use the library. Chapter 22.

**Signature.** The numbers $(p, q, r)$ of basis vectors with the squares $1$, $-1$ and $0$.
Chapter 11.

**Spin ½.** The property of particles whose state changes its sign after a full turn.
Chapter 9.

**Spinor.** In this course an even element that is multiplied by a rotor from one side only.
Chapter 9, and Volume 3.

**Subspace.** A line, a plane or a space through the origin. Blades represent subspaces.
Chapter 14.

**Torsion.** How fast a curve leaves its own plane. Chapter 21.

**Trilateration.** Finding a position from distances to known points. Chapter 19.

**Trivector.** An element of grade 3: an oriented volume. Chapter 7.

**Vector.** An element of grade 1: a length with a direction. Chapters 1 and 2.

**Versor.** A product of vectors that have inverses. It describes a sequence of reflections:
every rotation, translation and boost is one. Chapter 16.

**Weight.** The factor of a point or a sphere in projective and conformal algebra. It does
not change the position. Chapters 17 and 19.

**Zero-sized type.** A type whose values need no memory, such as `G3`. Chapter 11.
