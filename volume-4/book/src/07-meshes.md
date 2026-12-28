# Meshes

In Volume 1, Chapter 3, you computed the area of a field from its corners by adding up outer
products. The origin could be anywhere, because the pieces outside of the field canceled.
The same trick works one dimension higher. The volume of a cast part, given as a mesh of
triangles, is a sum with one term for each triangle, and it does not matter where the
origin is.

Much of what engineers want to know about a mesh has this form. Surface, volume, center of
mass, inertia, even whether a point is inside: each is a loop over the triangles that adds
up small products. The products are the ones that this course has been building. And some
things that look harder, the curvature of a surface made of flat pieces, or a derivative on
it, come out of the same triangles.

**In this chapter you will learn:**

- why the oriented areas of a closed surface add up to zero;
- how to compute volume, center of mass and inertia from the triangles alone;
- where the curvature is on a surface made of flat pieces;
- how to take derivatives on a mesh, and use them to smooth it;
- how to decide whether a point is inside, even if the mesh has holes, and how to do it fast.

## Triangles as bivectors

A mesh consists of a list of corners, and a list of triangles that say which corners belong
together:

```rust
{{#include ../../../bladeworks/src/mesh.rs:mesh}}
```

The corners are stored only once, although each of them belongs to about six triangles. So
neighbors share their corners exactly, and there are no gaps from rounding. The fields are
private because the numbers in the second list have to fit the first one.

The order of the three corners carries information. Seen from outside, they run
counterclockwise. So the bivector

$$
A = \tfrac12\,(\mathbf{b} - \mathbf{a}) \wedge (\mathbf{c} - \mathbf{a})
$$

has everything that one needs to know about a triangle: its size is the area, its direction
is that of the plane, and its orientation tells which side is outside. In vector algebra the
cross product does the same. It is the dual of this bivector, the normal vector with the
length of the area.

Now add up the oriented areas of a *closed* surface. The result is zero:

$$
\sum_{\text{triangles}} A = 0
$$

You can see this by writing out the outer product. The area of one triangle is
$\frac12(\mathbf{a}\wedge\mathbf{b} + \mathbf{b}\wedge\mathbf{c} + \mathbf{c}\wedge\mathbf{a})$,
one term for each edge. The triangle on the other side of an edge passes it in the opposite
direction, and contributes the same term with the opposite sign.

It follows that the sum for an *open* surface depends only on its border. All surfaces with
the same border have the same total area, as an oriented area. Remember this. At the end of
the chapter it will save us most of the work.

The same idea, without the geometry, tests whether a mesh is closed. Each edge must be passed
once in each direction:

```rust
{{#include ../../../bladeworks/src/mesh.rs:borders}}
```

## Volume, center, inertia

Connect the three corners of a triangle with the origin. This gives a tetrahedron, and its
volume is a sixth of $\mathbf{a}\wedge\mathbf{b}\wedge\mathbf{c}$. For triangles that turn
their outside away from the origin it is positive, and for the others it is negative. Added
up over a closed surface, everything outside of the body cancels:

$$
V I = \tfrac16 \sum_{\text{triangles}} \mathbf{a}\wedge\mathbf{b}\wedge\mathbf{c}
$$

For the center of mass, weigh each tetrahedron with its own center,
$\frac14(\mathbf{a} + \mathbf{b} + \mathbf{c})$. The fourth corner is the origin.

The inertia needs more: the sum of $m\,(\mathbf{a}\cdot\mathbf{x})\,\mathbf{x}$ over the
whole body, as in Volume 1, Chapter 15. Textbooks solve an integral over the tetrahedron for
this. There is an equivalent statement that is easier to remember. *A solid tetrahedron has
the same mass, the same center and the same inertia as five mass points:* one twentieth of
the mass in each corner, and the remaining four fifths in the center.

```rust
{{#include ../../../bladeworks/src/mesh.rs:sums}}
```

So a mesh turns into a list of mass points, and Volume 2, Chapter 7 already has a function
that finds the principal axes of mass points. Nothing new has to be written. Some of the
masses are negative. The function does not mind, since it only adds.

Is the statement about the five points true? The test compares with a solid box, whose
inertia everybody knows:

```rust
{{#include ../../../bladeworks/src/mesh.rs:test_box}}
```

> [!WARNING]
> The origin can be anywhere in theory. In practice, keep it close. With coordinates in the
> thousands and a part of the size 1, the volume is a small difference of large numbers, and
> you lose many digits.

## At work: weigh it before it is poured

A lever is to be cast in iron. It has a hub with a bore for a shaft, an arm, and an eye with
a second bore. How heavy will it be, and how does it behave on a shaft that turns 1500 times
per minute?

First we need a mesh. A drawing program would supply it. Here we describe the lever by a
function that tells how deep a point is inside, and is negative in the metal:

```rust
{{#include ../../code/examples/ch07_casting.rs:solid}}
```

Such functions are a pleasant way to describe solids. The minimum of two depths is the union,
the maximum the intersection, and a minus sign turns the inside out. `Mesh::of_solid`
converts this into triangles. It divides space into small cubes and each cube into six
tetrahedra. In every tetrahedron, some corners are inside and some are outside, and only a
few cases remain:

```rust
{{#include ../../../bladeworks/src/mesh.rs:solid}}
```

One corner is cut off by a triangle, and two are separated from two others by a
quadrilateral, which is two triangles. The order of the corners is chosen so that the outside
is outside. For this, `split` counts swaps, as the engine does for the sign of a blade.

![The mesh of the lever, with 37,788 triangles. The method rounds off the sharp edges by the size of a cell.](../images/ch07-lever.png)

```rust
{{#include ../../code/examples/ch07_casting.rs:weigh}}
```

```text
{{#include ../../code/output/ch07_casting.txt:1:5}}
```

The mass grows with the number of cells, since the triangles cut the corners of a round
surface. The difference falls to about a quarter with each step. So the true value is about
2 grams above the last one, and the lever weighs 1.12 kg.

```rust
{{#include ../../code/examples/ch07_casting.rs:balance}}
```

```text
{{#include ../../code/output/ch07_casting.txt:7:15}}
```

The center of mass is almost 3 cm away from the axis of the shaft. At this speed, a force of
809 newtons goes around with it, the weight of a grown person, twenty-five times per second.
The designer will want a counterweight on the other side of the hub. It is good to know this
before the mold is made.

The smallest moment belongs to the axis along the arm, as expected, and the third axis is
exactly perpendicular to the plane of the lever. We did not tell the program about this
symmetry. The third line of the output is the subject of the next section.

## Where the curvature is

A surface made of flat triangles is curved, although each piece is flat. Where is the
curvature? Not in the edges either. Two triangles that share an edge can be unfolded into a
plane without tearing anything. It is in the corners.

![Five triangles meet in a corner. Pressed flat, they leave a gap.](../images/ch07-gap.svg)

Cut the triangles around a corner open and press them flat. If their angles add up to less
than a full turn, there is a gap. This *missing angle* is the curvature that is gathered in
the corner. On a saddle, there is too much material, and the angle is negative.

```rust
{{#include ../../../bladeworks/src/mesh.rs:curvature}}
```

The function `angle` takes the two parts of the geometric product
$\mathbf{u}\mathbf{v} = \mathbf{u}\cdot\mathbf{v} + \mathbf{u}\wedge\mathbf{v}$. They are
the cosine and the sine of the angle, times the lengths, and `atan2` needs nothing else. This
is accurate for every angle, which cannot be said of the arc cosine.

Volume 3, Chapter 19 has a different definition of curvature: carry an arrow around a loop,
and see by which angle it comes back turned. It is the same number. If you walk around the
corner across the five flat triangles, the arrow stays parallel all the way, and on arriving
at the first one it has turned by the gap.

What do all missing angles add up to? Each triangle has angles that add up to $\pi$. With
$V$ corners, $E$ edges and $F$ triangles, the sum is $2\pi V - \pi F$. Each triangle has
three edges, and each edge belongs to two triangles, so $3F = 2E$, and

$$
\sum_{\text{corners}} \text{missing angle} = 2\pi\,(V - E + F)
$$

The number in parentheses is that of Euler. It is 2 for everything that has the shape of a
ball, and each hole through the body makes it smaller by 2. You can dent and stretch the
surface as you like. The curvature moves to other corners, and the sum stays. The lever has
$-2$ full turns, and therefore two bores. For a mesh with a hundred thousand triangles, this
is a remarkable thing to find out by adding angles. If a drawing contains a third bore and
the mesh does not, it is noticed here.

## Derivatives on a mesh

A temperature is given in the corners of a mesh. How does heat flow? For this we need the
Laplacian $\nabla^2$ of Volume 3, on a surface. Volume 3, Chapter 3 found it on a square grid:
the sum of the differences to the neighbors. It announced that on triangles there is a
factor that needs some care. Here it is.

The heat that flows along an edge is proportional to the difference of the temperatures. But
how *wide* is the channel that belongs to the edge? In the square grid it was as wide as the
edge is long. In a triangle, the channel of an edge ends at the center of the circle through
the three corners. If you compute its width and divide by the length of the edge, the result
is half the cotangent of the angle that lies opposite:

$$
\frac{\text{width}}{\text{length}} = \frac12 \cot\alpha = \frac12\,\frac{\mathbf{u}\cdot\mathbf{v}}{\lvert\mathbf{u}\wedge\mathbf{v}\rvert}
$$

Here $\mathbf{u}$ and $\mathbf{v}$ are the two sides that start at the opposite corner. The
factor is the quotient of the two parts of $\mathbf{u}\mathbf{v}$. No angle has to be
computed for it.

```rust
{{#include ../../../bladeworks/src/mesh.rs:laplacian}}
```

Each triangle handles its three edges. At the end, each corner divides what has arrived by
its area, a third of the triangles around it. In square grids all cotangents are 1 or 0, and
the old formula reappears.

The function accepts numbers and vectors. Let us give it a strange field: the *positions* of
the corners. The Laplacian of a position is a vector that points to where the neighbors are,
on average. On a flat piece of the surface it is zero. On a curved one it points inward, and
its length is the sum of the curvatures in two perpendicular directions. A ring has
simple formulas for all of this:

```text
{{#include ../../code/output/ch07_smoothing.txt:1:6}}
```

The first pair of columns is the curvature of the last section, divided by the area, and is
positive outside, zero on top, and negative in the inner part of the ring, where the surface
is a saddle. The second pair is the length of the Laplacian. The mesh has 5760 corners, and
the numbers agree to about three parts in a thousand.

This vector has a use. A soap film pulls exactly in this direction, because it wants to
become smaller. If the corners of a noisy scan give way to this pull a little, the noise
disappears first, since the small bumps have the largest curvature:

```rust
{{#include ../../code/examples/ch07_smoothing.rs:smooth}}
```

```text
{{#include ../../code/output/ch07_smoothing.txt:8:13}}
```

After ten steps, the error has fallen to nearly half. After twenty it is growing again. The
ring itself has begun to shrink, and the volume shows it. There is no way to know from the
surface alone what is noise and what is shape. So stop early.

## Inside or outside

Is a point inside the part? The usual method sends a ray from the point in any direction, and
counts how often it crosses the surface. An odd number means inside. This is quick to
program:

```rust
{{#include ../../code/examples/ch07_leaky_scan.rs:rays}}
```

It relies on every single triangle being there. Scans have holes, where the scanner could not
look. A ray that leaves through a hole counts one crossing too few, and the answer is the
opposite of the truth.

Volume 3, Chapter 2 had a better idea: add up the *solid angles* under which the triangles
are seen from the point. From inside a closed surface, one sees metal in all directions, and
the angles add up to $4\pi$. From outside, the front and the back cancel, and the sum is
zero. Divided by $4\pi$ it is the *winding number*. Alec Jacobson, Ladislav Kavan and Olga
Sorkine-Hornung showed how well this works for damaged meshes, in *Robust Inside-Outside
Segmentation using Generalized Winding Numbers* (2013):

```rust
{{#include ../../../bladeworks/src/mesh.rs:winding}}
```

The formula for one triangle stems from A. van Oosterom and J. Strackee, *The Solid Angle of
a Plane Triangle* (1983). Its numerator is an outer product, and the denominator is made of
inner products. The test shows what they have to do with each other. Take the three rotors
that turn $\mathbf{a}$ to $\mathbf{b}$, $\mathbf{b}$ to $\mathbf{c}$, and $\mathbf{c}$ back
to $\mathbf{a}$. Their product brings $\mathbf{a}$ back to its place, and turns everything
around it, by exactly the solid angle:

```rust
{{#include ../../../bladeworks/src/mesh.rs:test_turn}}
```

It is the arrow again, carried around a triangle, this time on a sphere.

If a triangle is missing, the sum changes a little: by the solid angle of the hole. Instead
of 1 and 0 one gets 0.97 and 0.02, and the decision is still clear.

## From far away, only the border counts

The method has a price. Every point has to ask every triangle, with one arctangent for each.
A scan with a million triangles and a million points would take hours.

Look at a group of neighboring triangles from far away. You do not see the details. The solid
angle of a small piece of surface is its area, as it appears from the direction of the
point, divided by the square of the distance. For the whole group we need the sum of the
oriented areas, and we know this sum. It depends only on the border. All the bumps inside of
the group cancel *exactly*, before any distance comes into play.

So sort the triangles into a tree. The whole mesh is one group. It is cut into two halves,
each of them again, until eight triangles remain. Each group stores its total area:

```rust
{{#include ../../../bladeworks/src/mesh.rs:tree}}
```

If a point is farther away than three times the radius of the group, one inner product is the
answer for the entire group. If not, ask the two halves. Physicists know this trick from the
simulation of galaxies, where distant stars are combined in the same way. For meshes it
comes from Gavin Barill, Neil G. Dickson, Ryan Schmidt, David I. W. Levin and Alec Jacobson,
*Fast Winding Numbers for Soups and Clouds* (2018).

The program takes a ring with 35,000 triangles, removes a part of them at random, and asks
for 2000 points whether they are inside:

```text
{{#include ../../code/output/ch07_leaky_scan.txt}}
```

Two points are misjudged from the beginning, since they are closer to the surface than the
triangles are to the true ring. Counting crossings is wrong more and more often, for every
ninth point in the end. The winding number does not notice anything, even when every fifth
triangle is missing. And for each point the tree asked about one percent of the
triangles.

If triangles are missing everywhere, all numbers become smaller by their share. The program
takes this into account in its threshold. For a scan with *one* large hole, the threshold
stays at ½, and points close to the hole are truly undecidable. Nobody knows where the
surface would have been.

## Common confusions

**"The sum of the areas is zero, so the mesh is closed."** The other way round. A closed mesh
has the sum zero. Two holes with opposite borders cancel as well. `borders` gives the real
answer.

**"The negative volumes are an error."** They are the reason why the method works. Without the
sign one would have to know what is visible from the origin.

**"Curvature is a property of the edges, that is where the surface bends."** It bends there,
but you can undo this without stretching. A cylinder of paper is the best example. It is bent
everywhere, and rolls out flat.

**"A finer mesh gives a better curvature."** Of a smooth surface, yes. In a scan with noise it
gets worse, since the noise stays the same and the triangles get smaller. Then the angles
consist mostly of noise.

## Summary

- An oriented triangle is a bivector. For a closed surface these areas add up to zero, and
  for an open one to a sum that depends only on the border.
- Volume, center of mass and inertia are sums over tetrahedra with a sign. Each tetrahedron
  can be replaced by five mass points.
- The curvature of a mesh is in its corners, as a missing angle. The sum over a closed surface
  is $2\pi(V - E + F)$ and counts the holes.
- The Laplacian on a mesh uses cotangents, the quotient of the two parts of the geometric
  product. Applied to the positions, it gives the direction in which the surface shrinks.
- The winding number tells inside from outside, and tolerates holes. Groups of distant
  triangles can be replaced by their total area.

## Exercises

1. Compute the volume of the tetrahedron with the corners $0$, $\mathbf{e}_1$,
   $\mathbf{e}_2$ and $\mathbf{e}_3$ with the formula for meshes. How many of the four terms
   are different from zero? *Hint:* move the origin to $(1, 1, 1)$ and compute it again.

2. Show for the unit tetrahedron along the axes that the five mass points give the right
   center. Then check one entry of the inertia, the sum of $m\,x^2$. *Hint:* the integral of
   $x^2$ over this tetrahedron is $\frac1{60}$, and its volume is $\frac16$.

3. A cube has eight corners. What is the missing angle in each, and do they add up to
   $4\pi$? *Hint:* three right angles meet there. It does not matter how the sides are
   divided into triangles.

4. Add a counterweight to the lever, a disk on the other side of the hub, and choose its
   radius so that the center of mass is on the axis. *Hint:* `depth` needs one more `disk`.
   Search with the bisection of a calculation that returns the coordinate along the arm.

5. Let heat flow over the ring: 100° in one corner and 0° elsewhere, and in each step add a
   small multiple of the Laplacian. Show that the total heat stays the same. *Hint:* the total
   is the sum of temperature times share of the area. What leaves one corner arrives in
   another. If the steps are too large, the temperatures explode.

6. Cut a large hole into the ring instead of many small ones, by removing all triangles with
   $x > 2.4$. Print the winding number along a line that leads through the hole. Where would
   you draw the border? *Hint:* the surface where the winding number is ½ closes the hole in
   a smooth way.
