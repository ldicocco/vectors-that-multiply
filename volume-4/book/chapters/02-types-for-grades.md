# Chapter 2 · A Type for Every Grade

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 1;
> Volume 1, Chapters 7, 11 and 18. *Library:* new module `rigid`. *Programs:*
> `ch02_typed_motions` (headless).

In Volume 1 you wrote `Vector3`, `Bivector3` and `Rotor3` by hand, before the general engine
existed. That looked like scaffolding. It was also the faster design: a `Vector3` stores
three numbers instead of eight, and the compiler knows that the product of two of them has
no vector part.

This chapter goes back to that style on purpose, for the algebra where it pays most. In
`Pga3` a plane has four coefficients, a line six, a point four and a motor eight, out of
sixteen. Give each of them a type and most of the zeros disappear, together with a whole
family of mistakes: you cannot intersect a motor, and you cannot pass a point where a plane
is expected.

**In this chapter you will learn:**

- which types an algebra needs, and how to find them from the way they are used;
- which products to implement as operators and which as named methods;
- what stable Rust can compute about types at compile time, and where it stops;
- how to test hand-written types against the general engine.

## From blades to nouns

| Type | Grades of `Pga3` | Coefficients | Meaning |
|---|---|---|---|
| `Plane` | 1 | 4 | a plane; also the reflection in it |
| `Line` | 2 | 6 | a line, or a screw axis with pitch |
| `Point` | 3 | 4 | a point |
| `Motor` | 0, 2, 4 | 8 | a rigid motion |
| `Flector` | 1, 3 | 8 | a motion that also mirrors |

The types are closed under what users do: a motor times a motor is a motor, the meet of two
planes is a line. Whether a general bivector (a screw) deserves a type apart from `Line` is
a design question with a mathematical answer: a line satisfies $L \wedge L = 0$, and a sum
of lines need not.

## Which operators

`Motor * Motor` composes. `Plane.meet(Plane)` gives a `Line`, and `Point.join(Point)` gives
one too. The full table of products between five types has 25 entries for each kind of
product; the chapter keeps the handful that have a geometric meaning, and sends the rest
through the engine with `From`.

## One trait for all motions

A motor moves planes, lines, points and other motors by the same formula,
$X' = M X \widetilde{M}$, but the efficient code differs for each. A trait with one
implementation per type gives them one name, `motor.apply(x)`. Orientation-reversing motions
need the sign of the grade, which the chapter derives once and hides in the types.

## What the compiler can compute

Stable Rust has no arithmetic on const generic parameters in array lengths; Volume 1,
Chapter 11 works around that with an associated type. The chapter shows how far that goes,
with a type-level set of grades, and why the error messages make it a poor trade for a
library that people read. The conclusion prepares Chapter 3: when types cannot compute the
code, a program can write it.

## At work: a surveyor's tripod

`ch02_typed_motions` places an instrument, its tripod and its targets with typed motions,
once with the engine and once with the new types, checks that they agree, and counts the
stored numbers and the multiplications of both.

## Open questions

- Do normalized versions (a unit line, a motor of length 1) get types of their own, as
  `Rotor3` did, or a documented invariant?
- How do ideal elements (points at infinity) appear in the types: as ordinary values, or
  as an enum?
- Is the module name `rigid` right, next to Volume 2's `mechanics`?
