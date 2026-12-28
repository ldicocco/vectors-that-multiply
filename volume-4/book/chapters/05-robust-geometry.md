# Chapter 5 · Robust Geometry

Three points, one question: does the path through them turn left or right? Volume 1 answers
it with the sign of $(\mathbf{b} - \mathbf{a}) \wedge (\mathbf{c} - \mathbf{a})$. If the
points are nearly in line, this area is tiny. Then the rounding errors are of the same size,
and the sign is a matter of luck.

A length that is slightly wrong does no harm. A sign that is wrong does. An algorithm that
builds a fence around points, or divides a surface into triangles, decides its next step
with such signs. If they contradict each other, it arrives at a shape that cannot exist, or
it crashes, or it runs forever. This chapter is about getting the sign right *every* time,
and paying for exactness only when it is needed.

**In this chapter you will learn:**

- why rounding errors break algorithms whose formulas are correct;
- a type of numbers that knows how wrong it can be;
- how to compute exactly with ordinary floats;
- how to combine the two, so that certainty costs a few nanoseconds;
- why four questions about lines, planes, circles and spheres are one operation.

## A picture of the damage

Take the line through the points $(12, 12)$ and $(24, 24)$, and ask about points near
$(\frac12, \frac12)$. The answer is easy: a point with $y > x$ is on one side, one with
$y < x$ on the other. Between ½ and 1, floats have a distance of $2^{-53}$. The program
moves the point in these smallest possible steps, and asks the formula of Volume 1:

```rust
/// Two points of the line `y = x`, and a point next to it: `i` and `j` count the
/// smallest steps that floats between ½ and 1 can make.
fn points(i: u32, j: u32) -> [Vector2; 3] {
    let step = f64::EPSILON / 2.0;
    let near = |i: u32| 0.5 + f64::from(i) * step;
    let (b, c) = (Vector2::new(12.0, 12.0), Vector2::new(24.0, 24.0));
    [Vector2::new(near(i), near(j)), b, c]
}

/// The formula of Volume 1, Chapter 3, with rounding.
fn plain([a, b, c]: [Vector2; 3]) -> Option<Ordering> {
    (b - a).wedge(c - a).xy.partial_cmp(&0.0)
}
```

The steps to the right are $i$, the steps upward $j$. The border between $+$ and $-$ should
be the diagonal of the picture. This is what comes out:

```text
+ left, - right, 0 on the line, according to plain floats:
  000000000000000000000000------------------------
  000000000000000000000000------------------------
  000000000000000000000000------------------------
  000000000000000000000000------------------------
  000000000000000000000000------------------------
  000000000000000000000000------------------------
  000000000000000000000000------------------------
  +++++++++00000000000000000000000000000000-------
  +++++++++00000000000000000000000000000000-------
  +++++++++00000000000000000000000000000000-------
  +++++++++00000000000000000000000000000000-------
  +++++++++00000000000000000000000000000000-------
  +++++++++00000000000000000000000000000000-------
  +++++++++00000000000000000000000000000000-------
  +++++++++00000000000000000000000000000000-------
  000000000--------000000000000000000000000-------
  000000000--------000000000000000000000000-------
  000000000--------000000000000000000000000-------
  000000000--------000000000000000000000000-------
  000000000--------000000000000000000000000-------
  000000000--------000000000000000000000000-------
  000000000--------000000000000000000000000-------
  000000000--------000000000000000000000000-------
  000000000--------000000000000000000000000-------
```

There is no diagonal. There are blocks. In most of them the formula claims that the point is
*on* the line, although it is not. The figure shows larger grids. The left one belongs to
the same two points, and the others to two other pairs of points on the line $y = x$. In
some places, the answer is not only undecided but the opposite of the truth.

![The answers of plain floats next to a line that is given by three different pairs of points. Blue: left. Red: right. White: on the line. The true border is the dashed diagonal.](../images/ch05-orientation.svg)

The size of the errors is no scandal. A point is misjudged only if its distance from the
line is below $10^{-14}$. The trouble is that the answers *contradict each other*. For three
points in line, one call may say "left" for $(a, b, c)$ and another one "left" for
$(c, b, a)$. No arrangement of three points in the plane has this property. An algorithm
that was proved correct for points knows nothing about such a situation.

Lutz Kettner, Kurt Mehlhorn, Sylvain Pion, Stefan Schirra and Chee Yap collected such
pictures and the resulting failures in *Classroom Examples of Robustness Problems in
Geometric Computations* (2004). The example above follows theirs.

A popular repair is to replace "greater than 0" by "greater than $10^{-9}$". It moves the
problem to another place. Now the points whose area is close to $10^{-9}$ are judged by
luck, and in addition the test depends on whether you measure in meters or in millimeters.

## A number that knows its error

Every operation on floats returns the exact result, rounded to the nearest float. For `f64`,
this changes it by at most a part $2^{-53}$ of its size. So the computer can keep an account
of its own errors. Next to each value, we store a bound for its distance from the true value:

```rust
/// A float that knows how wrong it can be: the true value differs by at most `error`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounded {
    /// The rounded value.
    pub value: f64,
    /// A bound for the distance to the true value.
    pub error: f64,
}

impl Bounded {
    /// A result that has just been rounded, with the errors it has inherited.
    fn rounded(value: f64, inherited: f64) -> Self {
        // Rounding changes a number by at most a part 2⁻⁵³, half of `EPSILON`. The last
        // factor makes up for the rounding of the bound itself.
        let error = inherited + value.abs() * (f64::EPSILON / 2.0);
        Self {
            value,
            error: error * (1.0 + 4.0 * f64::EPSILON),
        }
    }

    /// The sign of the true value, or `None` if the error could have changed it.
    pub fn sign(self) -> Option<Ordering> {
        let certain = self.value.abs() > self.error || self.error == 0.0;
        // Not `total_cmp`, for which -0.0 is smaller than 0.0.
        self.value.partial_cmp(&0.0).filter(|_| certain)
    }
}

impl Add for Bounded {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::rounded(self.value + rhs.value, self.error + rhs.error)
    }
}

impl Mul for Bounded {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let (a, b) = (self.value.abs(), rhs.value.abs());
        let inherited = a * rhs.error + b * self.error + self.error * rhs.error;
        Self::rounded(self.value * rhs.value, inherited)
    }
}
```

For a sum, the two bounds are added. For a product, $(a \pm \alpha)(b \pm \beta)$ is wrong
by at most $a\beta + b\alpha + \alpha\beta$. In both cases the new rounding error is added.
The bound itself is computed with floats too, and could be rounded down. The factor at the
end takes care of this.

At the end of a calculation, the method `sign` compares. If the value is larger than its
bound, the true value has the same sign. If not, the answer is `None`: *I do not know.*
That is more than a float ever says.

> [!NOTE]
> The method `sign` first used `total_cmp`, the comparison that is recommended for sorting
> floats. The test at the end of this chapter failed. For `total_cmp`, the number $-0.0$ is
> smaller than $0.0$, and a sum that was exactly zero was called negative.

## Exact arithmetic with floats

What do we do in the case of `None`? We compute the same formula again, without any rounding.
You might think of fractions, or of whole numbers with hundreds of digits. There is a more
elegant way, which uses the floating-point unit itself.

When two floats are added, the rounding error is itself a float. And one can compute it:

```rust
/// The rounded sum, and what was lost: `a + b = sum + error`, exactly.
pub fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let sum = a + b;
    // The part of `b` that arrived in the sum, and the part of `a`.
    let from_b = sum - a;
    let from_a = sum - from_b;
    (sum, (a - from_a) + (b - from_b))
}

/// The rounded product, and what was lost: `a * b = product + error`, exactly.
pub fn two_product(a: f64, b: f64) -> (f64, f64) {
    let product = a * b;
    // `mul_add` rounds only once, at the end.
    (product, a.mul_add(b, -product))
}
```

Read `two_sum` as if there were no rounding. Then `from_b` is $b$, `from_a` is $a$, and the
result of the last line is zero. *With* rounding, it is exactly what was lost. This is a
theorem about floating-point numbers, found by Ole Møller and by Donald Knuth. For the
product, processors have an instruction that computes $ab + c$ and rounds only once.
`a.mul_add(b, -product)` is the difference between the true product and the rounded one, and
it fits into a float.

So a number can be written as a sum of several floats, such as $1 + 10^{-30}$, which no
single float can represent. Such a sum is called an *expansion*:

```rust
/// A number as an exact sum of floats that do not overlap, with the smallest first.
#[derive(Clone, Debug, Default)]
pub struct Expansion {
    parts: Vec<f64>,
}

impl From<f64> for Expansion {
    fn from(number: f64) -> Self {
        Self::default().plus(number)
    }
}

impl Expansion {
    /// Adds one float. What each sum loses becomes a part of its own.
    fn plus(self, number: f64) -> Self {
        let mut carry = number;
        let mut parts = Vec::with_capacity(self.parts.len() + 1);
        for part in self.parts {
            let (sum, error) = two_sum(carry, part);
            parts.push(error);
            carry = sum;
        }
        parts.push(carry);
        parts.retain(|&part| part != 0.0);
        Self { parts }
    }

    /// Is the number positive, negative or zero? The largest part decides.
    pub fn sign(&self) -> Ordering {
        match self.parts.last() {
            Some(&largest) if largest > 0.0 => Ordering::Greater,
            Some(_) => Ordering::Less,
            None => Ordering::Equal,
        }
    }

    /// The parts, with the smallest first.
    pub fn parts(&self) -> &[f64] {
        &self.parts
    }
}

impl Add for Expansion {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        rhs.parts.into_iter().fold(self, Self::plus)
    }
}

impl Neg for Expansion {
    type Output = Self;

    fn neg(self) -> Self {
        let parts = self.parts.into_iter().map(|part| -part).collect();
        Self { parts }
    }
}

impl Mul for Expansion {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let pairs = self
            .parts
            .iter()
            .flat_map(|&a| rhs.parts.iter().map(move |&b| two_product(a, b)));
        pairs.fold(Self::default(), |sum, (product, error)| {
            sum.plus(error).plus(product)
        })
    }
}

impl Coefficient for Expansion {
    fn is_zero(&self) -> bool {
        self.parts.is_empty()
    }
}
```

`plus` carries a float through all parts. At each part, the sum goes on and the error stays.
To multiply, take all pairs, and add up the products and their errors. Nothing is ever lost.
The parts do not overlap, so the last one is larger than all others together, and its sign
is the sign of the number.

This method comes from Jonathan Richard Shewchuk, *Adaptive Precision Floating-Point
Arithmetic and Fast Robust Geometric Predicates* (1997). His version is faster than ours. It
avoids the lists, and uses the first approximation instead of starting again.

The method works as long as no number becomes too large or too small for a float. For
coordinates between about $10^{-48}$ and $10^{50}$ in size, or zero, there is no danger. And
note what "exact" means here. The *input* is taken at face value. If the points were rounded
before, the answer is right for the rounded points.

## First quick, then exact

Now combine the two. A question is a formula whose sign we want to know. It is written once,
for any type of coefficients:

```rust
/// A formula whose sign answers a question, for any type of numbers.
pub trait Question {
    /// The value of the formula.
    fn value<T: Coefficient + From<f64>>(&self) -> T;

    /// The sign of the exact value.
    fn sign(&self) -> Ordering {
        // Nearly always, the first attempt is enough.
        self.value::<Bounded>()
            .sign()
            .unwrap_or_else(|| self.value::<Expansion>().sign())
    }
}

/// The difference of two floats, without rounding if `T` allows it.
fn difference<T: Coefficient + From<f64>>(a: f64, b: f64) -> T {
    T::from(a) + -T::from(b)
}
```

The method `sign` evaluates it with `Bounded`. Only if this does not give an answer does it
evaluate the formula again, with `Expansion`. The question about left and right looks like
this:

```rust
/// Does the path through three points turn left? The area `(b - a) ∧ (c - a)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn(pub [Vector2; 3]);

impl Question for Turn {
    fn value<T: Coefficient + From<f64>>(&self) -> T {
        let [a, b, c] = self.0;
        let left = difference::<T>(b.x, a.x) * difference(c.y, a.y);
        let right = difference::<T>(b.y, a.y) * difference(c.x, a.x);
        left + -right
    }
}
```

There is a subtle point in the first line. The difference $b - a$ is a formula too, and it
can be rounded. An expansion of the already rounded difference would be exact arithmetic
with wrong numbers. So the coordinates are converted first, and subtracted afterward.

| One sign | Plain floats | `Turn` |
|---|---|---|
| points in random places | 0.5 ns (0.5 to 0.7) | 3.3 ns (3.1 to 4.2) |
| points along a road | 0.5 ns (0.4 to 0.8) | 138 ns (123 to 171) |

(Apple M4 Pro, Rust 1.101, `ch05_convex_hull times`.)

If the points are scattered, the exact calculation practically never happens, and certainty
costs three nanoseconds. For points nearly in line it happens often, and is expensive. In
that case plain floats would have given a quick and wrong answer.

## Four questions, one operation

There are relatives of this question in space and for circles. They are the working parts of
nearly every program that builds meshes:

- On which side of the plane through $\mathbf{a}$, $\mathbf{b}$, $\mathbf{c}$ is
  $\mathbf{d}$?
- Is $\mathbf{d}$ inside of the circle through $\mathbf{a}$, $\mathbf{b}$, $\mathbf{c}$?
- Is $\mathbf{e}$ inside of the sphere through four points?

Textbooks give a determinant for each. In geometric algebra all are the same operation. The
first is a volume,

$$
(\mathbf{b}-\mathbf{a})\wedge(\mathbf{c}-\mathbf{a})\wedge(\mathbf{d}-\mathbf{a})
$$

For the circle, remember Volume 1, Chapter 19. Lift each point of the plane to a paraboloid,
to the height $x^2 + y^2$ above it. Then points on a circle are lifted to points in a common
plane, and points inside of the circle lie below that plane. So *inside a circle* becomes
*on which side of a plane*, and the answer is the volume of the three lifted vectors, seen
from the fourth point. The sphere works the same way, one dimension higher.

```rust
crate::algebra! {
    /// Four independent directions. The squares do not matter for outer products.
    pub G4: [e1 = 1, e2 = 1, e3 = 1, e4 = 1]
}

/// The outer product of as many vectors as the algebra has directions.
fn outer<A: Algebra, T: Coefficient + From<f64>, const N: usize>(
    vectors: [[T; N]; N],
) -> T {
    let volume = Blade::from_bits((1 << N) - 1);
    let vectors = vectors.map(|vector| -> Sparse<A, T> {
        (0..).map(Blade::vector).zip(vector).collect()
    });
    let product = vectors.into_iter().reduce(|a, b| a.wedge(&b));
    let coefficient = product.and_then(|p| p.get(volume).cloned());
    coefficient.unwrap_or_else(|| T::from(0.0))
}

/// On which side of the plane through `a`, `b` and `c` does `d` lie? Positive if `d`
/// sees them in counterclockwise order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side(pub [Vector3; 4]);

impl Question for Side {
    fn value<T: Coefficient + From<f64>>(&self) -> T {
        let [a, b, c, d] = self.0;
        let from_a = |p: Vector3| {
            [
                difference(p.x, a.x),
                difference(p.y, a.y),
                difference(p.z, a.z),
            ]
        };
        outer::<G3, T, 3>([b, c, d].map(from_a))
    }
}

/// Is `d` inside the circle through `a`, `b` and `c`? Positive if it is, for three
/// points in counterclockwise order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InCircle(pub [Vector2; 4]);

impl Question for InCircle {
    fn value<T: Coefficient + From<f64>>(&self) -> T {
        let [a, b, c, d] = self.0;
        // Lift the points to a paraboloid that touches the plane in `d`.
        let lift = |p: Vector2| {
            let (x, y) = (difference::<T>(p.x, d.x), difference::<T>(p.y, d.y));
            let square = x.clone() * x.clone() + y.clone() * y.clone();
            [x, y, square]
        };
        outer::<G3, T, 3>([a, b, c].map(lift))
    }
}

/// Is `e` inside the sphere through the other points? Positive if it is, for four
/// points for which [`Side`] is positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InSphere(pub [Vector3; 5]);

impl Question for InSphere {
    fn value<T: Coefficient + From<f64>>(&self) -> T {
        let [a, b, c, d, e] = self.0;
        let lift = |p: Vector3| {
            let [x, y, z]: [T; 3] = [
                difference(p.x, e.x),
                difference(p.y, e.y),
                difference(p.z, e.z),
            ];
            let squares = [&x, &y, &z].map(|x| x.clone() * x.clone());
            let [xx, yy, zz] = squares;
            [x, y, z, xx + yy + zz]
        };
        // Four lifted points span the opposite orientation of the three in the plane.
        -outer::<G4, T, 4>([a, b, c, d].map(lift))
    }
}
```

The function `outer` multiplies the vectors with the sparse engine of Chapter 1. It accepts
numbers of any type, and here they are bounded floats or exact expansions. We have written
no determinant. For a library that answers millions of such questions, one would generate the
formulas as in Chapter 3. That is Exercise 5.

The test does not trust any of this. It uses points with whole-number coordinates, many of
them nearly or exactly in special position, and compares the signs with determinants in
integers of 128 bits. For small whole numbers these are exact, and they have nothing in
common with our code:

```rust
/// The determinant in whole numbers with 128 bits, as an independent judge.
fn determinant<const N: usize>(rows: [[i128; N]; N]) -> i128 {
    fn expand(rows: &[Vec<i128>]) -> i128 {
        let Some((first, rest)) = rows.split_first() else {
            return 1;
        };
        let without = |column: usize| -> Vec<Vec<i128>> {
            let drop = |row: &Vec<i128>| {
                let mut row = row.clone();
                row.remove(column);
                row
            };
            rest.iter().map(drop).collect()
        };
        let terms = first.iter().enumerate().map(|(i, x)| {
            let sign = if i % 2 == 0 { 1 } else { -1 };
            sign * x * expand(&without(i))
        });
        terms.sum()
    }
    expand(&rows.map(|row| row.to_vec()))
}

/// A whole number of at most `bits` bits, or one that is close to `near`.
fn whole(random: &mut Random, bits: i32, near: Option<f64>) -> f64 {
    let size = 2.0_f64.powi(bits);
    match near {
        Some(x) => x + random.between(-2.0, 3.0).floor(),
        None => random.between(-size, size).floor(),
    }
}

#[test]
fn signs_agree_with_whole_numbers() {
    let mut random = Random::new(51);
    let int = |x: f64| x as i128;
    let mut zeros = 0;
    for round in 0..2000 {
        // Three points of the plane that are nearly in line.
        let [ax, ay, dx, dy] = [(); 4].map(|()| whole(&mut random, 40, None));
        let (a, b) = (Vector2::new(ax, ay), Vector2::new(ax + dx, ay + dy));
        let c = Vector2::new(
            whole(&mut random, 0, Some(ax + 2.0 * dx)),
            whole(&mut random, 0, Some(ay + 2.0 * dy)),
        );
        let exact = determinant([
            [int(b.x) - int(a.x), int(b.y) - int(a.y)],
            [int(c.x) - int(a.x), int(c.y) - int(a.y)],
        ]);
        assert_eq!(Turn([a, b, c]).sign(), exact.cmp(&0), "round {round}");
        zeros += u32::from(exact == 0);

        // Five points of space on a small grid, where coincidences are common.
        let bits = if round % 2 == 0 { 1 } else { 20 };
        let points = [(); 5].map(|()| {
            Vector3::from([(); 3].map(|()| whole(&mut random, bits, None)))
        });
        let row = |p: Vector3, q: Vector3| {
            [
                int(p.x) - int(q.x),
                int(p.y) - int(q.y),
                int(p.z) - int(q.z),
            ]
        };
        let [a, b, c, d, e] = points;
        let exact = determinant([b, c, d].map(|p| row(p, a)));
        assert_eq!(Side([a, b, c, d]).sign(), exact.cmp(&0));
        let lift = |p| {
            let [x, y, z] = row(p, e);
            [x, y, z, x * x + y * y + z * z]
        };
        let exact = -determinant([a, b, c, d].map(lift));
        assert_eq!(InSphere(points).sign(), exact.cmp(&0));

        let flat = points.map(|p| Vector2::new(p.x, p.y));
        let [a, b, c, d, _] = flat;
        let lift = |p: Vector2| {
            let (x, y) = (int(p.x) - int(d.x), int(p.y) - int(d.y));
            [x, y, x * x + y * y]
        };
        let exact = determinant([a, b, c].map(lift));
        assert_eq!(InCircle([a, b, c, d]).sign(), exact.cmp(&0));
    }
    assert!(zeros > 10, "the difficult cases must occur: {zeros}");
}
```

## At work: a fence along a road

Surveyors have set 200 marks along a straight road, and want the shortest fence around all of
them. This is the *convex hull*. A well-known method sorts the marks from left to right and
goes along them. When the path turns right at a mark, the mark is inside of the fence, and
is taken away again. Walking forth gives the lower half of the fence, walking back the upper
half.

```rust
/// The corners of the convex hull in counterclockwise order.
///
/// `turns_left` says whether the path through three points turns left.
fn hull(marks: &[Vector2], turns_left: impl Fn([Vector2; 3]) -> bool) -> Vec<Vector2> {
    let mut marks = marks.to_vec();
    marks.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |points: &mut dyn Iterator<Item = Vector2>| {
        let mut chain: Vec<Vector2> = Vec::new();
        for point in points {
            // Go back until the new point lies to the left of the last edge.
            while let [.., a, b] = chain[..]
                && !turns_left([a, b, point])
            {
                chain.pop();
            }
            chain.push(point);
        }
        // The last point is the first one of the other half.
        chain.pop();
        chain
    };
    let lower = half(&mut marks.iter().copied());
    let upper = half(&mut marks.iter().rev().copied());
    [lower, upper].concat()
}
```

The only thing that this function wants to know about geometry is whether three points turn
left. It gets the answer from a closure, so that we can run it with plain floats and with
exact signs. On a straight road, everything depends on that answer. The marks are in line,
except that their coordinates were rounded:

```rust
/// Marks along a straight road, rounded to floats: they are in line up to rounding
/// errors.
fn road(random: &mut Random) -> Vec<Vector2> {
    let (start, direction) = (Vector2::new(0.5, 0.3), Vector2::new(0.7, 0.1));
    let mark = |_| start + direction * random.between(0.0, 1.0);
    (0..200).map(mark).collect()
}
```

Afterward, an inspector checks the fence, with exact signs. Does each corner turn left, and
is no mark outside?

```rust
/// How many corners do not turn left, and how many marks are outside of the fence?
fn faults(hull: &[Vector2], marks: &[Vector2]) -> (usize, usize) {
    let next = |k: usize| hull.iter().copied().cycle().skip(k);
    let corners = hull.iter().copied().zip(next(1)).zip(next(2));
    let bends = corners.filter(|&((a, b), c)| !exact([a, b, c])).count();
    let is_outside = |&&mark: &&Vector2| {
        let mut edges = hull.iter().copied().zip(next(1));
        edges.any(|(a, b)| Turn([a, b, mark]).sign() == Ordering::Less)
    };
    (bends, marks.iter().filter(is_outside).count())
}
```

```text
200 marks on a road, 100 roads       plain    exact
corners of all fences                  947     1155
corners that do not turn left            0        0
marks outside of their fence           897        0
roads with a wrong fence                93        0

marks on a road:    12570 of 19800 signs were certain at once
scattered marks:    9998 of 9998
```

With plain floats, 93 of 100 fences leave marks outside. All corners turn left, so the
result *looks* like a hull, and no program would notice. That is the dangerous kind of
error. With exact signs, all fences are right. The first one is not a fence with a small
error of rounding. It is the answer to a different question.

Does it matter, if the marks outside are off by $10^{-16}$ of a meter? For the fence, no.
But suppose the next step of the program divides the area between the fence and the marks
into triangles, and relies on every mark being inside. Then it matters whether this is true,
and not by how much it is false. Programs for meshes, maps and machining are built from such
steps, one on top of the other.

The last two lines say how often the quick test was enough. Along the road it was in 63% of
the cases, and for scattered marks in all of them.

## Common confusions

**"Use more digits, and the problem goes away."** It gets rarer, which makes it harder to
find. With any fixed number of digits, there are points for which they are not enough.

**"Exact arithmetic makes the result exact."** It makes the *decision* consistent with the
input. A measured point has an error of millimeters, before and after.

**"Rust is safe, so this cannot happen."** Memory safety does not protect against a wrong
sign. The function `hull` never crashes. It returns something wrong.

**"Then I should use exact numbers everywhere."** Only where a sign decides about the
structure of something. For positions, lengths and angles, ordinary floats are right.

## Summary

- Near the border between two answers, rounding errors decide, and the answers contradict
  each other. Algorithms that rely on them can fail, even if the errors are tiny.
- `Bounded` carries a bound for its error through a calculation. If the value is larger than
  the bound, the sign is certain.
- The error of a sum or a product of floats is a float, and can be computed. An expansion is
  an exact number made of such parts.
- A question is a formula that is generic over its numbers: first evaluated with bounds, and
  only if necessary exactly.
- Orientation in the plane and in space, and the tests for circle and sphere, are signs of
  outer products, of plain or of lifted points.

## Exercises

1. Show with a calculation on paper that `two_sum(1.0, 1e-30)` returns `(1.0, 1e-30)`. What
   are `from_b` and `from_a`? *Hint:* $1 + 10^{-30}$ is rounded to 1.

2. Find three points for which `plain` answers "left" for $(a, b, c)$ and also for
   $(c, b, a)$. *Hint:* search the grid of 256 by 256 points in `ch05_orientation_map`.
   About one in 230 of them does it. The small map in the text has none. Can this happen
   with `Turn`?

3. Sort the marks of the road along the *direction* of the road instead of by $x$. Is the
   comparison of two marks still exact? *Hint:* the inner product with the direction is
   rounded. Write it as a `Question`.

4. Write a `Question` that says which of two points is closer to a third. *Hint:* the
   difference of two squared distances. No square root is needed, which is fortunate, since
   the root of an expansion is not an expansion.

5. Generate the formula of `Side` with the generator of Chapter 3, and use it in
   `value`. How much faster does the first, quick evaluation get? *Hint:* the layouts are
   three vectors of `G3`, and the result has one number.

6. The bound in `Bounded` is computed at run time. Shewchuk computes it once for the whole
   formula: the sign of `Turn` is right if the area is larger than $c$ times the sum of the
   sizes of the two products, with a constant $c$ of about $3 \cdot 2^{-53}$. Explain where
   the 3 comes from. *Hint:* each of the two products contains two differences and one
   multiplication. What else is rounded, and what does it depend on?
