# Chapter 9 · Quaternions, Matrices and Spin

On 16 October 1843, William Rowan Hamilton walked along a canal in Dublin and thought about
a problem that had occupied him for years. Complex numbers describe the plane. What
describes space? He had tried numbers with three components, and they refused to multiply
properly. That day he saw that he needed four, and he scratched the formula into the stone
of a bridge:

$$
i^2 = j^2 = k^2 = ijk = -1
$$

You have been using his discovery for a whole chapter. Rotors are Hamilton's **quaternions**,
with the difference that we know what $i$, $j$ and $k$ are. This chapter compares the three
languages in which programs speak about rotations: rotors, quaternions and matrices. Then it
looks at a fourth one, the matrices with which physicists describe the electron, and finds
the same algebra once more.

**In this chapter you will learn:**

- how to translate between rotors, quaternions and rotation matrices;
- what quaternions really are, and why Hamilton needed four components;
- which representation is better for which job;
- why the Pauli matrices of quantum mechanics are basis vectors of ordinary space;
- what the half angle has to do with "spin ½".

## What Hamilton found

Space has three unit bivectors, and each squares to $-1$. Multiply two of them:

$$
\mathbf{e}_{23}\mathbf{e}_{31} = \mathbf{e}_2\mathbf{e}_3\mathbf{e}_3\mathbf{e}_1 =
\mathbf{e}_2\mathbf{e}_1 = -\mathbf{e}_{12}
$$

Compare with Hamilton's rule $ij = k$, which follows from his formula. There is a minus sign
too many, and we can remove it by giving each of the three a minus sign of its own:

$$
i = -\mathbf{e}_{23}, \qquad j = -\mathbf{e}_{31}, \qquad k = -\mathbf{e}_{12}
$$

Then $ij = \mathbf{e} _{23}\mathbf{e} _{31} = -\mathbf{e} _{12} = k$, and $ijk = k^2 = -1$. All
of Hamilton's rules hold. A quaternion $w + xi + yj + zk$ is an even element of the algebra
of space, a number plus a bivector.

That answers the question of the missing third component. Hamilton looked for numbers that
act on the vectors of space as complex numbers act on the vectors of the plane. Such numbers
are made of *planes*. The plane has one plane, so complex numbers have $1 + 1$ components.
Space has three, so the numbers have $1 + 3$. That there are also three *vectors* is the
coincidence of Chapter 7, and it misled people for decades. Hamilton himself used $i$, $j$
and $k$ both for the turning and for the directions of space. Later in the 19th century the
vector part was separated from the rest. It became the vector calculus of today's textbooks,
with the dot product and the cross product as two unrelated operations.

The rotor $\cos\frac{\theta}{2} - B\sin\frac{\theta}{2}$ translates term by term. If the
plane has the unit normal $(n_1, n_2, n_3)$, the quaternion is

$$
q = \cos\frac{\theta}{2} + (n_1 i + n_2 j + n_3 k)\sin\frac{\theta}{2}
$$

The minus sign of the rotor and the minus signs of the dictionary cancel. In code:

```rust
impl Rotor3 {
    /// The rotation matrix, as rows: its columns are the rotated basis vectors.
    pub fn to_matrix(self) -> [[f64; 3]; 3] {
        let [a, b, c] = [Vector3::E1, Vector3::E2, Vector3::E3].map(|e| self.rotate(e));
        [[a.x, b.x, c.x], [a.y, b.y, c.y], [a.z, b.z, c.z]]
    }

    /// The quaternion `[w, x, y, z]` of the same rotation.
    pub fn to_quaternion(self) -> [f64; 4] {
        let Even3 { scalar, bivector } = self.0;
        [scalar, -bivector.yz, -bivector.zx, -bivector.xy]
    }

    /// The rotation given by a quaternion `[w, x, y, z]`, or `None` if it is zero.
    pub fn from_quaternion([w, x, y, z]: [f64; 4]) -> Option<Self> {
        Self::normalize(Even3 {
            scalar: w,
            bivector: Bivector3::new(-x, -y, -z),
        })
    }
}
```

> [!WARNING]
> Libraries disagree about the *order* of the four numbers. This library writes
> `[w, x, y, z]`, with the number first. Others put it last. A program that mixes them up
> does not crash: it rotates in a wrong way. Check with a rotation whose result you know.

## What a matrix knows

A rotation is a linear map, so a matrix can describe it. The columns are the images of the
basis vectors, and that is how `to_matrix` finds them: it rotates three vectors.

The example `code/examples/ch09_three_languages.rs` writes the 120° rotation of Chapter 8 in
all three languages:

```rust
let axis = Vector3::new(1.0, 1.0, 1.0);
let rotor = Rotor3::new(axis.plane(), 120.0_f64.to_radians()).expect("not zero");

println!("rotor:      {rotor:.3}");
println!("quaternion: {:.3?}", rotor.to_quaternion());
println!("matrix:");
for row in rotor.to_matrix() {
    // Adding 0.0 turns a rounded -0 into 0.
    let cells = row.map(|cell| format!("{:.0}", cell.round() + 0.0));
    println!("  {}", cells.join(" "));
}
println!("e1 goes to {:.3}", rotor.rotate(Vector3::E1));
```

```text
rotor:      0.500 - 0.500 e23 - 0.500 e31 - 0.500 e12
quaternion: [0.500, 0.500, 0.500, 0.500]
matrix:
  0 0 1
  1 0 0
  0 1 0
e1 goes to 1.000 e2
```

The first column of the matrix is $(0, 1, 0)$: $\mathbf{e}_1$ goes to $\mathbf{e}_2$, as the
last line confirms. The matrix shows at a glance *where the axes go*. The rotor shows *plane
and angle*: equal parts of all three planes, and $\cos\frac{\theta}{2} = 0.5$. Neither is
easy to read in the other.

To be sure that the correspondence covers multiplication, the example contains Hamilton's
product as the textbooks print it, and compares:

```rust
/// Hamilton's product, as it stands in the textbooks.
fn hamilton([a, b, c, d]: [f64; 4], [w, x, y, z]: [f64; 4]) -> [f64; 4] {
    [
        a * w - b * x - c * y - d * z,
        a * x + b * w + c * z - d * y,
        a * y - b * z + c * w + d * x,
        a * z + b * y - c * x + d * w,
    ]
}
```

```rust
let other = Rotor3::new(Vector3::E2.plane(), 0.7).expect("not zero");
let by_rotors = (other * rotor).to_quaternion();
let by_quaternions = hamilton(other.to_quaternion(), rotor.to_quaternion());
for (r, q) in by_rotors.into_iter().zip(by_quaternions) {
    assert_close!(r, q);
}
println!("composition agrees: {by_quaternions:.3?}");
```

```text
composition agrees: [0.298, 0.641, 0.641, 0.298]
```

`assert_close!` would have stopped the program if any component differed.

### Which one to use?

Rotors and quaternions are the same numbers, so between them the choice is one of
understanding. The comparison with matrices is about cost:

| | Rotor or quaternion | Matrix |
|---|---|---|
| Numbers to store | 4 | 9 |
| Multiplications to combine two | 16 | 27 |
| Multiplications to rotate a vector | 15 to 18 | 9 |
| Repairing rounding errors | divide by one length | make three vectors perpendicular |
| Going halfway between two | logarithm, or a normalized sum | convert to a rotor first |
| Can also shear or project | no | yes |

A program that rotates a million points by the same rotation should convert the rotor to a
matrix and use that. A program that composes, interpolates or stores rotations should use
rotors. Graphics cards want matrices in the end anyway. Most programs that do both kinds of
work carry both, and convert at the border.

What do we gain by saying "rotor" when the numbers are those of a quaternion? First, there
is no separate theory to learn: the product, the reverse and the sandwich are the ones we
use for everything else, and no rule says that a vector must be disguised as a quaternion
with $w = 0$ before it can be rotated. Second, rotors exist in every dimension and with
every signature. Chapter 18 adds translations to them, and Volume 3 adds changes of
velocity. Quaternions stop at three dimensions.

## The matrices of physics

In 1927, Wolfgang Pauli needed mathematics for the electron. Experiments had shown that it
behaves like a tiny magnet, but when one measures the direction of the magnet along any
axis, there are only two results, up and down. Pauli described the state of the electron by *two*
complex numbers, and the measurements along the three axes of space by three matrices:

$$
\sigma_1 = \begin{pmatrix} 0 & 1 \cr  1 & 0 \end{pmatrix}, \qquad
\sigma_2 = \begin{pmatrix} 0 & -i \cr  i & 0 \end{pmatrix}, \qquad
\sigma_3 = \begin{pmatrix} 1 & 0 \cr  0 & -1 \end{pmatrix}
$$

Multiply them. Each one squared is the unit matrix. Two different ones anticommute:
$\sigma_1\sigma_2 = -\sigma_2\sigma_1$. These are the rules of $\mathbf{e}_1$,
$\mathbf{e}_2$ and $\mathbf{e}_3$, and nothing else is needed to calculate in the algebra of
space. So every formula of this book about vectors in space is also a formula about Pauli
matrices, and the other way round.

Let us test this. The example `code/examples/ch09_pauli.rs` implements 2×2 matrices of
complex numbers with whole parts, and translates a multivector into a matrix by replacing
each basis vector:

```rust
/// The matrix of a multivector: replace `e1`, `e2`, `e3` by `σ₁`, `σ₂`, `σ₃`.
fn matrix(m: Multivector<G3, i64>) -> Matrix {
    let zero = Matrix([[(0, 0); 2]; 2]);
    m.terms().fold(zero, |sum, (blade, coefficient)| {
        let product = blade.factors().fold(Matrix::ONE, |product, index| {
            product.times(Matrix::PAULI[index as usize])
        });
        sum.plus(product, coefficient)
    })
}
```

The type `Multivector<G3, i64>` is the general engine of Part III, with whole numbers as
coefficients. Here it is enough to know that it can hold any combination of the eight basis
elements, and that `terms` lists them. If the translation is right, then it does not matter
whether we multiply first and translate then, or the other way round. With whole numbers
there are no rounding errors, so the program can ask for equality:

```rust
let mut random = Random::new(9);
let mut digits = || -> Multivector<G3, i64> {
    blades::<G3>()
        .into_iter()
        .map(|b| (b, random.digit()))
        .collect()
};
let trials = 1000;
let agreeing = (0..trials)
    .map(|_| (digits(), digits()))
    .filter(|&(a, b)| matrix(a * b) == matrix(a).times(matrix(b)))
    .count();
println!("{agreeing} of {trials} products agree exactly");

let [e1, e2, e3] = [0, 1, 2].map(Multivector::<G3, i64>::basis);
println!("e1 e2 e3 is the matrix {:?}", matrix(e1 * e2 * e3).0);
```

```text
1000 of 1000 products agree exactly
e1 e2 e3 is the matrix [[(0, 1), (0, 0)], [(0, 0), (0, 1)]]
```

The last line answers a question that students of quantum mechanics rarely dare to ask.
Where does the $i$ come from? The matrix of $\mathbf{e}_1\mathbf{e}_2\mathbf{e}_3$ is the
unit matrix times $i$: here, the imaginary unit is the unit volume of space. In this algebra
it is not a mysterious extra, but a product of three directions.

Mathematicians call the matrices a **representation** of the algebra: a set of concrete
objects that multiply in the same way. An algebra can have many representations. The bit
patterns of the next chapter are one that a computer likes better than matrices.

> [!NOTE]
> This does not mean that quantum mechanics is "nothing but" geometry. The algebra explains
> the matrices and their products. It does not explain why a measurement has a random
> result, or why nature uses these states at all. Volume 3 returns to the subject and keeps
> the two questions apart.

## Spin and the half angle

In the algebra of space, a two-component state of an electron can be written as an even
element $\psi$, a multiple of a rotor. The direction of its magnet is found with a sandwich,

$$
\mathbf{s} = \psi\thinspace \mathbf{e}_3\thinspace \widetilde{\psi}
$$

so $\psi$ is an instruction: "turn $\mathbf{e}_3$ like this". Volume 3, Chapter 13 derives
this from Pauli's form. Now rotate the electron by the rotor $R$. Its direction must become
$R\thinspace \mathbf{s}\thinspace \widetilde{R}$, and this happens if the state becomes

$$
\psi' = R\thinspace \psi
$$

There is only **one** factor $R$. Vectors have two, and in them the sign of $R$ cancels. In
the state it does not. If the electron is turned by 360°, then $R = -1$ and $\psi' = -\psi$.
Its magnet points in the same direction as before, but its state has changed the sign. After
720° everything is back. This behavior under rotation is called **spin ½**, and the ½ is the
one in $e^{-\theta B/2}$.

Can one see the sign? On a single particle, no, because every measurement contains $\psi$
and $\widetilde\psi$ together. But a beam can be split into two, one half can be turned by a
magnetic field, and the two halves can be reunited. If the turned half has the opposite
sign, they cancel instead of adding up. In 1975 two groups did this experiment with
neutrons, which have spin ½ like electrons. The brightness of the reunited beam repeated
itself when the neutrons had been turned by 720°, not by 360°.

A rotor is therefore not only a clever notation for a rotation. It contains one bit of
information that the rotation matrix has lost, and there are things in nature that keep that
bit.

## Common confusions

**"Are $i$, $j$, $k$ vectors or not?"** They are planes. They square to $-1$, vectors square
to $+1$. In a mirror they behave like planes. That one can *use* them as vectors in a fixed
right-handed frame is the same coincidence that makes the cross product work.

**"Is spin a rotation of the electron?"** Not of a little ball. The electron has an angular
momentum, and it can be turned like any direction in space, which is what this chapter is
about. A picture of something spinning about itself gives wrong numbers for its size and
speed.

**"Do matrices also have the sign?"** Rotation matrices of size 3×3 do not: $R$ and $-R$
give the same one. The 2×2 matrices that are built from Pauli's do. A rotor and its negative
have different matrices, and a full turn is minus the unit matrix.

## Summary

- Quaternions are the even elements of the algebra of space, with $i = -\mathbf{e} _{23}$,
  $j = -\mathbf{e} _{31}$, $k = -\mathbf{e} _{12}$. They have four components because space
  has three planes.
- The columns of a rotation matrix are the rotated basis vectors. Matrices are better for
  rotating many points, rotors for composing, interpolating and repairing.
- The Pauli matrices multiply exactly as the basis vectors of space do. The product of all
  three is $i$ times the unit matrix.
- States of particles with spin ½ are multiplied by the rotor on one side only, so they
  change the sign after a full turn. Experiments with neutrons have shown this.

## Exercises

1. Derive $ki = j$ and $ji = -k$ from the products of the bivectors.
   *Hint:* two signs cancel when you replace both factors.

2. A program receives `[0.0, 0.0, 0.7071, 0.7071]` from another library, and does not know
   whether the number comes first or last. Which rotation is it in each case?
   *Hint:* one of them is a half turn, the other a quarter turn.

3. Two attitudes have the quaternions `q` and `p`. What is the angle of the rotation from
   one to the other? Why must a program take the absolute value of something?
   *Hint:* the number in $R_2\widetilde{R_1}$ is the dot product of the two lists of four
   numbers. Remember $-R$.

4. Compute $\sigma_1\sigma_2$ and $\sigma_2\sigma_3$ by hand. Which bivectors are they? Show
   that the matrix of $\cos\frac{\theta}{2} - \mathbf{e} _{12}\sin\frac{\theta}{2}$ is
   diagonal.
   *Hint:* $\sigma_1\sigma_2 = i\sigma_3$, which is the statement
   $\mathbf{e} _{12} = I\mathbf{e}_3$.

5. Count the multiplications in `Rotor3::rotate` as it is written, with all the products of
   `space.rs`. Then find a way to rotate a vector with fewer. *Hint:* with $R = s + C$, the
   formula
   $\mathbf{x}' = \mathbf{x} + 2s\thinspace \mathbf{t} - 2\thinspace (\text{another contraction with } \mathbf{t})$
   needs $\mathbf{t} = -\mathbf{x}\rfloor C$ only once. Test it against `rotate`.
