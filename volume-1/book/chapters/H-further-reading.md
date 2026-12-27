# Appendix H · Further Reading

This list is short on purpose. Each entry says what the book is good for, and what it asks
of you.

## Geometric algebra

**Alan Macdonald, *Linear and Geometric Algebra* (2010) and *Vector and Geometric Calculus*
(2012).** Textbooks for the first years of university, with proofs and exercises. The best
next step if you want the mathematics of this volume in the usual order and with full rigor.

**Leo Dorst, Daniel Fontijne and Stephen Mann, *Geometric Algebra for Computer Science*
(2007).** Geometry for programmers: subspaces, the contraction, the conformal model, and how
to implement it all. Its use of the contraction instead of other inner products is the one
adopted here. Close to Parts III and IV, and to Volume 4.

**Chris Doran and Anthony Lasenby, *Geometric Algebra for Physicists* (2003).** Mechanics,
electromagnetism, relativity, quantum theory and gravitation in one language. For advanced
students of physics. Volumes 2 and 3 owe it a lot.

**David Hestenes, *New Foundations for Classical Mechanics* (second edition 1999).**
Mechanics rebuilt with geometric algebra, with many worked problems on orbits and spinning
bodies. Its rotors are the reverses of ours (Appendix C).

**David Hestenes, *Space-Time Algebra* (1966).** The slim book with which the modern
development began.

**David Hestenes and Garret Sobczyk, *Clifford Algebra to Geometric Calculus* (1984).** The
reference for identities and for calculus with multivectors. Dense, and not a place to
begin.

**Pertti Lounesto, *Clifford Algebras and Spinors* (second edition 2001).** The view of a
mathematician, who was also known for finding counterexamples to published theorems.

**Christian Perwass, *Geometric Algebra with Applications in Engineering* (2009).** The
first half goes through Euclidean, projective and conformal geometry and on to conic
sections; the second applies them to cameras and to measurements with errors, and needs some
statistics. Its pictures come from the author's program CLUCalc, in which a formula is typed
and its geometry appears.

### Articles

**David Hestenes, "Oersted Medal Lecture 2002: Reforming the mathematical language of
physics", *American Journal of Physics* 71 (2003).** The case for geometric algebra in
teaching, by its main advocate. Read it as what it is, a plea.

**Stephen Gull, Anthony Lasenby and Chris Doran, "Imaginary numbers are not real: the
geometric algebra of spacetime", *Foundations of Physics* 23 (1993).** A quick tour from the
plane to the Dirac equation.

**Charles Gunn, "Geometric algebras for Euclidean geometry", *Advances in Applied Clifford
Algebras* 27 (2017).** The projective algebra of Chapters 17 and 18, by one of the people
who made it widely known.

### On the web

[bivector.net](https://bivector.net) collects software, talks and a forum, with a focus on
projective geometric algebra and computer graphics.

## History

**Hermann Grassmann, *Die lineale Ausdehnungslehre* (1844)** and **William Kingdon Clifford,
"Applications of Grassmann's Extensive Algebra", *American Journal of Mathematics* 1
(1878).** The sources. Clifford's article is only a few pages long.

**Michael J. Crowe, *A History of Vector Analysis* (1967).** How the vector algebra of
today's textbooks won against quaternions, and with which arguments.

## Physics

***The Feynman Lectures on Physics*** can be read
[free of charge](https://www.feynmanlectures.caltech.edu). Volume I, Chapter 22 is titled
"Algebra" and leads from counting to complex numbers and Euler's formula. It goes well with
our Chapter 5. Volume III discusses spin with little more than complex numbers.

**Simon Altmann, *Rotations, Quaternions, and Double Groups* (1986).** Everything about
rotations and the sign of $-R$, with a careful history of quaternions.

**David Vallado, *Fundamentals of Astrodynamics and Applications* (first edition 1997).**
Orbits as engineers calculate them, with all the disturbances that Chapter 23 leaves out.

For mechanics beyond school, the reading list is in Volume 2.

## Computing

**Andreas Griewank and Andrea Walther, *Evaluating Derivatives* (second edition 2008).**
Automatic differentiation, forward and backward, by two people who shaped the field. The
dual numbers of Chapter 20 are its first step.

## Rust

**Steve Klabnik and Carol Nichols, *The Rust Programming Language*.** The official book,
[free on the web](https://doc.rust-lang.org/book/). If you have read its first half, you are
prepared for this volume.

**Jim Blandy, Jason Orendorff and Leonora Tindall, *Programming Rust* (second edition 2021).**
A thorough second book. Its chapters on operator overloading and on traits and generics go
well with Chapters 2, 11 and 12.

**Jon Gjengset, *Rust for Rustaceans* (2021).** For the step from using libraries to
designing them.

## Numbers in a computer

**David Goldberg, "What Every Computer Scientist Should Know About Floating-Point
Arithmetic", *ACM Computing Surveys* 23 (1991).** The classic text about the errors that
`assert_close!` tolerates.
