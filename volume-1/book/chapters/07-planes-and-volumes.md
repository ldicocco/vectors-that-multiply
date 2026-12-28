# Chapter 7 · Planes, Volumes and the Cross Product

The plane had room for two directions and one area. Space has three directions, and three
areas: a floor and two walls. That three equals three is a coincidence, and physics has made
heavy use of it. It allows us to replace every area by the direction perpendicular to it, and
to pretend that the product of two vectors is a vector. This is the cross product.

The pretense works well enough to fill textbooks, but it has a price: some "vectors" behave
strangely in a mirror, and rules for hands must be learned. In this chapter we keep planes and
vectors apart, and see what the cross product was hiding.

**In this chapter you will learn:**

- the eight basis elements of the algebra of space;
- how areas in space add and project;
- what the unit volume $I$ does, and how it connects planes with their normals;
- why angular momentum and the magnetic field are planes, and how a mirror proves it;
- how to split a vector along and across a plane.

## Eight elements

Let $\mathbf{e}_1$, $\mathbf{e}_2$ and $\mathbf{e}_3$ be three perpendicular unit vectors, in
the usual right-handed arrangement: thumb, index finger and middle finger of the right hand.
The rules are those of Chapter 1. Each squares to 1, and different ones anticommute.

Multiplying two of them gives three independent unit areas, and we name them in a cyclic
order: $\mathbf{e} _{23} = \mathbf{e}_2\mathbf{e}_3$, $\mathbf{e} _{31} = \mathbf{e}_3\mathbf{e}_1$
and $\mathbf{e} _{12} = \mathbf{e}_1\mathbf{e}_2$.

![Space has three basis vectors and three basis planes.](../images/ch07-basis-planes.svg)

All three factors together give the unit **volume**

$$
I = \mathbf{e}_1\mathbf{e}_2\mathbf{e}_3
$$

and there it ends: a fourth factor would repeat one of the three and cancel it. So the algebra
of space, $\mathcal{G}(3,0,0)$, has $1 + 3 + 3 + 1 = 8$ basis elements, of grades 0, 1, 2 and 3.
The elements of grade 3 are called **trivectors**.

The library stores the areas in the cyclic order, and writes everything out, as it did for the
plane. This is `bladeworks/src/space.rs`:

```rust
/// A vector of space, `x e1 + y e2 + z e3`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector3 {
    /// The component along `e1`.
    pub x: f64,
    /// The component along `e2`.
    pub y: f64,
    /// The component along `e3`.
    pub z: f64,
}

/// An oriented area in space, `yz e23 + zx e31 + xy e12`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bivector3 {
    /// The area seen in the plane of `e2` and `e3`.
    pub yz: f64,
    /// The area seen in the plane of `e3` and `e1`.
    pub zx: f64,
    /// The area seen in the plane of `e1` and `e2`.
    pub xy: f64,
}

/// An oriented volume, `xyz e123`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trivector3 {
    /// The signed volume: positive for a right-handed box.
    pub xyz: f64,
}
```

## Areas in space

A bivector in space has a size, a sense of turning, and now also a **plane** in which it lies.
Its three components are its shadows: `xy` is the oriented area of the shadow on the floor when
the light shines along $\mathbf{e}_3$, and the other two are the shadows on the walls. The
outer product computes each of them with the determinant of Chapter 3:

```rust
impl Vector3 {
    /// The outer product: the oriented area of the parallelogram on `self` and `rhs`.
    pub fn wedge(self, rhs: Self) -> Bivector3 {
        Bivector3 {
            yz: self.y * rhs.z - self.z * rhs.y,
            zx: self.z * rhs.x - self.x * rhs.z,
            xy: self.x * rhs.y - self.y * rhs.x,
        }
    }
}

impl Bivector3 {
    /// The outer product with a third vector: the volume swept by the area.
    pub fn wedge(self, rhs: Vector3) -> Trivector3 {
        Trivector3 {
            xyz: self.yz * rhs.x + self.zx * rhs.y + self.xy * rhs.z,
        }
    }
}
```

The second method multiplies an area by a third vector and gives the **volume** of the slanted
box on the three vectors, positive when they are arranged like the fingers of the right hand.
The program `code/examples/ch07_mirror_test.rs` begins with an example:

```rust
let (a, b, c) = (
    Vector3::new(1.0, 2.0, 0.0),
    Vector3::new(0.0, 1.0, 3.0),
    Vector3::new(2.0, 0.0, 1.0),
);
println!("a ∧ b     = {}", a.wedge(b));
println!("a × b     = {}", a.cross(b));
println!("a ∧ b ∧ c = {}", a.wedge(b).wedge(c));
```

```text
a ∧ b     = 6 e23 - 3 e31 + e12
a × b     = 6 e1 - 3 e2 + e3
a ∧ b ∧ c = 13 e123
```

The size of the area follows from Pythagoras, applied to the shadows: here it is
$\sqrt{36 + 9 + 1} = \sqrt{46}$. Two bivectors add by adding their shadows. In space the sum of
two areas is always the area of some single parallelogram, because two planes through the
origin always share a line, and that line can be the common side. In four dimensions this
fails, as Chapter 14 will show.

## The unit volume, and duality

What does $I$ do? First, it squares to $-1$, like the unit areas:

$$
I^2 = \mathbf{e}_1\mathbf{e}_2\mathbf{e}_3\thinspace \mathbf{e}_1\mathbf{e}_2\mathbf{e}_3 = -1
$$

(moving the second $\mathbf{e}_1$ to the front takes two swaps, and then one more swap sorts
the rest). Second, it commutes with every vector of space, and hence with everything. In
$I\mathbf{e}_1$, the vector must pass three factors to get to the other side. One of them is
itself, which costs nothing, and two are different, which costs two signs. They cancel.

Third, multiplying a vector by $I$ gives the plane perpendicular to it:

$$
I\thinspace \mathbf{e}_1 = \mathbf{e}_{23}, \qquad I\thinspace \mathbf{e}_2 = \mathbf{e}_{31}, \qquad
I\thinspace \mathbf{e}_3 = \mathbf{e}_{12}
$$

The product cancels the direction that is present and leaves the two that are not. This is
called **duality**: every plane has a normal and every direction has a perpendicular plane, and
$I$ translates between them. Now we can say what the cross product is:

$$
\mathbf{a} \times \mathbf{b} = -I\thinspace (\mathbf{a} \wedge \mathbf{b})
$$

It is the dual of the area. The minus sign is there because $I$ is on the wrong side of the
translation, and $I^{-1} = -I$. Because the library orders the planes cyclically, duality is
only a change of names:

```rust
impl Bivector3 {
    /// The vector perpendicular to the plane, `-I B`: `e23 → e1`, and so on.
    ///
    /// The dual of `a ∧ b` is the cross product `a × b`.
    pub fn dual(self) -> Vector3 {
        Vector3::new(self.yz, self.zx, self.xy)
    }
}

impl Vector3 {
    /// The plane perpendicular to the vector, `I v`: `e1 → e23`, and so on.
    pub fn plane(self) -> Bivector3 {
        Bivector3 {
            yz: self.x,
            zx: self.y,
            xy: self.z,
        }
    }

    /// The cross product, for comparison with vector algebra.
    pub fn cross(self, rhs: Self) -> Self {
        self.wedge(rhs).dual()
    }
}
```

## What a mirror reveals

A wheel turns in the floor plane. A mirror stands beside it, and we look at the wheel's image.
A point that moves away from us on the wheel moves away in the mirror too, but left and right
are swapped, so the image turns the other way round.

![In a mirror, the turning plane is reflected like any other object, but the cross product, built from the reflected parts, points the other way than the reflected arrow.](../images/ch07-wheel-and-mirror.svg)

Describe the turning by a plane, and there is no difficulty. The mirror image of the plane is a
plane, with the opposite sense of turning. Describe it by an axis, and there is a conflict. The
axis is an arrow pointing up, parallel to the mirror, and the image of such an arrow points up.
But the image of the wheel turns the other way, so by the right-hand rule *its* axis points
down. The program calculates both:

```rust
// A wheel turns in the plane e12. A mirror stands beside it, with normal e1.
let mirror = Vector3::E1;
let reflect = |v: Vector3| v.reflect(mirror).expect("a unit normal");
let (spoke, velocity) = (Vector3::E1, Vector3::E2);

let spin = spoke.wedge(velocity);
let axis = spoke.cross(velocity);
println!("the wheel:  plane {spin}, axis {axis}");

// The mirror image of the wheel, built from the images of spoke and velocity.
let seen_spin = reflect(spoke).wedge(reflect(velocity));
let seen_axis = reflect(spoke).cross(reflect(velocity));
println!("its image:  plane {seen_spin}, axis {seen_axis}");

// The images of the plane and of the axis themselves.
let plane_image = spin.reflect(mirror).expect("a unit normal");
println!("reflected:  plane {plane_image}, axis {}", reflect(axis));
```

```text
the wheel:  plane e12, axis e3
its image:  plane -e12, axis -e3
reflected:  plane -e12, axis e3
```

The second line is built from the images of the spoke and the velocity. The third reflects the
plane and the axis themselves. The planes agree, the axes do not.

Physicists know this well. They call such vectors **axial** vectors, or pseudovectors, and keep
a list of them: angular velocity, angular momentum, torque, the magnetic field. Each entry on
the list is a bivector in disguise. If you store it as a plane, you can throw the list away.

The mirror image of a bivector needs no minus sign, since each of the two vectors in it brings
one:

```rust
impl Vector3 {
    /// The mirror image in the plane perpendicular to `normal`: `-n a n⁻¹`.
    pub fn reflect(self, normal: Self) -> Option<Self> {
        Some(-(normal * self * normal.inverse()?).vector)
    }
}

impl Bivector3 {
    /// The mirror image in the plane perpendicular to `normal`: `n B n⁻¹`.
    pub fn reflect(self, normal: Vector3) -> Option<Self> {
        Some((normal * self * normal.inverse()?).bivector)
    }
}
```

## Even and odd in space

As in the plane, a product of an even number of vectors is a number plus an area, and a product
of an odd number is now a vector plus a volume:

```rust
/// A number plus an area: products of an even number of vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Even3 {
    /// The number (grade 0).
    pub scalar: f64,
    /// The oriented area (grade 2).
    pub bivector: Bivector3,
}

/// A vector plus a volume: products of an odd number of vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Odd3 {
    /// The vector (grade 1).
    pub vector: Vector3,
    /// The oriented volume (grade 3).
    pub trivector: Trivector3,
}

linear_space!(Even3 { scalar, bivector });
linear_space!(Odd3 { vector, trivector });
```

There are four products: even times even, even times odd, and so on. We could multiply out all
of them with an 8×8 table (Appendix E has it). Duality gives a shorter way. Write each
bivector as $I\mathbf{b}$ with a vector $\mathbf{b}$. Since $I$ commutes with everything, it can
be collected in front, and only products of vectors remain:

$$
(I\mathbf{b})(I\mathbf{c}) = I^2\thinspace \mathbf{b}\mathbf{c} = -\mathbf{b} \cdot \mathbf{c} -
\mathbf{b} \wedge \mathbf{c} = -\mathbf{b} \cdot \mathbf{c} - I(\mathbf{b} \times \mathbf{c})
$$

The comments in the code state the results:

```rust
/// The geometric product of two vectors: `a b = a · b + a ∧ b`.
impl Mul for Vector3 {
    type Output = Even3;

    fn mul(self, rhs: Self) -> Even3 {
        Even3 {
            scalar: self.dot(rhs),
            bivector: self.wedge(rhs),
        }
    }
}

/// `(s + I b)(t + I c) = s t - b · c + I (s c + t b - b × c)`.
impl Mul for Even3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let (s, b) = (self.scalar, self.bivector.dual());
        let (t, c) = (rhs.scalar, rhs.bivector.dual());
        Self {
            scalar: s * t - b.dot(c),
            bivector: (s * c + t * b - b.cross(c)).plane(),
        }
    }
}

/// `(s + I b)(v + w I) = s v + v × b - w b + I (s w + b · v)`.
impl Mul<Odd3> for Even3 {
    type Output = Odd3;

    fn mul(self, rhs: Odd3) -> Odd3 {
        let (s, b) = (self.scalar, self.bivector.dual());
        let (v, w) = (rhs.vector, rhs.trivector.xyz);
        Odd3 {
            vector: s * v + v.cross(b) - w * b,
            trivector: Trivector3 {
                xyz: s * w + b.dot(v),
            },
        }
    }
}

/// `(v + w I)(s + I b) = s v + b × v - w b + I (s w + b · v)`.
impl Mul<Even3> for Odd3 {
    type Output = Odd3;

    fn mul(self, rhs: Even3) -> Odd3 {
        let (v, w) = (self.vector, self.trivector.xyz);
        let (s, b) = (rhs.scalar, rhs.bivector.dual());
        Odd3 {
            vector: s * v + b.cross(v) - w * b,
            trivector: Trivector3 {
                xyz: s * w + b.dot(v),
            },
        }
    }
}
```

You need not check every sign by eye. The tests check associativity on random vectors, which
fails for almost any wrong sign, and Chapter 12 will compare every product with an engine that
was written in a completely different way.

## A vector and a plane

The product of a vector and a bivector has two parts, as the product of two vectors does:

$$
\mathbf{a}B = \mathbf{a} \rfloor B + \mathbf{a} \wedge B
$$

The second is the volume that the area sweeps along the vector. The first is a vector, the
**contraction**. For $\mathbf{a} = \mathbf{e}_1$ and $B = \mathbf{e} _{12}$ it is
$\mathbf{e}_1\mathbf{e}_1\mathbf{e}_2 = \mathbf{e}_2$: the plane with the direction $\mathbf{a}$
taken out of it. In general, $\mathbf{a} \rfloor B$ is the vector in the plane $B$ that is
perpendicular to $\mathbf{a}$. For a plane given by two vectors, there is a formula that you
will use often:

$$
\mathbf{a} \rfloor (\mathbf{b} \wedge \mathbf{c}) = (\mathbf{a} \cdot \mathbf{b})\thinspace \mathbf{c} -
(\mathbf{a} \cdot \mathbf{c})\thinspace \mathbf{b}
$$

It replaces the rule for the double cross product, $\mathbf{a} \times (\mathbf{b} \times \mathbf{c})$, which has the opposite sign.

Dividing by the plane splits a vector as dividing by a vector did in Chapter 4,
$\mathbf{a} = (\mathbf{a}B)B^{-1}$. The first term gives the part of $\mathbf{a}$ in the plane,
its shadow on the floor, and the second the part perpendicular to it:

```rust
impl Vector3 {
    /// The contraction `a ⌋ B`: the vector in the plane of `B` perpendicular to `a`.
    pub fn contract(self, plane: Bivector3) -> Self {
        (self * plane).vector
    }

    /// The part of the vector inside a plane: `(a ⌋ B) B⁻¹`.
    pub fn along(self, plane: Bivector3) -> Option<Self> {
        let inverse = plane.inverse()?;
        Some((self.contract(plane) * inverse).vector)
    }

    /// The part of the vector perpendicular to a plane: `(a ∧ B) B⁻¹`.
    pub fn across(self, plane: Bivector3) -> Option<Self> {
        Some(self - self.along(plane)?)
    }
}

impl Bivector3 {
    /// The bivector `B⁻¹ = B / B²`, or `None` for zero. `B²` is negative.
    pub fn inverse(self) -> Option<Self> {
        let square = self.area_squared();
        (square > 0.0).then(|| -self / square)
    }
}
```

## At work: torque and magnetism

A force $\mathbf{F}$ that acts at the point $\mathbf{x}$ of a body tries to turn it. The turning
happens in the plane of $\mathbf{x}$ and $\mathbf{F}$, and its strength is the area between
them. So the **torque** is $\mathbf{x} \wedge \mathbf{F}$, and the **angular momentum** of a
particle with momentum $\mathbf{p}$ is $\mathbf{x} \wedge \mathbf{p}$. Volume 2 builds its
mechanics on these two definitions.

The magnetic field is the most interesting case. A straight wire along $\mathbf{e}_3$ carries a
current. School physics says that the field lines are circles around the wire, with a direction
given by the right hand. In geometric algebra the field at a point $\mathbf{x}$ is a plane, and
no hand is needed to find it. The setting offers only two directions, the current and
$\mathbf{x}$, and the field is their outer product:

```rust
// A wire along e3 carries a current of 10 A. At a point x, the field is a plane
// that contains the wire's direction and x itself.
let current = 10.0 * Vector3::E3;
let point = Vector3::new(0.05, 0.0, 0.0);
let field: Bivector3 = 2e-7 * current.wedge(point) / point.length_squared();
println!("field plane:  {:.1} µT", field * 1e6);
println!("field vector: {:.1} µT", field.dual() * 1e6);

// The force on a charge moving at v is -q v ⌋ B: a vector in that plane.
let (charge, velocity) = (1.602e-19, 2.0e5 * Vector3::E3);
let force = -charge * velocity.contract(field);
println!("force:        {:.2} aN", force * 1e18);
```

```text
field plane:  40.0 e31 µT
field vector: 40.0 e2 µT
force:        -1.28 e1 aN
```

The force on a moving charge, $q\thinspace \mathbf{v} \times \mathbf{B}$ in vector notation, is
$-q\thinspace \mathbf{v} \rfloor B$: a vector in the plane of the field, perpendicular to the velocity.
Here a positive charge flies along the wire, in the direction of the current, and the force
points along $-\mathbf{e}_1$, back to the wire. Currents in the same direction attract each
other. Both hands have canceled, as they must, since nature does not know which one we write
with.

## Common confusions

**"Is $\mathbf{e} _{31}$ or $\mathbf{e} _{13}$ right?"** Both are correct names, with opposite
signs. The module `space` uses the cyclic order because it makes duality trivial. The general
engine of Part III uses the increasing order, $\mathbf{e} _{13}$, because it is simpler for a
machine. When you compare components, remember the sign.

**"So the cross product is wrong?"** No. It computes the right three numbers, and in a fixed
right-handed frame, without mirrors, nothing goes wrong. It fails to say *what* the three
numbers are, and it does not exist in other dimensions.

**"Is this the same $I$ again?"** In the plane $I$ meant $\mathbf{e} _{12}$, now it means
$\mathbf{e}_1\mathbf{e}_2\mathbf{e}_3$. It is always the unit element of the highest grade of
the algebra at hand. Both square to $-1$, but in the plane $I$ anticommutes with vectors, and
in space it commutes with them.

## Summary

- The algebra of space has the eight basis elements $1$; $\mathbf{e}_1, \mathbf{e}_2, \mathbf{e}_3$; $\mathbf{e} _{23}, \mathbf{e} _{31}, \mathbf{e} _{12}$; $I$.
- A bivector has a plane, a size and a sense of turning. Its components are its shadows on the
  basis planes.
- $I$ commutes with everything in space, squares to $-1$, and exchanges planes and normals. The
  cross product is $-I(\mathbf{a} \wedge \mathbf{b})$.
- Mirrors treat planes like any other object, but cross products need an extra sign. Torque,
  angular momentum and the magnetic field are bivectors.
- The contraction $\mathbf{a} \rfloor B$ and the volume $\mathbf{a} \wedge B$ are the two parts
  of $\mathbf{a}B$. They split a vector along and across a plane.

## Exercises

1. Compute $\mathbf{e} _{12}\mathbf{e} _{23}$ and $\mathbf{e} _{23}\mathbf{e} _{12}$. Do planes
   commute?
   *Hint:* $\mathbf{e}_1\mathbf{e}_2\mathbf{e}_2\mathbf{e}_3$. The result is another basis plane.

2. Prove $\mathbf{a} \rfloor (\mathbf{b} \wedge \mathbf{c}) = (\mathbf{a} \cdot \mathbf{b})\thinspace \mathbf{c} - (\mathbf{a} \cdot \mathbf{c})\thinspace \mathbf{b}$ for basis vectors.
   *Hint:* both sides are linear in each vector, so three cases suffice: $\mathbf{a}$ equals
   $\mathbf{b}$, equals $\mathbf{c}$, or neither.

3. Find the distance of the point $(1, 2, 6)$ from the plane through the origin that contains
   $(1, 0, 1)$ and $(0, 1, 1)$, with `across`, and check it with the cross product.
   *Hint:* the distance is the length of the part of the vector across the plane.

4. Show that three vectors are linearly dependent if and only if $\mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c} = 0$. Why is this a better test than comparing angles?
   *Hint:* a flat box has no volume.

5. Change `ch07_mirror_test.rs` so that the mirror lies in the plane of the wheel, below it.
   Predict first what happens to the plane and to the axis.
   *Hint:* the normal is $\mathbf{e}_3$. Now the plane stays the same, and it is the axis whose
   image looks wrong.
