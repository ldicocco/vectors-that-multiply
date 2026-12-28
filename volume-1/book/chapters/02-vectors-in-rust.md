# Chapter 2 · Vectors in Rust

Chapter 1 ran ahead. It multiplied vectors with a library that does not exist yet, as far as
you are concerned. This chapter begins to build it, with the part you already know: vectors
that can be added, scaled and measured with the dot product.

The mathematics here is what you learned at school. The work is in the Rust: a type whose
operators mean what they mean on paper, text that looks like a formula, and a way to test
statements about *all* vectors when numbers in a computer are not exact. These habits pay off
from Chapter 4 on, when the statements stop being obvious.

**In this chapter you will learn:**

- how to give a type the operators `+`, `-` and `*` through standard traits;
- what the dot product measures, and why it gives the work of a force;
- how to combine velocities, and why a ferry steers upstream;
- how to compare floating-point results;
- how to test a law on a thousand random vectors, reproducibly.

## A type for vectors

A vector of the plane is a pair of numbers, its components along two perpendicular unit
vectors $\mathbf{e}_1$ and $\mathbf{e}_2$:

$$
\mathbf{a} = x\thinspace \mathbf{e}_1 + y\thinspace \mathbf{e}_2
$$

The file `bladeworks/src/plane.rs` starts with exactly that:

```rust
/// A vector in the plane, `x e1 + y e2`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector2 {
    /// The component along `e1`.
    pub x: f64,
    /// The component along `e2`.
    pub y: f64,
}

impl Vector2 {
    /// The first basis vector.
    pub const E1: Self = Self::new(1.0, 0.0);
    /// The second basis vector.
    pub const E2: Self = Self::new(0.0, 1.0);

    /// The vector `x e1 + y e2`.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}
```

The derived traits deserve a look. `Clone` and `Copy` make a vector behave like a number:
passing it to a function does not move it away. `Default` gives the zero vector.
`PartialEq` compares component by component, and there is no `Eq`, because `f64` does not
have it either: the value `NaN` is not equal to itself.

The components are public fields. A `Vector2` has no invariant to protect: any two numbers
make a valid vector. Chapter 6 will meet a type where that is not true, and will hide its
field.

## Operators are traits

In Rust, `a + b` calls the method `add` of the trait `std::ops::Add`. A type that implements
the trait gets the operator:

```rust
impl Add for Vector2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Neg for Vector2 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl Sub for Vector2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl Mul<f64> for Vector2 {
    type Output = Self;

    fn mul(self, scale: f64) -> Self {
        Self::new(self.x * scale, self.y * scale)
    }
}

impl Mul<Vector2> for f64 {
    type Output = Vector2;

    fn mul(self, vector: Vector2) -> Vector2 {
        vector * self
    }
}
```

(The file also has `Div<f64>` and `AddAssign`, written in the same way.) Three details are
worth noticing.

**The type of the result is part of the trait.** Each implementation declares its `Output`.
Here it is always `Self`, but nothing says that it must be. In Chapter 4, the output of
`Vector2 * Vector2` will be a different type, and that is exactly what we need.

**Subtraction is defined by addition.** The line `self + -rhs` is the definition from algebra:
$\mathbf{a} - \mathbf{b}$ means $\mathbf{a} + (-\mathbf{b})$. One place knows how components
are added.

**Scaling has two implementations.** On paper, $3\mathbf{a}$ and $\mathbf{a}3$ are the same
and the first looks better. To Rust, `3.0 * a` is a call on the number: it needs
`impl Mul<Vector2> for f64`. We may write that implementation, although `f64` is not our
type, because our type `Vector2` appears in the trait's parameter. Rust's *orphan rule* asks
only that one of them be ours.

There is no implementation for adding a vector and a number. That is not an omission.
Position plus 1 has no meaning until you say in which direction, and the compiler says so.
This program is in `code/compile_fail/`, a directory of programs that must be rejected:

```rust
//! A vector and a number cannot be added.

use bladeworks::plane::Vector2;

pub fn shifted(position: Vector2) -> Vector2 {
    position + 1.0
}
```

```text
error[E0308]: mismatched types
 --> compile_fail/ch02_vector_plus_number.rs:7:16
  |
7 |     position + 1.0
  |     --------   ^^^ expected `Vector2`, found floating-point number
  |     |
  |     expected because this is `Vector2`
```

### Text that reads like a formula

The trait `Display` decides what `{}` prints. Every type of the library prints as a sum of
terms, so the work is done once, in a function that takes pairs of a coefficient and a name:

```rust
impl fmt::Display for Vector2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_terms(f, [(self.x, "e1"), (self.y, "e2")])
    }
}
```

The function `write_terms`, in `bladeworks/src/display.rs`, leaves out terms that are zero,
joins the others with `+` or `-`, and passes the precision of `{:.3}` on to the
coefficients. So `Vector2::new(1.0, -2.5)` prints as `e1 - 2.5 e2`.

## The dot product

The dot product of two vectors is the number

$$
\mathbf{a} \cdot \mathbf{b} = a_1 b_1 + a_2 b_2 = |\mathbf{a}||\mathbf{b}|\cos\theta
$$

where $\theta$ is the angle between them. The first form is how you compute it, the second is
what it means: the length of $\mathbf{b}$ times the length of the shadow that $\mathbf{a}$
casts on the line of $\mathbf{b}$. It is positive when the vectors point roughly the same
way, zero when they are perpendicular, and negative when they point away from each other.

Why are the two forms equal? Look at the triangle with sides $\mathbf{a}$, $\mathbf{b}$ and
$\mathbf{a} - \mathbf{b}$. The components give

$$
|\mathbf{a} - \mathbf{b}|^2 = |\mathbf{a}|^2 + |\mathbf{b}|^2 - 2(a_1 b_1 + a_2 b_2)
$$

and the law of cosines gives the same with $|\mathbf{a}||\mathbf{b}|\cos\theta$ in place of
the bracket.

```rust
impl Vector2 {
    /// The dot product: how much the two vectors point the same way.
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y
    }

    /// The square of the length.
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }

    /// The length.
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    /// The vector of length 1 in the same direction, or `None` for the zero vector.
    pub fn normalized(self) -> Option<Self> {
        let length = self.length();
        (length > 0.0).then(|| self / length)
    }
}
```

The method `normalized` returns an `Option<Self>`. The zero vector has no direction, and
there are three common ways to say so: panic, return a vector of `NaN`, or let the type tell
the truth. The library always does the last. `bool::then` turns the condition into the
option: `Some` of the closure's result if the length is positive, `None` otherwise.

## At work: a ferry, and the work it does

A ferry crosses a river 180 m wide. It makes 3 m/s through the water, and the water moves
along the bank at 1.2 m/s. Velocities add as vectors: the velocity over ground is the
velocity through the water plus the velocity of the water.

![A ferry that steers straight across is carried downstream; steering upstream, it arrives opposite its start.](../images/ch02-ferry.svg)

If the captain steers straight across, the ferry lands downstream. To arrive on the opposite
side, the ferry must cancel the current with part of its own speed, which leaves less for
the crossing. By Pythagoras, what is left is $\sqrt{3^2 - 1.2^2}$ m/s. The example
`code/examples/ch02_ferry.rs` computes the heading, and says `None` if the river is faster
than the ferry:

```rust
/// The velocity through the water that carries the ferry straight across.
///
/// `None` if the current is faster than the ferry.
fn heading_across(current: Vector2, speed: f64) -> Option<Vector2> {
    // Cancel the current along the bank (e1); what is left of the speed goes across.
    let across = speed * speed - current.x * current.x;
    (across >= 0.0).then(|| Vector2::new(-current.x, across.sqrt()))
}
```

The rest is vector arithmetic that looks like the formulas:

```rust
// The bank runs along e1, the ferry crosses along e2. Meters and seconds.
let current = Vector2::new(1.2, 0.0);
let width = 180.0;
let speed = 3.0;

let naive = speed * Vector2::E2;
let headed = heading_across(current, speed).expect("the ferry is faster");
for (name, through_water) in [("straight", naive), ("upstream", headed)] {
    let over_ground = through_water + current;
    let time = width / over_ground.y;
    let landing = over_ground * time;
    println!(
        "{name}: over ground {over_ground:.2} m/s, {time:.0} s, lands at {landing:.0}"
    );
}
```

```text
straight: over ground 1.20 e1 + 3.00 e2 m/s, 60 s, lands at 72 e1 + 180 e2
upstream: over ground 2.75 e2 m/s, 65 s, lands at 180 e2
```

Steering straight is faster by five seconds, and 72 m from where the passengers want to be.

The dot product enters when we ask how much energy the crossing takes. A force does **work**
only along the direction of motion: work is $\mathbf{F} \cdot \mathbf{d}$. The drag of the
water has a component against the motion and one along the bank, and only the first one
counts:

```rust
// The work done by a force along a path is force · displacement.
let drag = Vector2::new(-40.0, -300.0);
let displacement = width * Vector2::E2;
println!("work against the drag: {} J", -drag.dot(displacement));
```

```text
work against the drag: 54000 J
```

## Comparing numbers that are almost equal

Computers store most decimal fractions inexactly, so `0.1 + 0.2 == 0.3` is `false`. A test
that compares computed vectors with `==` would fail for the wrong reason. The library has a
small trait for values that can be compared up to rounding errors:

```rust
/// Values that can be compared up to rounding errors.
pub trait Approx {
    /// The largest difference between corresponding components.
    fn deviation(&self, other: &Self) -> f64;

    /// Do the two values agree up to an absolute error of `1e-9`?
    fn is_close(&self, other: &Self) -> bool {
        self.deviation(other) <= 1e-9
    }
}

impl Approx for f64 {
    fn deviation(&self, other: &Self) -> f64 {
        (self - other).abs()
    }
}
```

`deviation` is the only required method. `is_close` has a default body, so each new type
gets it for free. The macro `assert_close!` panics with both values when they differ too
much, like `assert_eq!`.

> [!WARNING]
> The tolerance `1e-9` is *absolute*. It suits this book, where most numbers are neither huge
> nor tiny. Two distances in meters between stars can agree to fifteen digits and still
> differ by more than `1e-9`, and two charges of electrons are "close" even if one is twice
> the other. For such data, compare relative differences, or choose units in which the
> numbers are near 1.

## A thousand vectors instead of a proof

A law such as $\mathbf{a} + \mathbf{b} = \mathbf{b} + \mathbf{a}$ is a statement about all
vectors. On paper we prove it. In code we can check it for many vectors, chosen at random,
and a mistake in a formula almost never survives a thousand random cases. This is
**property testing**, and it accompanies the whole course.

Random does not have to mean unpredictable. A test that fails only sometimes is a nuisance,
so the library has its own generator, which produces the same numbers for the same seed:

```rust
/// The SplitMix64 generator: tiny, fast, and the same sequence for the same seed.
#[derive(Clone, Debug)]
pub struct Random {
    state: u64,
}

impl Random {
    /// A generator that always produces the same sequence for the same `seed`.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number between `low` (included) and `high` (excluded).
    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        // The upper 53 bits fill the significand of an `f64` exactly.
        let unit = (self.next_u64() >> 11) as f64 / (1_u64 << 53) as f64;
        low + (high - low) * unit
    }
```

The algorithm is called SplitMix64. It adds a constant to its state and scrambles the bits;
`wrapping_mul` says that overflow is intended. `Random` has methods for random vectors too.
With them, the tests in `plane.rs` read like the laws they check. Here is one that you will
be able to prove after Chapter 4:

```rust
#[test]
fn the_product_of_three_vectors_is_associative() {
    let mut random = Random::new(1);
    for _ in 0..1000 {
        let (a, b, c) = (random.vector2(), random.vector2(), random.vector2());
        assert_close!((a * b) * c, a * (b * c));
    }
}

#[test]
fn a_vector_squares_to_its_length_squared() {
    let mut random = Random::new(2);
    for _ in 0..1000 {
        let a = random.vector2();
        assert_eq!(a * a, Even2::from(a.length_squared()));
    }
}
```

A test is not a proof. It can miss a special case, such as parallel vectors or zero. But a
proof does not check the program: it says that the formula is right, not that you typed it
correctly. The course uses both.

## Summary

- `Vector2` is a `Copy` struct with two public components. The operator traits of `std::ops`
  give it `+`, `-` and scaling, with the result type as `Output`.
- Operations without meaning, such as a vector plus a number, are compile errors.
- The dot product measures how far two vectors point the same way. It gives lengths, angles
  and the work of a force.
- Functions that can fail for the zero vector return an `Option`.
- Floating-point results are compared with a tolerance, and laws are tested on many random
  inputs from a seeded generator.

## Exercises

1. Implement `SubAssign` and `Sum` for `Vector2`, so that `a -= b` works and an iterator of
   vectors has a `sum()`.
   *Hint:* `impl std::iter::Sum for Vector2` needs one method, and `fold` with
   `Vector2::default()` does the work.

2. A plane flies at 250 m/s through the air. The wind blows at 30 m/s from the west, and the
   destination lies exactly north-east. Which heading must the pilot take?
   *Hint:* split the wind into a part along the route and a part across it. The dot product
   gives the first. Only the second must be canceled.

3. Write a property test for the Cauchy–Schwarz inequality,
   $|\mathbf{a} \cdot \mathbf{b}| \le |\mathbf{a}||\mathbf{b}|$. Does it need a tolerance?
   *Hint:* think of parallel vectors, where both sides are equal on paper.

4. The test `a_vector_squares_to_its_length_squared` uses `assert_eq!` and not
   `assert_close!`. Why is that allowed here?
   *Hint:* which floating-point operations does each side perform, and in which order?

5. Add a method `distance_to(self, other: Self) -> f64`, and use random vectors to test the
   triangle inequality.
   *Hint:* the triangle inequality can fail by a rounding error when the three points lie on
   a line.
