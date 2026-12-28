# Chapter 3 · Fields on a Grid

A weather model does not know the wind everywhere. It knows it at the points of a grid, a
few kilometers apart. The same is true for a program that calculates the field in a cable,
the currents in a motor or the waves around an antenna. Such programs replace derivatives by
differences between neighbors. That is easily said, and there is an obvious way to do it:
all components at all points, and half the difference between the left and the right
neighbor.

It works, more or less. But the obvious way has blind spots. There are fields that jump
wildly from point to point, and the program takes them for constant. There is a better way,
and it costs nothing. You only have to ask where on the grid a vector *lives*, and where a
bivector. The answer follows from the last chapter. Then the fundamental theorem holds on
the grid without any error, and so does the law that the edge of an edge is empty.

**In this chapter you will learn:**

- where on a grid each grade of a field belongs, and why;
- how the boundary of a cell defines a derivative, with the signs that we already have;
- which laws hold exactly on a grid, and which only approximately;
- how to calculate the field in a cable, slowly by relaxation and quickly by conjugate
  gradients;
- how to tell an error of the grid from an error of the program.

## Where things live

What is a vector field good for, in the end? You walk along a path and add up
$d\mathbf{x} \cdot \mathbf{v}$. What about a field of bivectors? You take a surface and add
up how much of the field goes through it. And a density is added up over a volume. So let us
store these sums directly:

- a number belongs to a **point**;
- the part of a vector along $\mathbf{e}_1$ belongs to an **edge** in this direction, as the
  sum along the edge;
- the part of a bivector in the plane $\mathbf{e} _{12}$ belongs to a **face** in this plane;
- the part along $\mathbf{e} _{123}$ belongs to a **cell**.

Each point of the grid owns everything that starts there and goes in the positive
directions. In the plane this is the point itself, two edges and one face. In space it is
one point, three edges, three faces and one cell, eight things. These are the eight blades
of the algebra. So a blade is an address on the grid, and that makes the data structure
simple:

```rust
/// A field on a grid with `D` directions: a list of numbers for each blade that occurs.
///
/// The number for `e1` at a point belongs to the *edge* that leaves the point along
/// `e1`, the number for `e12` to the *face* between two such edges, and so on. The grid
/// closes in itself: after the last point of a row comes the first.
///
/// A blade whose numbers are all zero may be stored or not, and `==` sees the
/// difference.
#[derive(Clone, Debug, PartialEq)]
pub struct GridField<T, const D: usize> {
    size: [usize; D],
    parts: BTreeMap<Blade, Vec<T>>,
}
```

There is a list of numbers for every blade that occurs. A field of numbers has one list, a
field of vectors in space has three. The constant `D` is the number of directions, and the
type of the numbers is free. We will use whole numbers soon.

![On the left, a point of the grid with its two edges and its face. In the middle, the four edges around a face with their signs. On the right, the four edges at a point with their signs.](../images/ch03-places.svg)

## A boundary with signs

Now the derivative. The rotation of a field, added up over a face, is the circulation around
it. That was Green's theorem. On the grid we turn it around and use it as the *definition*:

$$
(\nabla \wedge \mathbf{v})_{\text{face}} = v_{\text{bottom}} + v_{\text{right}} - v_{\text{top}} - v_{\text{left}}
$$

The top and the left edge have a minus sign, because we walk around the face
counterclockwise and pass them against their direction. In the same way, the gradient of a
field of numbers on an edge is the number at its end minus the number at its start, and the
$\nabla \wedge B$ of a bivector field in a cell is the sum over its six faces, with signs.

How does a program know the signs? Write the top edge minus the bottom edge as a difference
in the direction $\mathbf{e}_2$, applied to the component along $\mathbf{e}_1$. The product
of these two is $\mathbf{e}_2\thinspace \mathbf{e}_1 = -\mathbf{e} _{12}$. The result belongs to the
blade $\mathbf{e} _{12}$, and it has a minus sign. This is the geometric product of blades
from Volume 1, Chapter 10, and nothing more:

$$
\nabla F = \sum_k \mathbf{e}_k \left(\text{difference of } F \text{ in the direction } k\right)
$$

There are two possible differences, to the next point or from the previous one. The picture
decides between them. If the blade does not contain $\mathbf{e}_k$ yet, the grade rises, and
we need the two opposite sides of the larger cell. They start at this point and at the *next*
one. If the blade contains $\mathbf{e}_k$ already, the grade falls. Then the question is,
for a vector and a point: how much leaves the point? This is what the edge starting here
carries away, minus what the edge from the *previous* point brings. So the rule is: *forward
if the grade rises, backward if it falls.*

```rust
impl<T: Scalar, const D: usize> GridField<T, D> {
    /// The vector derivative `∇F` for a distance of 1 between the points.
    pub fn nabla(&self) -> Self {
        self.derivative(|_| true)
    }

    /// The half that raises the grade, `∇ ∧ F`: sums around the boundary of each cell.
    pub fn outer(&self) -> Self {
        self.derivative(|raises| raises)
    }

    /// The half that lowers the grade, `∇ · F`: what leaves a point, an edge, a face.
    pub fn inner(&self) -> Self {
        self.derivative(|raises| !raises)
    }

    fn derivative(&self, wanted: impl Fn(bool) -> bool) -> Self {
        let mut result = Self::zero(self.size);
        // How far apart two neighbors are in the lists.
        let mut stride = 1;
        for (size, k) in self.size.into_iter().zip(0..) {
            let row = stride * size;
            let e = Blade::vector(k);
            for (&blade, part) in &self.parts {
                let raises = e.common(blade) == Blade::SCALAR;
                if !wanted(raises) {
                    continue;
                }
                let sign = match e.order_sign(blade) {
                    1.. => T::ONE,
                    _ => -T::ONE,
                };
                let target = result.part_mut(e.symmetric_difference(blade));
                for (target, here) in target.chunks_mut(row).zip(part.chunks(row)) {
                    let (first, others) = here.split_at(stride);
                    let next = others.iter().chain(first);
                    let (others, last) = here.split_at(row - stride);
                    let previous = last.iter().chain(others);
                    // The difference to the next point if the grade rises, and from the
                    // previous one if it falls.
                    if raises {
                        let pairs = next.zip(here);
                        for (x, (&b, &a)) in target.iter_mut().zip(pairs) {
                            *x += (b - a) * sign;
                        }
                    } else {
                        let pairs = here.iter().zip(previous);
                        for (x, (&b, &a)) in target.iter_mut().zip(pairs) {
                            *x += (b - a) * sign;
                        }
                    }
                }
            }
            stride = row;
        }
        result
    }
}
```

Much of the code deals with neighbors in a flat list. The mathematics is in three places:
`raises` asks if the blade contains the direction, `order_sign` is the sign of the product,
and `symmetric_difference` finds the blade that it gives. The grid closes in itself. After
the last point of a row comes the first, as on a map of the world whose left edge touches
its right edge. Real walls can be put on top of this, as you will see.

The functions `outer` and `inner` are the two halves of $\nabla$. The distance between two
points is 1 here. For a real distance $h$, each derivative must be divided by $h$, and we
will do that where it is needed.

## Exactly zero

Apply $\nabla \wedge$ twice to a field of numbers. The first time gives differences along
the edges. The second time we walk around a face and add up four differences. We come back
to the point where we started, so the sum is zero. Not approximately zero: every number
occurs twice, with opposite signs. For a field of vectors,
$\nabla \wedge \nabla \wedge \mathbf{v}$ adds up the circulations around the six faces of a
cube, and every edge of the cube belongs to two faces that pass it in opposite directions.

With whole numbers, there is no rounding, and the test is an equality. We fill a small grid
in space with random numbers on all points, edges, faces and cells:

```rust
let f = random_field([6, 5, 4], 31);
println!("largest number in space");
println!("  F                {:3}", largest(&f));
println!("  ∇∧F              {:3}", largest(&f.outer()));
println!("  ∇∧(∇∧F)          {:3}", largest(&f.outer().outer()));
println!("  ∇·F              {:3}", largest(&f.inner()));
println!("  ∇·(∇·F)          {:3}", largest(&f.inner().inner()));
```

```text
largest number in space
  F                  9
  ∇∧F               45
  ∇∧(∇∧F)            0
  ∇·F               31
  ∇·(∇·F)            0
```

This is $\nabla \wedge \nabla = 0$ from Chapter 1, without a limit and without an error. For
the other half, $\nabla \cdot \nabla \cdot F = 0$ holds too. Read backward, the picture is
the same.

Stokes' theorem is as exact. Add up the rotation over a patch of several faces, and the
inner edges cancel, as in the picture with the boxes of Chapter 2. What remains is the way
around the patch:

```rust
// The rotation in a patch of 3 by 2 faces, and the way around the patch.
let v = random_field([8, 7], 32).grade(1);
let (e1, e2, face) = (Blade::vector(0), Blade::vector(1), Blade::from_bits(0b11));
let rotation = v.outer();
let inside: i64 = (2..5)
    .flat_map(|i| (3..5).map(move |j| [i, j]))
    .map(|point| rotation.at(face, point))
    .sum();
let bottom_and_top = (2..5).map(|i| v.at(e1, [i, 3]) - v.at(e1, [i, 5]));
let right_and_left = (3..5).map(|j| v.at(e2, [5, j]) - v.at(e2, [2, j]));
let around: i64 = bottom_and_top.chain(right_and_left).sum();
println!("\nrotation inside {inside}, circulation around {around}");
```

```text
rotation inside 21, circulation around 21
```

The numbers were random. Nothing about them was smooth. The theorem does not need it.

### What the obvious way does not see

In the obvious way, everything is stored at the points, and the slope at a point is half the
difference between the next point and the previous one. It is even more accurate than a
difference between neighbors. Its weakness is that the value at the point itself does not
occur. Here is a field for which this matters, a checkerboard of 1 and $-1$:

```rust
let sign = |_, [i, j]: [usize; 2]| if (i + j) % 2 == 0 { 1.0 } else { -1.0 };
let board = GridField::from_fn([8, 8], [POINT], sign);
let size = |x: GridField<f64, 2>| x.dot(&x);
let (naive, edges) = (naive_gradient(&board), board.outer());
println!("\na checkerboard, sum of squares: {}", size(board));
println!("  gradient, all at the points   {}", size(naive));
println!("  gradient, on the edges        {}", size(edges));
```

```text
a checkerboard, sum of squares: 64
  gradient, all at the points   0
  gradient, on the edges        512
```

For the central differences, the wildest field that exists on this grid is a constant. A
simulation with them can fill up with such patterns, because the equations do not notice
them. The derivative on the edges sees a jump of 2 on each of the 128 edges.

### What is approximate

If all this is exact, where is the error? It is in the word "sum along the edge". The
derivatives connect such sums without an error. But to compare them with a real field, you
need values at points, and the average along an edge is not the value at its end. There is a
second place. Look at the three pictures of the figure again. The number $v$ on an edge is
used twice: once as the sum *along* the edge, for $\nabla \wedge$, and once as the flow *out
of* the point, through a wall that crosses the edge, for $\nabla \cdot$. For a real field,
these are different sums. One is a length times a component, the other an area times the
same component. Equating them, with the right factor, is an approximation, and it is the
only one.

This separation is the central idea of what is called *discrete exterior calculus*: the
topology is exact, and the approximation is in the metric, in lengths and areas. In our
notation, the topology is the pattern of the signs. On a square grid the factor is a power
of $h$. On a grid of triangles it takes some care, and Volume 4 will come back to it.

## At work: a square cable

**Electrical engineering.** An antenna cable has a metal rod inside and a metal tube
outside, with an insulator in between. Apply a voltage between the two. Which charge
collects on the rod, per meter? This number, the *capacitance*, decides how waves travel in
the cable, and whether they are reflected at the plug. For a round cable there is a formula.
Here is one with a square cross section, for which there is no simple one.

Chapter 4 will explain the physics properly. We need only two facts. The electric field is
minus the gradient of a potential, $\mathbf{E} = -\nabla\phi$, and between the metal parts
there are no charges, so $\nabla \cdot \mathbf{E} = 0$. Together:

$$
\nabla^2 \phi = 0
$$

On the metal, the potential is constant: 1 on the rod and 0 on the tube. The unknowns are
the values at all points in between.

```rust
/// The cross section of a cable: at some points, the potential is given by the metal.
struct Cable {
    points: usize,
    /// 1 on the inner conductor, 0 on the outer one, `None` in between.
    metal: fn([f64; 2]) -> Option<f64>,
}

/// A square tube with a square rod inside, half as wide.
fn square([x, y]: [f64; 2]) -> Option<f64> {
    match x.abs().max(y.abs()) {
        r if r <= 0.5 => Some(1.0),
        r if r >= 1.0 => Some(0.0),
        _ => None,
    }
}

/// The same with circles.
fn round([x, y]: [f64; 2]) -> Option<f64> {
    match x * x + y * y {
        r2 if r2 <= 0.25 => Some(1.0),
        r2 if r2 >= 1.0 => Some(0.0),
        _ => None,
    }
}
```

The metal takes care of the walls. A point of the metal has a given potential, and we only
have to leave it out of the calculation:

```rust
impl Cable {
    /// The potential of the metal at a point of the grid, which reaches from -1 to 1.
    fn metal(&self, point: [usize; 2]) -> Option<f64> {
        let middle = (self.points / 2) as f64;
        (self.metal)(point.map(|i| (i as f64 - middle) / middle))
    }

    /// A field with the given number at every point, and zero in the metal.
    fn free(&self, value: impl Fn([usize; 2]) -> f64) -> Field {
        Field::from_fn([self.points; 2], [POINT], |_, point| {
            match self.metal(point) {
                Some(_) => 0.0,
                None => value(point),
            }
        })
    }

    /// The potential of the metal, and zero in between.
    fn start(&self) -> Field {
        Field::from_fn([self.points; 2], [POINT], |_, point| {
            self.metal(point).unwrap_or(0.0)
        })
    }
}
```

### Relaxation

On the grid, $\nabla\nabla\phi$ at a point is the sum of the four neighbors minus four times
the value itself. If it is zero, *the value is the average of its neighbors*. This suggests
a method. Replace every value by the average of its neighbors, and repeat until nothing
changes:

```rust
impl Cable {
    /// What `∇²φ` leaves over at the points between the metal.
    fn error(&self, potential: &Field) -> Field {
        let laplacian = potential.nabla().nabla();
        self.free(|point| laplacian.at(POINT, point))
    }

    /// Replaces every value by the average of its four neighbors, again and again.
    fn relax(&self, tolerance: f64) -> (Field, u32) {
        let mut potential = self.start();
        let mut error = self.error(&potential);
        let goal = error.dot(&error) * tolerance * tolerance;
        let mut steps = 0;
        while error.dot(&error) > goal {
            potential.add_scaled(&error, 0.25);
            error = self.error(&potential);
            steps += 1;
        }
        (potential, steps)
    }
}
```

The method is called **relaxation**, and it is what nature does with a hot plate. Each step
is a small piece of time in which the heat flows to the neighbors. It also has the slowness
of heat. A change travels only one point per step and gets lost in the averages on its way.
To cross a grid with $n$ points in each direction, it needs a number of steps proportional
to $n^2$.

### Conjugate gradients

There is a better method. The equation $\nabla^2\phi = 0$ is also the condition for a
minimum. Among all fields with the given values on the metal, the solution has the smallest
sum of squares of the differences over all edges, which means the smallest energy. So we
look for the lowest point of a valley, in a space with as many dimensions as there are
unknowns.

Relaxation always walks in the steepest direction. In a long, narrow valley this leads to a
zigzag, and each step destroys a part of what the last one has achieved. The method of **conjugate
gradients** chooses each new direction such that this does not happen. The new direction is
the steepest one, corrected by the previous direction:

```rust
impl<const D: usize> GridField<f64, D> {
    /// Solves `map(x) = right` by the method of conjugate gradients, and says how many
    /// steps it took.
    ///
    /// The map must be linear and symmetric, and `x · map(x)` must be positive. `None`
    /// if the error does not get small enough, for example because there is no
    /// solution.
    pub fn solve(
        map: impl Fn(&Self) -> Self,
        right: &Self,
        tolerance: f64,
    ) -> Option<(Self, usize)> {
        let mut x = Self::zero(right.size);
        let mut rest = right.clone();
        let mut direction = right.clone();
        let mut size = rest.dot(&rest);
        let goal = size * tolerance * tolerance;
        // Without rounding errors, one step for each unknown would always be enough.
        let limit = 2 * right.numbers().count();
        for steps in 0..=limit {
            if size <= goal {
                return Some((x, steps));
            }
            let image = map(&direction);
            let step = size / direction.dot(&image);
            x.add_scaled(&direction, step);
            rest.add_scaled(&image, -step);
            let before = std::mem::replace(&mut size, rest.dot(&rest));
            // The next direction: the rest, without what the last steps have achieved.
            let mut next = rest.clone();
            next.add_scaled(&direction, size / before);
            direction = next;
        }
        None
    }
}
```

The method does not need a matrix. In a textbook, there would be one here, with a row and a
column for each unknown. For a grid of 128 by 128 points, that is about 140 million numbers,
nearly all of them zero. We need only the function that applies it, and this function is
$-\nabla\nabla$. The cable has these few lines to add:

```rust
impl Cable {
    /// The same equation, solved by conjugate gradients.
    fn solve(&self, tolerance: f64) -> Option<(Field, usize)> {
        let mut potential = self.start();
        let map = |free: &Field| {
            let mut result = Field::zero(free.size());
            result.add_scaled(&self.error(free), -1.0);
            result
        };
        let (free, steps) = Field::solve(map, &self.error(&potential), tolerance)?;
        potential.add_scaled(&free, 1.0);
        Some((potential, steps))
    }
}
```

Both methods start from the same field and stop when the error has become a million times
smaller:

```text
points     relaxation   conjugate gradients
  16²        88 steps              16 steps
  32²       338 steps              35 steps
  64²      1252 steps              69 steps
 128²      4553 steps             133 steps
```

With a grid twice as fine, relaxation needs four times as many steps and conjugate gradients
twice as many. On top of this, there are four times as many points per step. For a fine grid
in space, the difference is between a minute and a day.

### The charge

![The cross section of the square cable. The green lines have the same potential, and the blue arrows show the electric field. It is strongest at the corners of the rod.](../images/ch03-cable.svg)

The charge on the rod is what flows out of it, by the theorem of Gauss. In units where the
electric constant is 1, it is the sum of the divergence over all points of the rod:

```rust
/// The charge of the inner conductor, per length: all the field lines that leave it.
fn charge(potential: &Field) -> f64 {
    let divergence = potential.outer().inner();
    let [n, m] = potential.size();
    let rod = (0..n).flat_map(|i| (0..m).map(move |j| [i, j]));
    rod.filter(|&point| potential.at(POINT, point) == 1.0)
        .map(|point| -divergence.at(POINT, point))
        .sum()
}
```

This sum can be formed around any closed path between the rod and the tube, and the result
is the same up to the tolerance of the solver, because the theorem is exact on the grid. A
program with this property cannot lose charge. That does not mean that the charge is right.
For that, we make the grid finer:

```text
          square    round    (formula)   impedance of the square
 16²     10.4622    7.755      9.065          36.01 Ω
 32²     10.3219    8.262      9.065          36.50 Ω
 64²     10.2684    8.619      9.065          36.69 Ω
128²     10.2476    8.845      9.065          36.76 Ω
256²     10.2394    8.953      9.065          36.79 Ω
```

For the square, the numbers settle at 10.23 or 10.24. The differences between neighboring
rows, 0.140, 0.053, 0.021 and 0.008, become smaller by a factor of about 2.6 each time, and
not by 4, as we would expect from the methods of Chapter 2. The reason is the corner of the
rod, where the field is infinite. No grid of squares resolves that.

The round cable has the exact value $2\pi/\ln 2 = 9.065$, and here the grid does badly. With
256 points, the error is still one percent, and it only halves when the grid gets twice as
fine. A circle on a grid of squares is a staircase. This is the honest price of the method.
The laws are exact on the grid, but the grid must fit the shape.

The last column is the number that an engineer wants. The *impedance* of a cable is
$376.7\thinspace \Omega$, the impedance of empty space, divided by our charge. For ordinary antenna
cables it is 50 or 75 ohms. The square cable with a rod half as wide as the tube has 36.8.

## Two kinds of errors

When a simulation gives a wrong result, it helps to ask which kind of error it is.

A **truncation error** comes from the finite distance of the points. It shrinks when the
grid gets finer, at a rate that you can predict. The numbers in the last table are of this
kind.

A **structural error** breaks a law. Charge disappears, or a field with zero rotation starts
to turn. Such an error does not shrink in a useful way. It adds up over many steps, and in
the end the result can be qualitatively wrong. In Volume 2, Chapter 17, the drift of the
energy of a planet was one.

You avoid the first kind with a finer grid and the second kind with a better idea. The
better idea of this chapter was to let every grade have its own place.

## Common confusions

**"So the simulation has no error."** The laws $\nabla \wedge \nabla = 0$ and Stokes'
theorem have no error on the grid. The values of the field still have one, as the round
cable shows.

**"The components of a vector are at different places. How can I draw an arrow?"** Take the
average of the two edges in each direction that meet at a point. That is how the arrows in
the figure were made. For drawing it is fine. For the next step of a calculation, use the
values on the edges, not the averages.

**"Forward and backward differences are only accurate to first order."** As the slope at the *point*,
yes. But the number belongs to the edge, and for the middle of the edge the difference of
its two ends is a central difference, accurate to second order.

**"A field $\nabla\phi$ on the grid points along the grid."** The edges do, the field does
not. An arrow in a slanted direction has two components, stored on two edges.

## Summary

- On a grid, numbers live on points, vectors on edges, bivectors on faces. Each point owns
  one place for every blade of the algebra.
- $\nabla \wedge F$ is the sum over the boundary of a cell, with the signs of the geometric
  product. The difference is forward if the grade rises and backward if it falls.
- $\nabla \wedge \nabla \wedge F = 0$, $\nabla \cdot \nabla \cdot F = 0$ and Stokes' theorem
  hold on the grid exactly, for any numbers.
- The only approximation is the exchange of "along the edge" and "through the wall".
- $\nabla\nabla\phi = 0$ says that every value is the average of its neighbors. Relaxation
  solves it with a number of steps proportional to $n^2$, conjugate gradients with a number
  proportional to $n$, and neither needs a matrix.
- Truncation errors shrink with the grid, structural errors do not.

## Exercises

1. Write down the sum for $\nabla \wedge \nabla \wedge \mathbf{v}$ on a single cube with all
   twelve edges, and mark the pairs that cancel. *Hint:* begin with one edge and find the
   two faces that contain it.
2. How many points, edges and faces does the closed grid with $n \times m$ points have? What
   is points minus edges plus faces? Compare with a cube, seen as a closed surface with 8
   points, 12 edges and 6 faces. *Hint:* the closed grid is the surface of a ring.
3. Add a third conductor to the cable, a small square rod at the potential $-1$ in one of
   the corners. Verify that the charges of all conductors, the tube included, add up to
   zero.
   *Hint:* the sum of a divergence over the whole closed grid is zero.
4. Change the relaxation: use a new value as soon as it is calculated, instead of finishing
   the whole step with the old values. How many steps does it need now? Then go beyond the
   average by a factor of 1.9. *Hint:* you need a loop over the points. The second variant
   is called overrelaxation.
5. Extrapolate the charge of the square cable from the last three rows, assuming that the
   differences continue to shrink by the same factor. *Hint:* the rest is a geometric
   series. A careful calculation gives $10.234$.
