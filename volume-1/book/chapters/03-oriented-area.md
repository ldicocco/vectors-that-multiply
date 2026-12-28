# Chapter 3 · Oriented Area

A surveyor walks around a field, notes the position of each corner, and wants to know how
large the field is. A planet moves around the Sun, and Kepler claims that the line between
them sweeps over equal areas in equal times. A program must decide whether a new water pipe
crosses a buried fence. All three need the same small tool: the area between two vectors,
with a sign that says which one comes first.

In Chapter 1, that area appeared by itself in the product of two vectors. In this chapter we
look at it alone. We will find its formula from three requirements that are almost too simple
to mention.

**In this chapter you will learn:**

- why areas should have a sign, and what the sign means;
- how three rules determine the outer product $\mathbf{a} \wedge \mathbf{b}$;
- what the determinant of a 2×2 matrix is;
- how to measure any polygon, from any point of view;
- how to decide on which side of a line a point lies;
- why Kepler's second law holds, in two lines.

## An area with a direction

Two vectors $\mathbf{a}$ and $\mathbf{b}$ span a parallelogram. We write
$\mathbf{a} \wedge \mathbf{b}$, read "a wedge b", for its **oriented area**: the size of the
parallelogram together with a sense of turning, first along $\mathbf{a}$ and then along
$\mathbf{b}$. The operation is called the **outer product**.

![The outer product is an area with a sense of turning: swapping the vectors reverses it, and sliding one side along the other leaves it unchanged.](../images/ch03-orientation.svg)

Why bother with the turning? Because oriented quantities can cancel. On a line, a step of 5
to the right and a step of 3 to the left make a step of 2, because the steps have signs. If
we want areas that can be added as easily, they need signs too. The field survey below works
only because some of its areas are negative.

Three rules say what we expect of an area:

1. **No area between a vector and itself:** $\mathbf{a} \wedge \mathbf{a} = 0$.
2. **Areas scale with their sides:** $(s\mathbf{a}) \wedge \mathbf{b} = s(\mathbf{a} \wedge \mathbf{b})$, and the same for $\mathbf{b}$.
3. **Areas on a common side add:** $\mathbf{a} \wedge (\mathbf{b} + \mathbf{c}) = \mathbf{a} \wedge \mathbf{b} + \mathbf{a} \wedge \mathbf{c}$, and the same on the left.

The third rule is Cavalieri's principle: two parallelograms on the same base, stacked on top
of each other, have the area of the one that goes straight from bottom to top.

### The sign follows

Apply rule 1 to a sum:

$$
0 = (\mathbf{a} + \mathbf{b}) \wedge (\mathbf{a} + \mathbf{b}) =
\mathbf{a} \wedge \mathbf{a} + \mathbf{a} \wedge \mathbf{b} + \mathbf{b} \wedge \mathbf{a} +
\mathbf{b} \wedge \mathbf{b} = \mathbf{a} \wedge \mathbf{b} + \mathbf{b} \wedge \mathbf{a}
$$

So $\mathbf{b} \wedge \mathbf{a} = -\mathbf{a} \wedge \mathbf{b}$. We asked only that a flat
parallelogram have no area, and the sign came with it. It is the same argument that made
$\mathbf{e}_1$ and $\mathbf{e}_2$ anticommute in Chapter 1.

### The formula follows

Now multiply out in components, with $\mathbf{e}_1 \wedge \mathbf{e}_1 = \mathbf{e}_2 \wedge \mathbf{e}_2 = 0$ and $\mathbf{e}_2 \wedge \mathbf{e}_1 = -\mathbf{e}_1 \wedge \mathbf{e}_2$:

$$
\mathbf{a} \wedge \mathbf{b} = (a_1 b_2 - a_2 b_1)\enspace \mathbf{e}_1 \wedge \mathbf{e}_2
$$

The number in front is the area, measured in units of the square
$I = \mathbf{e}_1 \wedge \mathbf{e}_2$. Its size is $|\mathbf{a}||\mathbf{b}|\sin\theta$, the
length of the base times the height, and it is positive when the shorter turn from
$\mathbf{a}$ to $\mathbf{b}$ goes counterclockwise.

> [!NOTE]
> You may know $a_1 b_2 - a_2 b_1$ as the **determinant** of the matrix with the columns
> $\mathbf{a}$ and $\mathbf{b}$. The matrix sends the unit square to the parallelogram on its
> columns, so the determinant says by which factor it changes areas, and its sign says
> whether it turns them over. Chapter 15 defines determinants that way in any dimension.

## A type for areas

In the plane, every oriented area is a multiple of the unit area, so one number is enough.
Even so, it gets a type of its own:

```rust
/// An oriented area in the plane, `xy e12`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bivector2 {
    /// The signed area: positive when it turns from `e1` toward `e2`.
    pub xy: f64,
}

impl Bivector2 {
    /// The unit area `e12 = e1 ∧ e2`.
    pub const I: Self = Self { xy: 1.0 };
}

impl Vector2 {
    /// The outer product: the oriented area of the parallelogram on `self` and `rhs`.
    pub fn wedge(self, rhs: Self) -> Bivector2 {
        Bivector2 {
            xy: self.x * rhs.y - self.y * rhs.x,
        }
    }
}
```

An element made of area is called a **bivector**. Returning a bare `f64` would work, and many
libraries do it, but then nothing would stop you from adding an area to a length. With a type
of its own, the area also remembers how it behaves: it changes its sign when a mirror or a
swap reverses it, and a plain number does not.

The type needs the same operators as `Vector2`: add, subtract, negate, scale. Chapter 2 wrote
them out, and nobody wants to do that for every type to come. A **macro by example** writes
them for us:

```rust
/// Implements the operations of a linear space, component by component.
///
/// `Vector2` has them written out; every later type uses this macro.
macro_rules! linear_space {
    ($type:ident { $($field:ident),+ }) => {
        impl std::ops::Add for $type {
            type Output = Self;

            fn add(self, rhs: Self) -> Self {
                Self { $($field: self.$field + rhs.$field),+ }
            }
        }

        impl std::ops::AddAssign for $type {
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        impl std::iter::Sum for $type {
            fn sum<I: Iterator<Item = Self>>(items: I) -> Self {
                items.fold(Self::default(), |sum, item| sum + item)
            }
        }

        impl std::ops::Sub for $type {
            type Output = Self;

            fn sub(self, rhs: Self) -> Self {
                Self { $($field: self.$field - rhs.$field),+ }
            }
        }

        impl std::ops::Neg for $type {
            type Output = Self;

            fn neg(self) -> Self {
                Self { $($field: -self.$field),+ }
            }
        }

        impl std::ops::Mul<f64> for $type {
            type Output = Self;

            fn mul(self, scale: f64) -> Self {
                Self { $($field: self.$field * scale),+ }
            }
        }

        impl std::ops::Mul<$type> for f64 {
            type Output = $type;

            fn mul(self, value: $type) -> $type {
                value * self
            }
        }

        impl std::ops::Div<f64> for $type {
            type Output = Self;

            fn div(self, divisor: f64) -> Self {
                Self { $($field: self.$field / divisor),+ }
            }
        }

        impl $crate::Approx for $type {
            fn deviation(&self, other: &Self) -> f64 {
                $crate::approx::largest([$(self.$field.deviation(&other.$field)),+])
            }
        }
    };
}
pub(crate) use linear_space;

linear_space!(Bivector2 { xy });
linear_space!(Even2 { scalar, bivector });
```

Read `$type:ident { $($field:ident),+ }` as a pattern: a name, then in braces one or more
names separated by commas. In the body, `$($field: self.$field + rhs.$field),+` repeats once
for each field. The call `linear_space!(Bivector2 { xy })` produces nine implementations. One
of them is `Sum`, which an iterator needs for its method `sum`, and the last one compares
results by the largest deviation of a field. The second call is for a type of the next
chapter. Its fields are themselves of different types, and the macro does not mind, as long
as each field can be added and scaled.

## At work: measuring a field

Stand anywhere and take the vectors to the corners of a field, in order. Two neighboring
corners $\mathbf{p}_i$ and $\mathbf{p} _{i+1}$ and your own position form a triangle, which is
half a parallelogram, so its oriented area is $\frac12\thinspace \mathbf{p}_i \wedge \mathbf{p} _{i+1}$. Add all of them:

$$
A = \frac{1}{2}\left(\mathbf{p}_1 \wedge \mathbf{p}_2 + \mathbf{p}_2 \wedge \mathbf{p}_3 +
\dots + \mathbf{p}_n \wedge \mathbf{p}_1\right)
$$

If you stand inside the field, the triangles tile it. If you stand outside, the triangles on
the far side cover too much, and the ones on the near side, where the boundary runs the other
way, are negative and take the excess away. That is what the signs are for.

```rust
/// The signed area of a polygon, given by its corners in order.
///
/// Positive when the corners go around counterclockwise.
pub fn polygon_area(corners: &[Vector2]) -> Bivector2 {
    let sides = corners.iter().zip(corners.iter().cycle().skip(1));
    sides.map(|(&a, &b)| a.wedge(b)).sum::<Bivector2>() / 2.0
}
```

The iterator `corners.iter().cycle().skip(1)` runs one corner ahead and starts again at the
beginning, so that the last corner meets the first. `sum` adds the areas up. An empty list of
corners has area zero, without any special case.

The example `code/examples/ch03_land_survey.rs` measures a field with five corners, moves the
surveyor a kilometer away and measures again:

```rust
// Corners measured from the surveyor's position, in meters, counterclockwise.
let field = [
    (12.0, 8.0),
    (95.0, 15.0),
    (110.0, 70.0),
    (60.0, 92.0),
    (5.0, 55.0),
]
.map(|(x, y)| Vector2::new(x, y));
let area = polygon_area(&field);
println!("field: {:.1} m²", area.xy);

// The origin does not matter: move the surveyor and measure again.
let moved = field.map(|corner| corner - Vector2::new(1000.0, -250.0));
println!("from elsewhere: {:.1} m²", polygon_area(&moved).xy);
```

```text
field: 6280.0 m²
from elsewhere: 6280.0 m²
```

The result does not depend on the point of view, and Exercise 2 asks you to prove it. In
computer science this method is known as the *shoelace formula*.

## At work: left or right?

The sign of an area answers a question that geometric programs ask all the time. A line runs
from $\mathbf{p}$ to $\mathbf{q}$. On which side is the point $\mathbf{x}$? Compute
$(\mathbf{q} - \mathbf{p}) \wedge (\mathbf{x} - \mathbf{p})$. If the turn from the line's
direction to the point goes counterclockwise, the point lies on the left.

```rust
/// On which side of the line from `from` to `to` does a point lie?
///
/// Positive on the left, negative on the right, zero on the line.
fn side(from: Vector2, to: Vector2, point: Vector2) -> f64 {
    (to - from).wedge(point - from).xy
}
```

Two segments cross when the ends of each lie on different sides of the other. Different sides
means opposite signs, so the product of the two areas is negative:

```rust
/// Do the segments `a`–`b` and `c`–`d` cross at an inner point?
fn cross([a, b]: [Vector2; 2], [c, d]: [Vector2; 2]) -> bool {
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}
```

```rust
let point = Vector2::new;
let fence = [point(12.0, 8.0), point(110.0, 70.0)];
let water = [point(20.0, 60.0), point(90.0, 20.0)];
let gas = [point(20.0, 60.0), point(30.0, 40.0)];
println!("water pipe crosses the fence: {}", cross(fence, water));
println!("gas pipe crosses the fence:   {}", cross(fence, gas));
```

```text
water pipe crosses the fence: true
gas pipe crosses the fence:   false
```

No slopes, no division, and no special case for vertical lines. This *orientation test* is a
building block of convex hulls, triangulations and map overlays.

> [!WARNING]
> The sign is unreliable when the three points lie almost on a line. Then the area is the
> difference of two nearly equal products, and a rounding error can flip it. Volume 4,
> Chapter 5 deals with orientation tests whose sign is always right.

## At work: equal areas in equal times

In 1609 Kepler published the observation that the line from the Sun to a planet sweeps out
equal areas in equal times. The planet is fast when it is near the Sun and slow when it is
far away, and the products balance.

![A planet sweeps equal areas in equal times: each shaded sector takes the same time.](../images/ch03-kepler.svg)

During a short time $dt$ the planet moves by $\mathbf{v}\thinspace dt$, and the line sweeps the
triangle with the area $\frac12\thinspace \mathbf{x} \wedge \mathbf{v}\thinspace dt$. Kepler's law says that
$\mathbf{x} \wedge \mathbf{v}$ does not change with time. The product rule for derivatives
holds for the outer product too, because it holds for each component, so

$$
\frac{d}{dt}(\mathbf{x} \wedge \mathbf{v}) = \dot{\mathbf{x}} \wedge \mathbf{v} +
\mathbf{x} \wedge \dot{\mathbf{v}} = \mathbf{v} \wedge \mathbf{v} + \mathbf{x} \wedge
\mathbf{a}
$$

A dot means the derivative with respect to time, and $\mathbf{a}$ is the acceleration. The
first term is zero by rule 1. The second is zero if the acceleration points along
$\mathbf{x}$, toward the Sun or away from it. That is the whole proof. It never used the inverse
square law: *every* force that points to a fixed center sweeps equal areas. Newton saw in it
the evidence that the force on the planets comes from the Sun.

The program `code/examples/ch03_equal_areas.rs` follows a planet on an elongated orbit. It
proceeds as Newton's own proof does, in small steps of two kinds: a *kick* toward the Sun
that changes the velocity, and a *drift* along a straight line:

```rust
// A comet-like orbit: closest to the Sun at 0.5 AU, and fast there.
let mut position = Vector2::new(0.5, 0.0);
let mut velocity = Vector2::new(0.0, 10.5);
let steps_per_row = 1000;
let dt = 0.1 / f64::from(steps_per_row);

println!("time   distance   speed   area swept");
for row in 1..=8 {
    let mut swept = Bivector2::default();
    for _ in 0..steps_per_row {
        // Kick: the velocity changes toward the Sun.
        velocity += acceleration(position) * dt;
        // Drift: the planet moves on a straight line.
        let next = position + velocity * dt;
        swept += position.wedge(next) / 2.0;
        position = next;
    }
    let time = f64::from(row) * 0.1;
    println!(
        "{time:.1} y   {:.3} AU   {:5.2}   {:.6} AU²",
        position.length(),
        velocity.length(),
        swept.xy
    );
}
```

```text
time   distance   speed   area swept
0.1 y   0.710 AU    7.97   0.262500 AU²
0.2 y   0.972 AU    5.80   0.262500 AU²
0.3 y   1.122 AU    4.77   0.262500 AU²
0.4 y   1.153 AU    4.56   0.262500 AU²
0.5 y   1.068 AU    5.13   0.262500 AU²
0.6 y   0.863 AU    6.62   0.262500 AU²
0.7 y   0.579 AU    9.42   0.262500 AU²
0.8 y   0.559 AU    9.67   0.262500 AU²
```

The distance doubles, the speed drops by more than half, and the area stays the same in every
row, to the last printed digit. This is not because the steps are small. A kick adds a
multiple of $\mathbf{x}$ to $\mathbf{v}$, and a drift adds a multiple of $\mathbf{v}$ to
$\mathbf{x}$, and by rules 1 and 3 neither changes $\mathbf{x} \wedge \mathbf{v}$ *at all*.
The program obeys Kepler's law exactly, for any step size. Volume 2 returns to this
remarkable property, which belongs to the mechanics of Hamilton, in its Chapter 17.

Multiplied by the mass, $\mathbf{x} \wedge \mathbf{v}$ is the **angular momentum** of the
planet. In school it is a vector perpendicular to the orbit. Here it is the plane of the
orbit itself, with a size and a sense of turning, and it needs no third dimension.

## Common confusions

**"Which parallelogram is it?"** Two vectors determine an area, but an area does not
determine the vectors. $2\mathbf{e}_1 \wedge \mathbf{e}_2$, $\mathbf{e}_1 \wedge 2\mathbf{e}_2$ and $2\mathbf{e}_1 \wedge (\mathbf{e}_2 + 5\mathbf{e}_1)$ are the same
bivector. A bivector has a size and an orientation, but no shape.

**"Is a negative area smaller than zero?"** The sign is not a size. It compares the turning
with that of $\mathbf{e}_1 \wedge \mathbf{e}_2$, as the sign of a coordinate compares a
direction with that of the axis.

**"Is the wedge the same as the geometric product?"** No. The geometric product also contains
the dot product. For perpendicular vectors the dot product is zero, and then the two agree:
$\mathbf{e}_1 \wedge \mathbf{e}_2 = \mathbf{e}_1\mathbf{e}_2 = \mathbf{e} _{12}$. This is why
one name serves for both.

## Summary

- The outer product $\mathbf{a} \wedge \mathbf{b}$ is the oriented area between two vectors.
- Three rules, $\mathbf{a} \wedge \mathbf{a} = 0$, scaling and adding, force the sign rule
  $\mathbf{b} \wedge \mathbf{a} = -\mathbf{a} \wedge \mathbf{b}$ and the formula
  $a_1 b_2 - a_2 b_1$, the 2×2 determinant.
- Signed areas can be added. The area of a polygon is a sum over its edges, seen from any
  point.
- The sign tells left from right, and decides whether segments cross.
- $\mathbf{x} \wedge \mathbf{v}$ is constant for every force toward a center. That is
  Kepler's second law.

## Exercises

1. Find the area of the triangle with corners $(1, 1)$, $(4, 2)$ and $(2, 5)$ by hand, once
   with the origin as the point of view and once with the first corner.
   *Hint:* from the first corner, only one outer product is left.

2. Prove that the area of a polygon does not depend on the origin.
   *Hint:* replace each $\mathbf{p}_i$ by $\mathbf{p}_i + \mathbf{t}$ and multiply out. The
   extra terms contain the sum of all edges $\mathbf{p} _{i+1} - \mathbf{p}_i$, which is zero.

3. Solve $x\thinspace \mathbf{a} + y\thinspace \mathbf{b} = \mathbf{c}$ for the numbers $x$ and $y$ with outer
   products.
   *Hint:* take the outer product of both sides with $\mathbf{b}$: the unknown $y$ disappears.
   This is Cramer's rule.

4. Write a function that decides whether a point lies inside a triangle, whatever the order
   of the corners.
   *Hint:* the point must lie on the same side of all three edges.

5. Change the force in `ch03_equal_areas.rs` so that it points a little beside the Sun, for
   example by adding a small multiple of the velocity. What happens to the areas?
   *Hint:* compute $\mathbf{x} \wedge \mathbf{a}$ for your force. A drag, with a negative
   multiple, makes the areas shrink by the same factor in each row.
