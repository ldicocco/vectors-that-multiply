# Chapter 6 · Mirrors

Hold your right hand in front of a mirror. You see a left hand. Now put a second mirror beside
the first, at an angle, and look at the image of the image: it is a right hand again, but
turned. Two reflections have made a rotation.

This observation carries the rest of the course. Reflections are the simplest motions there
are, and in geometric algebra they have the simplest formula. Everything else is built from
them: rotations in the plane in this chapter, rotations in space in Chapter 8, and in Chapters
16 to 18 every rigid motion. Even the change of viewpoint of a fast traveler, a subject of
Volume 3, can be written as a pair of mirrors.

**In this chapter you will learn:**

- how to reflect a vector by multiplying it with another one from both sides;
- why two reflections rotate by *twice* the angle between the mirrors;
- why rotations are therefore written with half angles;
- how a Rust type can guarantee that it always holds a proper rotation;
- how a sextant measures the height of the Sun on a rolling ship.

## Reflecting with a sandwich

A mirror in the plane is a line through the origin. We describe it by a vector $\mathbf{n}$
perpendicular to it, its **normal**. The mirror image of a vector $\mathbf{a}$ keeps the part
of $\mathbf{a}$ along the mirror and reverses the part along the normal.

Now consider the product $\mathbf{n}\mathbf{a}\mathbf{n}^{-1}$, with the vector between two
copies of the normal. Take the two parts of $\mathbf{a}$ separately:

- The part $\mathbf{a} _\parallel$ along $\mathbf{n}$ commutes with $\mathbf{n}$, because
  parallel vectors do: $\mathbf{n}\mathbf{a} _\parallel\mathbf{n}^{-1} = \mathbf{a} _\parallel$.
- The part $\mathbf{a} _\perp$ perpendicular to $\mathbf{n}$ anticommutes with it:
  $\mathbf{n}\mathbf{a} _\perp\mathbf{n}^{-1} = -\mathbf{a} _\perp$.

This is the mirror image with the wrong sign: it keeps what should be reversed. One minus sign
in front corrects both parts:

$$
\mathbf{a}' = -\mathbf{n}\thinspace \mathbf{a}\thinspace \mathbf{n}^{-1}
$$

> [!IMPORTANT]
> The product with something on the left and its inverse on the right is called a
> **sandwich**. All motions in this course have this form, whatever is being moved.

The formula contains no components and no dimension. We derived it for the plane, but the
argument used only that vectors commute or anticommute. It holds in space, where the mirror is
a plane, and beyond.

```rust
impl Vector2 {
    /// The mirror image in the line perpendicular to `normal`: `-n a n⁻¹`.
    pub fn reflect(self, normal: Self) -> Option<Self> {
        Some(-(normal * self * normal.inverse()?))
    }
}
```

`normal * self * …` multiplies a vector by a vector by a vector. The first product is an
`Even2`, and `Even2 * Vector2` is a `Vector2` again, so the compiler can confirm that the
mirror image of a vector is a vector.

## Two mirrors

Reflect first with the normal $\mathbf{m}$ and then with $\mathbf{n}$. The minus signs cancel:

$$
\mathbf{x}' = \mathbf{n}\thinspace (\mathbf{m}\thinspace \mathbf{x}\thinspace \mathbf{m}^{-1})\thinspace \mathbf{n}^{-1} =
(\mathbf{n}\mathbf{m})\thinspace \mathbf{x}\thinspace (\mathbf{n}\mathbf{m})^{-1}
$$

The two mirrors have merged into one even element, $R = \mathbf{n}\mathbf{m}$, and the
sandwich has kept its form. For unit normals, the inverse of $\mathbf{n}\mathbf{m}$ is
$\mathbf{m}\mathbf{n}$, its reverse, so

$$
\mathbf{x}' = R\thinspace \mathbf{x}\thinspace \widetilde{R}
$$

What motion is it? In the plane, moving $\mathbf{x}$ past an even element reverses that
element, $R\mathbf{x} = \mathbf{x}\widetilde{R}$. So $\mathbf{x}' = \mathbf{x}\widetilde{R}\widetilde{R}$, and $\widetilde{R} = \mathbf{m}\mathbf{n}$ is, by
Chapter 5, the rotation from $\mathbf{m}$ to $\mathbf{n}$. It is applied **twice**:

![Two reflections make a rotation by twice the angle between the mirrors.](../images/ch06-two-mirrors.svg)

If the angle between the mirrors is $\theta/2$, the vector turns by $\theta$. So a rotation by
$\theta$ is

$$
R = \cos\frac{\theta}{2} - I\sin\frac{\theta}{2} = e^{-I\theta/2}, \qquad
\mathbf{x}' = R\thinspace \mathbf{x}\thinspace \widetilde{R}
$$

An element like $R$, a product of two unit vectors, is called a **rotor**.

Why this detour? Chapter 5 turned a vector with one factor, $\mathbf{x}\thinspace e^{I\theta}$, with the
whole angle and no sandwich. That formula works because a vector of the plane anticommutes with
$I$. A vector of space that sticks out of the plane does not, and the one-sided product would
tear it apart. The sandwich keeps working, because reflections do. The half angle is the price,
and it is a small one: it is the angle between the mirrors.

## A type that is always a rotation

A rotor has length 1. A rotor of length 2 would stretch every vector by 4. So `Rotor2` has a
rule that its values must obey, an **invariant**, and the type can enforce it:

```rust
/// A rotation of the plane, stored as `cos(θ/2) - sin(θ/2) e12`.
///
/// The field is private: every constructor makes sure that the length is 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotor2(Even2);

impl Rotor2 {
    /// The rotation that does nothing.
    pub const IDENTITY: Self = Self(Even2::ONE);

    /// The rotation by `angle`, from `e1` toward `e2` when it is positive.
    pub fn new(angle: f64) -> Self {
        Self(Even2::from_polar(1.0, -angle / 2.0))
    }

    /// Two reflections in a row, first with normal `first`, then with `second`.
    ///
    /// Returns `None` if one of the normals is zero.
    pub fn from_mirrors(first: Vector2, second: Vector2) -> Option<Self> {
        Some(Self(second.normalized()? * first.normalized()?))
    }

    /// The rotated vector `R v R̃`.
    pub fn rotate(self, vector: Vector2) -> Vector2 {
        self.0 * vector * self.0.reverse()
    }

    /// The opposite rotation.
    pub fn inverse(self) -> Self {
        Self(self.0.reverse())
    }

    /// The angle, between -π and π.
    pub fn angle(self) -> f64 {
        let angle = -2.0 * self.0.angle();
        // R and -R are the same rotation: bring the angle into range.
        if angle > PI {
            angle - 2.0 * PI
        } else if angle <= -PI {
            angle + 2.0 * PI
        } else {
            angle
        }
    }
}

/// Composition: `(second * first)` rotates by `first`, then by `second`.
impl Mul for Rotor2 {
    type Output = Self;

    fn mul(self, first: Self) -> Self {
        Self(self.0 * first.0)
    }
}

impl From<Rotor2> for Even2 {
    fn from(rotor: Rotor2) -> Self {
        rotor.0
    }
}
```

`Rotor2` is a **newtype**: a struct with one field and no name for it. The field is private to
the module `plane`. Outside, the only ways to get a rotor are the constructors, and each
delivers length 1. `new` takes the cosine and sine of one angle. `from_mirrors` normalizes both
vectors first. The product of two rotors has length 1 because lengths multiply. A function that
receives a `Rotor2` therefore never needs to check it. (This holds for ordinary numbers. `NaN`
and vectors so long that their square overflows get through.)

A newtype costs nothing at run time, since it is stored exactly like the `Even2` inside. The
conversion `From<Rotor2> for Even2` is public because it is safe: every rotor is an even
element. The opposite direction does not exist, because not every even element is a rotor.

Composition reads from right to left, as functions do: `(b * a).rotate(v)` equals
`b.rotate(a.rotate(v))`. The formula shows why:

$$
R_2(R_1\thinspace \mathbf{x}\thinspace \widetilde{R}_1)\widetilde{R}_2 =
(R_2 R_1)\thinspace \mathbf{x}\thinspace \widetilde{(R_2 R_1)}
$$

since reversing a product reverses the order of its factors.

### One rotation, two rotors

The sandwich contains $R$ twice, so $R$ and $-R$ move every vector in the same way. That is
visible in the half angle: turning by $\theta$ and by $\theta + 360°$ look the same, but half
of the difference is 180°, and $R$ changes its sign. The method `angle` therefore brings its
result into the range from $-\pi$ to $\pi$. In the plane this is a curiosity. In Chapter 9
electrons will take it seriously.

## At work: the sextant

For more than two centuries, sailors found their latitude by measuring how high the Sun or a
star stood above the horizon. The difficulty is that a ship rolls. You cannot aim at the
horizon, then at the Sun, and compare, because the ship has moved in between.

The sextant solves this with two mirrors. Light from the Sun is reflected twice before it
reaches the eye, and the navigator turns one mirror until the image of the Sun touches the
horizon. The mirrors turn the ray by twice the angle between them, *wherever the ray comes
from and however the instrument is held*. The example `code/examples/ch06_sextant.rs` sends
three rays through mirrors whose normals are 30° apart:

```rust
// Two mirrors whose normals are 30° apart.
let (index_mirror, horizon_mirror) = (direction(100.0), direction(130.0));
let sextant =
    Rotor2::from_mirrors(index_mirror, horizon_mirror).expect("unit normals");
println!(
    "the pair turns light by {:.1}°",
    sextant.angle().to_degrees()
);

println!("ray in    ray out   turned by");
for degrees in [-40.0, -10.0, 15.0] {
    let ray = direction(degrees);
    let out = ray
        .reflect(index_mirror)
        .and_then(|ray| ray.reflect(horizon_mirror))
        .expect("unit normals");
    assert_close!(out, sextant.rotate(ray));
    // The ratio of two vectors is the turn between them.
    let turned = (ray * out).angle();
    let out_degrees = out.y.atan2(out.x).to_degrees();
    println!(
        "{degrees:5.1}°   {out_degrees:6.1}°    {:.1}°",
        turned.to_degrees()
    );
}
```

```text
the pair turns light by 60.0°
ray in    ray out   turned by
-40.0°     20.0°    60.0°
-10.0°     50.0°    60.0°
 15.0°     75.0°    60.0°
```

Every ray turns by 60°. Now let the ship roll by 7°. Both mirrors turn with it:

```rust
// A ship rolls: turn the whole instrument, and the reading stays the same.
let roll = Rotor2::new(7.0_f64.to_radians());
let rolled =
    Rotor2::from_mirrors(roll.rotate(index_mirror), roll.rotate(horizon_mirror))
        .expect("unit normals");
println!("on a rolling ship: {:.1}°", rolled.angle().to_degrees());
```

```text
on a rolling ship: 60.0°
```

The algebra explains it. If a rotor $S$ turns both normals, then their product becomes
$S\mathbf{n}\widetilde{S}\thinspace S\mathbf{m}\widetilde{S} = S(\mathbf{n}\mathbf{m})\widetilde{S}$, and
in the plane, where rotors commute, that is $\mathbf{n}\mathbf{m}$ again. The image of the Sun
stays on the horizon while the ship moves.

The doubling has a pleasant side effect: a sextant, named after its frame of a sixth of a
circle, 60°, measures angles up to 120°. Its scale is simply labeled with twice the angle.

## Common confusions

**"Which reflection comes first?"** The one next to the vector. In
$\mathbf{n}\mathbf{m}\thinspace \mathbf{x}\thinspace \mathbf{m}\mathbf{n}$, the normal $\mathbf{m}$ acts first.

**"Do I need the inverse or the reverse?"** For unit vectors and rotors they are the same.
For a normal of any length, the sandwich needs the inverse, or the image would be stretched.
The method `reflect` uses the inverse, so you may pass any vector that is not zero.

**"Why does the normal describe the mirror, and not the direction of the line itself?"** In
the plane both would do, up to a sign. In space a mirror is a plane, which has one normal but
no single direction. The normal is the description that survives.

## Summary

- The mirror image of $\mathbf{a}$ in the line with normal $\mathbf{n}$ is
  $-\mathbf{n}\mathbf{a}\mathbf{n}^{-1}$.
- Two reflections make a rotation by twice the angle between the mirrors. Their product
  $R = \mathbf{n}\mathbf{m}$ is a rotor, and $\mathbf{x}' = R\mathbf{x}\widetilde{R}$.
- A rotation by $\theta$ has the rotor $R = e^{-I\theta/2}$. $R$ and $-R$ are the same
  rotation.
- Rotors compose by multiplication, the first on the right.
- A newtype with a private field turns "this should have length 1" into something the compiler
  guarantees.

## Exercises

1. Reflect $\mathbf{a} = 3\mathbf{e}_1 + \mathbf{e}_2$ in the line $y = x$ by hand.
   *Hint:* a normal of that line is $\mathbf{e}_1 - \mathbf{e}_2$. The result should swap the
   components.

2. What do *three* reflections in lines through the origin make?
   *Hint:* two of them make a rotation. Choose two other mirrors for the same rotation, the
   second of which cancels the third reflection.

3. A periscope has two parallel mirrors. What does the pair do to the direction of a ray?
   Two mirrors at a right angle send every ray back where it came from. Show it.
   *Hint:* compute $\mathbf{n}\mathbf{m}$ in both cases.

4. Add a method `Rotor2::between(from: Vector2, to: Vector2) -> Option<Self>` that turns the
   direction of one vector into that of the other, without computing an angle.
   *Hint:* the second mirror normal can be $\mathbf{b}$ if the first one is the unit vector
   halfway between $\mathbf{a}$ and $\mathbf{b}$. When does it not exist?

5. Try to construct `Rotor2(Even2::new(2.0, 0.0))` in an example program. Read the error
   message. Then write a function `normalize(Even2) -> Option<Rotor2>` in the library, and
   explain why it does not break the invariant.
   *Hint:* where is the field visible? What could go wrong for the element zero?
