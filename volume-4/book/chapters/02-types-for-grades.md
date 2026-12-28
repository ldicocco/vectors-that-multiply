# Chapter 2 · A Type for Every Grade

In Volume 1 you wrote `Vector3`, `Bivector3` and `Rotor3` by hand, before there was a
general engine. That looked like scaffolding. It was also the faster design: a `Vector3`
stores three numbers instead of eight, and the compiler knows that the product of two of
them consists of a number and an area.

This chapter returns to that style on purpose, for the algebra in which it pays most. In
`Pga3` a plane has four coefficients, a line six, a point four and a motor eight, out of
sixteen. Give each of them a type, and the zeros disappear, together with a whole family of
mistakes. You cannot intersect a wall with a motion, and you cannot pass a point where a
plane is expected.

**In this chapter you will learn:**

- which types an algebra needs, and how to find them from the way they are used;
- which products deserve a method of their own, and which are better left to the engine;
- how one trait gives all motions the same name;
- how the split of a motor into two rotors makes its code short;
- what stable Rust can compute about types, and where it stops.

## From blades to nouns

How many types do we need? There are $2^{16}$ ways to choose some of the 16 blades of
`Pga3`. Only a few of them mean anything:

| Type | Grades | Numbers | Meaning |
|---|---|---|---|
| `Plane` | 1 | 4 | a plane |
| `Line` | 2 | 6 | a line, or a sum of lines |
| `Point` | 3 | 4 | a point, or a direction |
| `Motor` | 0, 2, 4 | 8 | a rigid motion |

These are the things that a program about rigid bodies talks about. And they are closed
under what one does with them. Two planes meet in a line, a line and a plane meet in a
point, two points have a line in common, a motion after a motion is a motion, and it moves
points to points and planes to planes. A user who combines them in a sensible way never
leaves the list.

![The types and what leads from one to another. A motor moves each of them.](../images/ch02-types.svg)

One could add a type with the grades 1 and 3, for motions that also mirror. Machines cannot
do that, so this library leaves it out. If you need a mirror image, use a `Versor` of
Volume 1. A small set of types is a feature. Each additional one asks for its products with
all the others.

Here are three of them:

```rust
/// A plane, all points `x` with `normal · x + offset = 0`: the vector `n + d e0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plane {
    /// The vector `n`, perpendicular to the plane.
    pub normal: Vector3,
    /// The coefficient `d` of `e0`.
    pub offset: f64,
}

/// A line, or a sum of lines: the bivector `I₃ d + e0 ∧ m`, with `I₃ = e123`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Line {
    /// The vector `d` along the line.
    pub direction: Vector3,
    /// The vector `m`. For a line through the point `p` it is `p × d`.
    pub moment: Vector3,
}

/// A point, or a direction if the weight is zero:
/// `w e123 + x e032 + y e013 + z e021`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// The coefficient `w` of `e123`.
    pub weight: f64,
    /// The other three coefficients: the coordinates, times the weight.
    pub vector: Vector3,
}
```

The names of the fields say what the numbers mean: a plane has a normal vector and an offset,
a line a direction and a moment. We do not store eight numbers called `c0` to `c7`. The
types reuse `Vector3`, and so all formulas can be written with vectors.

Two questions of design came up here, and both have an answer in the algebra.

*Should a line at infinity, or a point at infinity, be a different type?* An `enum` with the
cases `Finite` and `Infinite` would force every user to think about them. But the purpose of
projective geometry was to make this case ordinary. Parallel planes meet in a line, and its
direction happens to be zero. So the types admit such values, and only the questions that
make no sense for them return an `Option`: `position` for a point, `pitch` for a line.

*Is a screw a line?* In Volume 1, Chapter 18, the logarithm of a motor was a bivector $B$
that need not be a line. It is one only if $B \wedge B = 0$. A second type `Screw` would be
stricter, but adding two lines would have to change the type, and computing with forces and
velocities consists of adding lines. So `Line` stands for all bivectors, and a method tells
how far one is from being a line:

```rust
/// The number `L₁ ∨ L₂`: for unit lines, their distance times the sine of the
/// angle.
///
/// It is zero if the lines meet or are parallel.
pub fn vee(self, rhs: Self) -> f64 {
    self.direction.dot(rhs.moment) + self.moment.dot(rhs.direction)
}

/// The slide per radian. It is zero for a line, and `None` for a line at infinity.
pub fn pitch(self) -> Option<f64> {
    let square = self.direction.length_squared();
    (square > 0.0).then(|| self.direction.dot(self.moment) / square)
}
```

## Which products?

Four types have 16 pairs, and for each pair there are the geometric product, the outer
product, the contraction, the regressive product and the commutator product. Some libraries
offer all of them, generated by a program. Then the product of a plane and a point exists
and has a type with a name that nobody remembers.

Here only those products are written that somebody would ask for. They go by the names of
Volume 1, Chapter 17, *meet* and *join*:

```rust
/// The outer product, where it means "what these two have in common".
pub trait Meet<Rhs> {
    /// A plane and a plane give a line; a plane and a line give a point.
    type Output;

    /// The intersection `A ∧ B`.
    fn meet(self, rhs: Rhs) -> Self::Output;
}

/// The product `∨`, where it means "what contains these two".
pub trait Join<Rhs> {
    /// A point and a point give a line; a line and a point give a plane.
    type Output;

    /// The connection `A ∨ B`.
    fn join(self, rhs: Rhs) -> Self::Output;
}

impl Meet<Plane> for Plane {
    type Output = Line;

    fn meet(self, rhs: Plane) -> Line {
        Line {
            direction: self.normal.cross(rhs.normal),
            moment: rhs.normal * self.offset - self.normal * rhs.offset,
        }
    }
}

impl Meet<Line> for Plane {
    type Output = Point;

    fn meet(self, rhs: Line) -> Point {
        Point {
            weight: self.normal.dot(rhs.direction),
            vector: self.normal.cross(rhs.moment) - rhs.direction * self.offset,
        }
    }
}

impl Join<Point> for Point {
    type Output = Line;

    fn join(self, rhs: Point) -> Line {
        Line {
            direction: rhs.vector * self.weight - self.vector * rhs.weight,
            moment: self.vector.cross(rhs.vector),
        }
    }
}

impl Join<Point> for Line {
    type Output = Plane;

    fn join(self, rhs: Point) -> Plane {
        Plane {
            normal: self.moment * rhs.weight + self.direction.cross(rhs.vector),
            offset: -self.moment.dot(rhs.vector),
        }
    }
}
```

`Meet<Rhs>` is a trait with a type parameter for the right side and an associated type for
the result, just like `Mul` of the standard library. For each pair, the compiler knows the
result: `plane.meet(plane)` is a `Line`, and `plane.meet(line)` a `Point`. And a pair that
is not in the list does not exist. If you confuse the arguments,

```rust
pub fn confused(motor: Motor) {
    let wall = Plane::through(Vector3::E1 * 20.0, Vector3::E1);
    let mark = wall.meet(motor);
}
```

the compiler explains what can be done instead:

```text
error[E0277]: the trait bound `Plane: Meet<Motor>` is not satisfied
 --> compile_fail/ch02_meet_a_motor.rs:8:26
  |
8 |     let mark = wall.meet(motor);
  |                     ---- ^^^^^ the trait `Meet<Motor>` is not implemented for `Plane`
  |                     |
  |                     required by a bound introduced by this call
  |
help: `Plane` implements trait `Meet<Rhs>`
 --> src/rigid.rs:190:0
  |
  = note: `Meet<Plane>`
 ::: src/rigid.rs:201:0
  |
  = note: `Meet<Line>`
```

With the engine, the same mistake produces a multivector, and an hour later a strange
position.

Where do the formulas come from? You can derive them on paper. Take the plane
$\mathbf{n} + d\thinspace \mathbf{e}_0$ and the line $I_3\mathbf{d} + \mathbf{e}_0 \wedge \mathbf{m}$
with $I_3 = \mathbf{e} _{123}$. In their outer product, the term without $\mathbf{e}_0$ is
$\mathbf{n} \wedge I_3\mathbf{d} = (\mathbf{n}\cdot\mathbf{d})\thinspace I_3$. That is the weight of
the point, and it is zero if the line is parallel to the plane. The terms with
$\mathbf{e}_0$ give the position. Only twelve products of numbers are left.

But do not trust such a derivation, whoever made it. There are four formulas in this
listing, each with several signs. The engine knows the answers, so a test asks it:

```rust
#[test]
fn meet_and_join_agree_with_the_engine() {
    let mut random = Random::new(42);
    for _ in 0..200 {
        let (a, b) = (plane(&mut random), plane(&mut random));
        let (p, q) = (point(&mut random), point(&mut random));
        let (l, k) = (line(&mut random), line(&mut random));
        assert_close!(M::from(a.meet(b)), M::from(a).wedge(b.into()));
        assert_close!(M::from(a.meet(l)), M::from(a).wedge(l.into()));
        assert_close!(M::from(p.join(q)), M::from(p).vee(q.into()));
        assert_close!(M::from(l.join(p)), M::from(l).vee(p.into()));
        assert_close!(l.vee(k), M::from(l).vee(k.into()).scalar());
        assert_close!(a.height(p), M::from(a).vee(p.into()).scalar());
        let commutator = M::from(l).bracket(k.into()) * 0.5;
        assert_close!(M::from(l.commutator(k)), commutator);
    }
}

#[test]
fn motions_agree_with_the_engine() {
    let mut random = Random::new(43);
    for _ in 0..200 {
        let (m, n) = (motor(&mut random), motor(&mut random));
        let versor = Versor::from(m);
        assert_close!(Versor::from(m * n), versor * Versor::from(n));
        let (a, l, p) = (plane(&mut random), line(&mut random), point(&mut random));
        assert_close!(M::from(m.apply(a)), versor.apply(a.into()));
        assert_close!(M::from(m.apply(l)), versor.apply(l.into()));
        assert_close!(M::from(m.apply(p)), versor.apply(p.into()));
        assert_close!(m.apply(n), m * n * m.inverse());
    }
}
```

For this, every type has a conversion `From` into `Multivector<Pga3>`. It has a second use.
Everything that the types do not offer can still be computed with the engine. Convert,
calculate, and go back. The types do not have to be complete, since there is a way out.

## A motor is two rotors

The fourth type has eight numbers. They fall into two halves:

$$
M = q + p\thinspace I
$$

Here $I = \mathbf{e} _{0123}$, and $q$ and $p$ are both of the form "scalar plus bivector of
space", which Volume 1 calls `Even3`. All eight blades are covered: $I$ itself is $1 \cdot I$,
and a plane of space times $I$ is one of the planes that contain $\mathbf{e}_0$. For
example, $\mathbf{e} _{23}I = -\mathbf{e} _{01}$.

This form is useful because $I$ behaves well. It commutes with all even elements, and
$I^2 = 0$, since $\mathbf{e}_0$ occurs twice. So the product of two motors is

$$
(q_2 + p_2 I)(q_1 + p_1 I) = q_2q_1 + (q_2p_1 + p_2q_1)\thinspace I
$$

You have seen this rule before. It is the multiplication of the dual numbers of Volume 1,
Chapter 20, with rotors in place of the numbers. This is why motors are known in robotics as
*dual quaternions*. They have the same eight numbers with other names, and the same product.
The code says it in two lines:

```rust
/// A rigid motion: the even element `q + p I` with `I = e0123`.
///
/// The fields are private: every constructor makes sure that `M M̃ = 1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motor {
    /// The part `q` without `e0`, a rotor of space.
    turn: Even3,
    /// The part `p`, in the coefficients of `I`.
    shift: Even3,
}

/// Composition: `(second * first)` moves by `first`, then by `second`.
///
/// `I` commutes with even elements and squares to zero, so three products remain of
/// four.
impl Mul for Motor {
    type Output = Self;

    fn mul(self, first: Self) -> Self {
        Self {
            turn: self.turn * first.turn,
            shift: self.turn * first.shift + self.shift * first.turn,
        }
    }
}
```

Three products of rotors with 16 multiplications each are the 48 of Chapter 1. We did not
have to look for them.

The fields of `Motor` are private, other than those of the plane. The reason is a condition.
Not all sets of eight numbers are a rigid motion: it takes $M\widetilde{M} = 1$, and this
means two equations. If anybody could write into the fields, every function would have to
expect a wrong size. So only the constructors can make motors, and each of them fulfills
the condition. A plane or a point has no such condition. Any four numbers will do.

## One name for all motions

A motor moves every element by the same formula, $X' = M X \widetilde{M}$. Written out for
the types, there are differences. A point is turned, then shifted. The normal vector of a
plane is only turned, and the offset changes. For a line, the moment has to follow the new
position. A trait collects them:

```rust
/// Everything that a rigid motion can move.
pub trait Movable {
    /// The image `M X M̃`.
    fn moved_by(self, motor: Motor) -> Self;
}

impl Motor {
    /// The image of a plane, a line, a point or another motor.
    pub fn apply<X: Movable>(self, element: X) -> X {
        element.moved_by(self)
    }
}

impl Movable for Point {
    fn moved_by(self, motor: Motor) -> Self {
        Self {
            weight: self.weight,
            vector: motor.rotate(self.vector) + motor.origin() * self.weight,
        }
    }
}

impl Movable for Line {
    fn moved_by(self, motor: Motor) -> Self {
        let direction = motor.rotate(self.direction);
        Self {
            direction,
            moment: motor.rotate(self.moment) + motor.origin().cross(direction),
        }
    }
}

impl Movable for Plane {
    fn moved_by(self, motor: Motor) -> Self {
        let normal = motor.rotate(self.normal);
        Self {
            normal,
            offset: self.offset - normal.dot(motor.origin()),
        }
    }
}

/// The same motion, described by somebody who has been moved along.
impl Movable for Motor {
    fn moved_by(self, motor: Motor) -> Self {
        motor * self * motor.inverse()
    }
}
```

`motor.apply(x)` takes anything that is `Movable` and returns the same type. In the engine
this was a rule that one had to know, that a versor preserves grades. Here it is the
signature of a function.

You can read off the usual formulas for rigid motions. With the rotation $R$ and the shift
$\mathbf{t}$, a point goes to $R\mathbf{x}\widetilde{R} + \mathbf{t}$, a normal vector to
$R\mathbf{n}\widetilde{R}$, and a moment to
$R\mathbf{m}\widetilde{R} + \mathbf{t}\times\mathbf{d}'$ with the new direction
$\mathbf{d}'$. These are the formulas that a programmer without geometric algebra has to
look up one by one. The algebra has not made them superfluous for the processor. It
delivers them, and it checks them.

The last case moves a motor by a motor. What does it mean to move a motion? If $M$ is the
motion that closes a door, and $T$ carries the house to another street, then
$T M \widetilde{T}$ closes the same door in the new place. We use this in Chapter 10 to
find out where a camera is mounted on a robot.

## What the compiler can compute

We chose the types by hand. Could the compiler do it? The grades of a product follow from
the grades of the factors, so one could think of a type `Graded<{0, 2}>` that carries its
set of grades, and a product whose result type is computed from both.

Stable Rust does not permit calculations with constants in types, such as an array of length
`{A + B}`. But it can look up types in a table, if the table consists of implementations of
a trait. For the coarsest property of all, even or odd, the table has four lines:

```rust
/// Products of an even number of vectors.
struct Even;
/// Products of an odd number of vectors.
struct Odd;

/// The parity of a product: a multiplication table that the compiler reads.
trait Times<Rhs> {
    type Product;
}

impl Times<Even> for Even {
    type Product = Even;
}
impl Times<Odd> for Even {
    type Product = Odd;
}
impl Times<Even> for Odd {
    type Product = Odd;
}
impl Times<Odd> for Odd {
    type Product = Even;
}

/// A multivector whose parity is part of its type.
struct Graded<P, A: Algebra>(Multivector<A>, PhantomData<P>);

impl<P: Times<Q>, Q, A: Algebra> Mul<Graded<Q, A>> for Graded<P, A> {
    type Output = Graded<P::Product, A>;

    fn mul(self, rhs: Graded<Q, A>) -> Self::Output {
        Graded(self.0 * rhs.0, PhantomData)
    }
}

/// Only elements of the same parity can be added.
impl<P, A: Algebra> Add for Graded<P, A> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Graded(self.0 + rhs.0, PhantomData)
    }
}
```

`<Even as Times<Odd>>::Product` is a calculation that the compiler carries out while it
checks the types. A program can now rely on it:

```rust
// The compiler knows that this is a rotor, up to its size.
let turn: Graded<Even, G3> = vector(0.0, 1.0, 1.0) * vector(0.0, 1.0, 0.0);
// And that this is a vector or a volume, or both.
let mixed: Graded<Odd, G3> = turn * vector(1.0, 0.0, 0.0);
let sum = mixed + vector(0.0, 0.0, 2.0);
```

And it cannot add a rotor to a vector:

```rust
pub fn confused(a: Graded<Odd, G3>, b: Graded<Odd, G3>, c: Graded<Odd, G3>) {
    // A rotor plus a vector.
    let sum = a * b + c;
}
```

```text
error[E0308]: mismatched types
  --> compile_fail/ch02_wrong_parity.rs:40:23
   |
40 |     let sum = a * b + c;
   |                       ^ expected `Graded<Even, G3>`, found `Graded<Odd, G3>`
   |
   = note: expected struct `Graded<Even, _>`
              found struct `Graded<Odd, _>`
```

This is a nice check for research code. But look at the size of such an element. The program
prints it:

```text
e1 + 2 e3 - e123
64 bytes
```

It is still 64 bytes. The type knows that half of the coefficients are zero, and stores them
anyway. To get rid of them, the *length* of the array would have to depend on the parity.
This can be done with more associated types, and with full sets of grades instead of parity
the table grows to $16 \times 16$ entries for space alone. Such libraries exist, and
their error messages mention types that fill half a screen.

For a library that people read, this is the wrong tool. If the types cannot compute the code, a program can
write it. It can use loops and sort terms, and one can read what comes out. That is the
subject of the next chapter.

## At work: a surveyor's tripod

A surveying instrument stands on a tripod in front of a building. The tripod is not quite
level. The instrument sits on its head, was turned by 30° and aimed 4° upward. Where on
the wall is the mark that it looks at, and how far is the line of sight from the corner of
the building?

```rust
// The tripod stands at (12, 5), and its head is not quite level.
let tilt = turn(Bivector3::E31, 1.5)?;
let tripod = Motor::from_parts(tilt, Vector3::new(12.0, 5.0, 0.0));
// The instrument sits 1.6 m above the foot. It is turned by 30°, then aimed up by
// 4°.
let bearing = Motor::from(turn(Bivector3::E12, 30.0)?);
let elevation = Motor::from(turn(Bivector3::E31, -4.0)?);
let instrument =
    tripod * Motor::translation(Vector3::E3 * 1.6) * bearing * elevation;

// It looks along its first axis. Where does the line of sight hit the wall?
let sight = instrument.apply(Line::through(Vector3::default(), Vector3::E1));
let wall = Plane::through(Vector3::E1 * 20.0, Vector3::E1);
let mark = wall.meet(sight);
// How far is the corner of the building from the line of sight?
let corner = Point::new(20.0, 10.0, 3.0);
let miss = sight.join(corner).normal.length();
```

Each part of the instrument is a motor, and the product in the middle reads like the
description of the setup, from the ground upward. The line of sight is a line, the wall a
plane, and the mark their meet. For the distance to the corner we use a fact from Volume 1,
Chapter 17: the plane through a unit line and a point has the size of their distance.

With the engine, it is the same calculation:

```rust
let tripod = Versor::<Pga3>::translation([12.0, 5.0, 0.0]) * Versor::from(tilt);
let head = Versor::<Pga3>::translation([0.0, 0.0, 1.6]);
let [bearing, elevation] = [bearing, elevation].map(Versor::from);
let instrument = tripod * head * bearing * elevation;
// The axis `e1` is the line in which the planes `e2` and `e3` meet.
let sight = instrument.apply(M::basis(2) * M::basis(3));
let wall = M::plane(1.0, 0.0, 0.0, -20.0);
let again = wall.wedge(sight);
```

The formulas are the same, and nearly the same length. The difference is in what one has to
know. In the second version, the line of sight is `M::basis(2) * M::basis(3)`, a wall is a
list of four numbers, and `wedge` gives a point because one has thought about it.

```text
mark on the wall     20.0000 e1 + 9.5865 e2 + 2.0327 e3
corner, off by       1.0214
the engine agrees    true
largest difference   below 1e-12

bytes      typed   engine
plane         32      128
line          48      128
point         32      128
motor         64      128
```

The third line compares the two marks, and the fourth the images of 10,000 random lines
under 10,000 random motions.

And the speed? These are the tasks of Chapter 1 that exist for the new types:

| For one item | Engine | Types | Fastest to slowest |
|---|---|---|---|
| compose two motors | 69 ns | 5.3 ns | 5.1 to 5.3 |
| move a point | 147 ns | 4.7 ns | 4.4 to 4.8 |
| meet a line in a plane | 41 ns | 1.25 ns | 1.20 to 1.25 |

(Apple M4 Pro, Rust 1.101, `ch03_generate times`.)

Between a factor of thirteen and one of about thirty, for code that is easier to read. This
is unusual. Normally one pays for speed with clarity. Here both come from the same source,
which is that the program says what its objects are.

What remains is the work that went into it. `rigid` has eight products and four motions, and
each of them was derived by hand, typed, and tested. For the conformal algebra, with
spheres, circles, pairs of points and motions that also scale, it would be a week. Nobody
should do that twice.

## Common confusions

**"A type for each grade is a step back from geometric algebra."** The types hide the
algebra, but they do not give it up. The formulas come from it, the tests compare with it,
and the conversion leads back to it.

**"A normalized plane should be a type of its own."** It might. Then `height` could promise
a distance. But meet and join of normalized elements are not normalized, and the program
would be full of conversions. The library keeps an invariant where it is needed everywhere,
for `Rotor3` and `Motor`. Elsewhere it documents what the size means.

**"Dual quaternions are another method."** They are another name for the same eight numbers.
What geometric algebra adds are the planes, lines and points that belong to them, in the
same algebra. With dual quaternions, each of these needs a convention for how to embed it.

## Summary

- The useful types of an algebra are the things that a program talks about, and they are
  closed under what it does. For rigid motions: plane, line, point, motor.
- Products are written for those pairs only that have a meaning. Traits such as `Meet<Rhs>`
  give each pair its result type, and the compiler rejects the others.
- A motor is $q + pI$ with two even elements of space, multiplied like dual numbers.
- Elements with a condition get private fields. Elements at infinity are ordinary values,
  and only the questions about their position return an `Option`.
- Every type converts into the engine, which tests the formulas and does what the types do
  not offer.
- The compiler can compute types from a table of implementations. For sets of grades, this
  is possible but awkward on stable Rust.

## Exercises

1. Derive the join of two points, `P.join(Q)`, with direction $\mathbf{q}-\mathbf{p}$ and
   moment $\mathbf{p}\times\mathbf{q}$. *Hint:* a line through $\mathbf{p}$ in the direction
   $\mathbf{d}$ has the moment $\mathbf{p}\times\mathbf{d}$. What does
   $\mathbf{p}\times\mathbf{p}$ contribute?

2. Show that `line.vee(line)` is zero for every line that is the join of two points, and
   not for a sum of two lines that pass each other. What does this say about `pitch`?
   *Hint:* $\mathbf{d}\cdot(\mathbf{p}\times\mathbf{d})$.

3. Write a type `Flector` for motions that also mirror, with the product of two of them.
   Which type has the result? *Hint:* odd times odd. As a plane times a motor, it needs no
   new formulas.

4. Implement `Meet<Plane> for Line`, the same point with the factors exchanged. Does the
   sign change? *Hint:* how many swaps does it take to move a vector past a bivector?

5. The program `ch02_typed_motions` aims at the wall. Turn the question around: by which two
   angles must the instrument be set to hit the corner? *Hint:* move the corner into the
   frame of the tripod with `inverse()`, go down by the 1.6 m between the foot and the
   instrument, and read off two angles there.

6. Extend the table of parity so that `Graded` also knows whether an element is a versor,
   that is, a product and not a sum. Which operation preserves this property, and which one
   destroys it? *Hint:* the output type of `Add` differs from its input.
