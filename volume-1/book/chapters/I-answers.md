# Appendix I · Answers to Selected Exercises

These are results and short arguments, not complete solutions. Where an exercise asks for a
program, the answer says what it should print. The numbers were checked with the library.

## Chapter 1

**1.** $\mathbf{a}\mathbf{b} = 2 + 2\thinspace \mathbf{e} _{12}$ and
$\mathbf{b}\mathbf{a} = 2 - 2\thinspace \mathbf{e} _{12}$. The sum is 4, the difference
$4\thinspace \mathbf{e} _{12}$.

**2.**
$\mathbf{a}\mathbf{b} + \mathbf{b}\mathbf{a} = (\mathbf{a} + \mathbf{b})^2 - \mathbf{a}^2 - \mathbf{b}^2$,
and the right side contains only squares of vectors.

**3.** The law of cosines:
$|\mathbf{c}|^2 = |\mathbf{a}|^2 + |\mathbf{b}|^2 - 2|\mathbf{a}||\mathbf{b}|\cos\theta$.

**4.** $\mathbf{e} _{12}\mathbf{a} = \mathbf{e}_1 - 3\mathbf{e}_2$, a quarter turn clockwise.
From the right, $\mathbf{a}\thinspace \mathbf{e} _{12} = -\mathbf{e}_1 + 3\mathbf{e}_2$, a quarter
turn counterclockwise.

## Chapter 2

**2.** The wind has a component of 21.2 m/s along the route and 21.2 m/s across it. The
pilot must cancel the second one, and steers by $\arcsin(21.2/250) = 4.9°$ to the left of
the route, at 40.1° from north. The plane covers 270 m/s over ground.

**3.** Yes. For parallel vectors both sides are equal on paper, and rounding can make the
left one larger by a tiny amount.

**4.** Both sides compute `x * x + y * y` with the same operations in the same order, so
even the rounding errors are equal.

## Chapter 3

**1.** From the first corner the edges are $(3, 1)$ and $(1, 4)$, and
$\frac12(3 \cdot 4 - 1 \cdot 1) = 5.5$. From the origin, the three outer products are $-2$,
$16$ and $-3$, with the sum 11.

**2.** With $\mathbf{p}_i + \mathbf{t}$, each term gets the additional parts
$\mathbf{t} \wedge \mathbf{p} _{i+1} + \mathbf{p}_i \wedge \mathbf{t} = \mathbf{t} \wedge (\mathbf{p} _{i+1} - \mathbf{p}_i)$.
The sum over all edges of a closed polygon is $\mathbf{t} \wedge 0 = 0$.

**3.** $x = \dfrac{\mathbf{c} \wedge \mathbf{b}}{\mathbf{a} \wedge \mathbf{b}}$ and
$y = \dfrac{\mathbf{a} \wedge \mathbf{c}}{\mathbf{a} \wedge \mathbf{b}}$, which are ratios
of areas.

**4.** The point is inside if the three outer products (edge) $\wedge$ (point $-$ corner)
have the same sign. Whether it is plus or minus depends on the order of the corners.

**5.** If the extra force is $k\mathbf{v}$, then the area per time changes at the rate
$\mathbf{x} \wedge k\mathbf{v}$, which is $k$ times itself. It grows or shrinks
exponentially.

## Chapter 4

**1.** $-2\thinspace \mathbf{e} _{12}$. The middle terms are
$-\mathbf{e}_1\mathbf{e}_2 + \mathbf{e}_2\mathbf{e}_1$.

**2.** $\mathbf{a}\mathbf{b}\mathbf{a} = 3\mathbf{e}_1 - 2\mathbf{e}_2$. The component along
$\mathbf{a}$ stays, the other one is reversed.

**3.** Multiplying by $\mathbf{b}$ from the right gives $\mathbf{a} \wedge \mathbf{b}$, a
pure area. The number part of the product of the two vectors is zero, and that is their dot
product.

**4.** On the one hand
$\mathbf{a}\mathbf{b}\mathbf{b}\mathbf{a} = |\mathbf{a}|^2|\mathbf{b}|^2$. On the other hand
$(\mathbf{a} \cdot \mathbf{b} + \mathbf{a} \wedge \mathbf{b})(\mathbf{a} \cdot \mathbf{b} - \mathbf{a} \wedge \mathbf{b})$
is the square of the number minus the square of the area, and the square of an area is
negative.

**5.** With a force $F$ at the angle $\beta$ above a ramp with the slope $\alpha$ and the
friction $\mu$, the crate moves up if
$F(\cos\beta + \mu\sin\beta) > mg(\sin\alpha + \mu\cos\alpha)$.

## Chapter 5

**1.**
$\cos 3\theta = \cos^3\theta - 3\cos\theta\sin^2\theta = 4\cos^3\theta - 3\cos\theta$.

**2.** $1$ and $-\frac12 \pm \frac{\sqrt3}{2}I$, the corners of an equilateral triangle on
the unit circle.

**3.** $\mathbf{v} = \mathbf{x}(-\gamma + I\omega)$. The angle is that of the even element,
`omega.atan2(-gamma)`. It is more than 90° and does not depend on the time.

**5.** $f = \frac{1}{2\pi\sqrt{LC}} = 503.3$ Hz. At this frequency only the resistance is
left, so half of it doubles the current.

## Chapter 6

**1.** $\mathbf{e}_1 + 3\mathbf{e}_2$.

**2.** A single reflection. The first two make a rotation, which can also be made with two
mirrors of which the second equals the third reflection's. These two cancel.

**3.** For parallel mirrors, $\mathbf{n}\mathbf{m} = \pm1$, and the direction does not
change. At a right angle, $\mathbf{n}\mathbf{m}$ is a unit area, the rotor of a half turn.

**4.** `Rotor2::from_mirrors(halfway, to)` with `halfway` the sum of the two unit vectors.
It does not exist if one vector is zero or if they are opposite, because then the sum is
zero.

**5.** The error says that the tuple struct's constructor is not visible because its field
is private (E0423). `normalize` divides by the length, so every value it returns has length
1, and it returns `None` for zero.

## Chapter 7

**1.** $\mathbf{e} _{12}\mathbf{e} _{23} = -\mathbf{e} _{31}$ and
$\mathbf{e} _{23}\mathbf{e} _{12} = \mathbf{e} _{31}$. Different basis planes anticommute.

**3.** $\sqrt3 \approx 1.732$.

**4.** The three vectors are dependent exactly if they lie in one plane, and then the box is
flat. Angles fail for a zero vector, and they need three comparisons.

**5.** The plane of the wheel is unchanged, and the wheel in the mirror turns in the same
way. The arrow of the axis is reversed by the mirror, although the turning is not. So this
time the axis points the wrong way.

## Chapter 8

**1.** A half turn in the plane $\mathbf{e} _{31}$.

**2.** By $2\alpha$. The number in the product of the rotors is
$\pm\mathbf{m} \cdot \mathbf{n} = \pm\cos\alpha$, the cosine of half the angle.

**3.** In the plane $\mathbf{e} _{23}$, in which no command was given. The angle is close to
$h^2$: 0.00999 for $h = 0.1$ and 0.0001000 for $h = 0.01$.

**4.** With $R = s + C$, the sum $\sum_k \mathbf{e}_k\widetilde{R}\thinspace \mathbf{e}_k$ is
$3s + C = 4s - \widetilde{R}$. Multiplied by $R$ from the left and with 1 added, this gives
$4sR$. It is zero for half turns, where $s = 0$.

## Chapter 9

**1.** $ki = \mathbf{e} _{12}\mathbf{e} _{23} = -\mathbf{e} _{31} = j$ and
$ji = \mathbf{e} _{31}\mathbf{e} _{23} = \mathbf{e} _{12} = -k$.

**2.** With the number first, it is zero: a half turn about the axis $(0, 1, 1)$. With the
number last, it is a quarter turn about the third axis.

**3.** The angle is $2\arccos|q \cdot p|$. Without the absolute value, two equal rotations
with opposite signs would seem to be 360° apart.

**4.** $\sigma_1\sigma_2 = i\sigma_3$ and $\sigma_2\sigma_3 = i\sigma_1$, for
$\mathbf{e} _{12}$ and $\mathbf{e} _{23}$. The matrix of the rotor has the entries
$e^{-i\theta/2}$ and $e^{i\theta/2}$ in its diagonal.

**5.** With $R = s + C$, compute $\mathbf{t} = -\mathbf{x} \rfloor C$ and then
$\mathbf{x}' = \mathbf{x} + 2s\thinspace \mathbf{t} - 2\thinspace \mathbf{t} \rfloor C$. Each contraction
takes six multiplications.

## Chapter 10

**1.** Shared: `0010`. Left: `1101`, which is $\mathbf{e} _{134}$. Two swaps, so the sign is
$+$.

**2.** The number and $\mathbf{e} _{123}$ commute with everything, and every blade with
itself. In addition a vector commutes with the plane perpendicular to it: $\mathbf{e}_1$
with $\mathbf{e} _{23}$, $\mathbf{e}_2$ with $\mathbf{e} _{13}$, $\mathbf{e}_3$ with
$\mathbf{e} _{12}$.

**3.** A factor of $a$ that $b$ does not contain passes $s$ others, one that it contains
only $s - 1$. Together $rs - m$ swaps.

**4.** $I$ commutes with all vectors if $n$ is odd. If all basis vectors have the square 1,
then $I^2 = +1$ for $n = 1, 4, 5, 8, 9, \dots$, when the remainder of $n$ divided by 4 is 0
or 1.

## Chapter 11

**1.** Split-complex numbers with $a = \pm b$, because $(a + bj)(a - bj) = a^2 - b^2$. Dual
numbers with $a = 0$.

**2.** The bivector `tx` squares to 1, where that of the plane squares to $-1$. It generates
boosts.

**3.** $365 + 364j$, so the speed is $\frac{364}{365}$ of the speed of light. $a^2 - b^2$ is
$9^3 = 729$ after three steps and always positive. For light it would have to be 0.

**4.** For example $\mathcal{G}(2,1,0)$. Three is odd, so $I$ commutes with vectors. The
sign from sorting is $-1$, and an odd number of negative squares cancels it.

## Chapter 12

**1.** 9 for two vectors, $32 \cdot 32 = 1024$ for two general elements of `Cga3`.

**3.** Many tests fail. The most telling ones are `counting_agrees_with_sorting`,
`unit_blades_square_as_expected`, and `the_engine_agrees_with_the_hand_written_types`. But
`laws_hold_in_every_algebra` still passes. The changed function counts each shared factor as
an additional swap, so every square gets the opposite sign. The result is a consistent
geometric algebra with a different signature. Laws can show that a product is *a* geometric
product, but not that it is the one you meant.

**5.** The traveling clock shows $4 + 4 = 8$ seconds, the other one 10.
$\mathbf{u} + \mathbf{v} = 10\gamma_0$ is *longer* than the sum of the two parts, in
contrast to a triangle on paper.

## Chapter 13

**1.** In space 0 and 2: $\mathbf{e} _{12}\mathbf{e} _{12} = -1$ and
$\mathbf{e} _{12}\mathbf{e} _{23} = \mathbf{e} _{13}$. Two planes in space always share a
direction. In four dimensions also 4: $\mathbf{e} _{12}\mathbf{e} _{34}$.

**2.** The number part is not zero only if both blades are equal, and then $ab = ba$. A
bilinear statement that holds for the basis holds for all elements.

**3.**
$x = \dfrac{\mathbf{d} \wedge \mathbf{b} \wedge \mathbf{c}}{\mathbf{a} \wedge \mathbf{b} \wedge \mathbf{c}}$.

**4.** 2.70 g/cm³. The primitive cell has the volume 2 in units of half the side, a quarter
of the cube.

**5.** $(1 + \mathbf{e}_1)^2 = 2 + 2\mathbf{e}_1$ has the squared size 8, not $2^2 = 4$. It
can also be smaller, even zero: $(\mathbf{e}_2 - \mathbf{e} _{12})^2 = 0$, although
$\mathbf{e}_2 - \mathbf{e} _{12}$ is not zero.

## Chapter 14

**1.** They agree for the grades 2 and 3 and have opposite signs for 0 and 1. For example,
the dual of $\mathbf{e}_1$ is $-\mathbf{e} _{23}$ and its complement $\mathbf{e} _{23}$, and
for $\mathbf{e} _{12}$ both are $\mathbf{e}_3$.

**2.** $\mathbf{e} _{12} \vee \mathbf{e} _{34} = 1$, a number: the planes span everything and
share only the origin. $\mathbf{e} _{12} \vee \mathbf{e} _{23} = 0$, because the two planes
span only three of the four dimensions. `join` finds $\mathbf{e} _{123}$, and `meet` finds
$\mathbf{e}_2$.

**3.** If $\mathbf{a}$ lies in $B$, then $\mathbf{a} \wedge B = 0$ and
$\mathbf{a} \rfloor B = \mathbf{a}B$, so $P_B(\mathbf{a}) = \mathbf{a}BB^{-1} = \mathbf{a}$.
The projection of a blade is zero if it contains a direction perpendicular to $B$.

**4.** The reciprocal frame of the cube is $\mathbf{e}_k/s$ with the side $s$. The distances
are 2.0269, 1.4332 and 1.1702 Å, and the angles 44.67°, 65.02° and 82.33°.

## Chapter 15

**1.** The determinant is $2 \cdot 2 - 1 \cdot 1 = 3$. The eigenvectors are
$\mathbf{e}_1 + \mathbf{e}_2$ with the eigenvalue 3 and $\mathbf{e}_1 - \mathbf{e}_2$ with 1.
The determinant is the product of the eigenvalues.

**2.** The determinant is 0. The eigenvalues are 1, 1 and 0: vectors of the plane stay, and
the normal disappears. An area becomes its shadow, as computed by `along`.

**3.**
$\mathbf{a} \cdot F(G(\mathbf{b})) = \overline{F}(\mathbf{a}) \cdot G(\mathbf{b}) = \overline{G}(\overline{F}(\mathbf{a})) \cdot \mathbf{b}$.
The adjoint of $\overline{F}F$ is $\overline{F}\enspace \overline{\overline{F}} = \overline{F}F$.

**4.** $S'(\mathbf{a}) = S(\mathbf{a}) + m\thinspace (\mathbf{a} \cdot \mathbf{c})\thinspace \mathbf{c}$. For
a plane in which the body turns, the moment of inertia grows by $m$ times the square of the
part of $\mathbf{c}$ that lies in this plane, which is the square of the distance between
the two axes.

## Chapter 16

**1.** For an even number of dimensions, since $I$ has as many factors as there are
dimensions. In the plane it is the half turn.

**2.** The line $x = c$ goes to $x = c + 2$, and $y = c$ to $y = -c$: a shift combined with
a mirror along the way. It is the motion from each footprint to the next one of the other
foot.

**3.** The product has the terms $1$, `g01`, `g02` and `g12`. The last one squares to $-1$
and belongs to a rotation: two boosts in different directions are a boost *and* a rotation.

**4.** With 18 terms the result is of the order $10^{10}$, and with 100 terms the error is
still $2 \cdot 10^{-4}$, no matter how many more you add. The largest term is about
$8 \cdot 10^{11}$, and an `f64` keeps only 16 of its digits. With halving, the error is
$3 \cdot 10^{-15}$.

**5.** By $2\delta$.

## Chapter 17

**1.** With $x + 2y - 7 = 0$ and $3x - y = 0$, the product is
$-7\thinspace \mathbf{e} _{12} - 7\thinspace \mathbf{e} _{20} - 21\thinspace \mathbf{e} _{01}$. Divided by the weight
$-7$, this is the point $(1, 3)$.

**2.** The median through $A$ is $A \vee (B + C)$. Since $A \vee A = 0$, the point
$A + B + C$ lies on it, and by symmetry on the other two. It is the center of mass of the
corners.

**3.** The product $(-Q)(-P) = QP$ is a translation by twice the vector from $P$ to $Q$.
With $P = (1, 0)$ and $Q = (3, 1)$ the origin moves to $(4, 2)$.

**4.** The edge had the direction $\mathbf{e}_1$ and now has the direction $\mathbf{e}_2$,
so the angle is 90°. The versor is the translation by $(30, 10)$ times the quarter turn
around the origin, and its bivector part is the point $(10, 20)$.

**5.** The point lies inside if $(P_i \vee P _{i+1}) \vee X$ is positive for every edge.

**6.** You see that something is wrong, but not what. With a fourth station, there are four
groups of three. The one without the wrong bearing has a small triangle.

## Chapter 18

**1.** $\mathbf{e} _{13} + 2\thinspace \mathbf{e} _{01} - \mathbf{e} _{03}$. The line has the direction
$-\mathbf{e}_2$, and its nearest point to the origin is $(1, 0, 2)$.

**2.** Moving $\mathbf{e}_1$ through the four factors of $I$ needs three exchanges with
other vectors, which changes the sign. A bivector needs six. $I^2 = 0$, because it contains
$\mathbf{e}_0$ twice.

**3.** For a unit line and a point, the size of the plane $L \vee P$ is the distance. For
two parallel lines, take any point of the first one.

**4.** `angle` is $2\frac13$ turns, 840°, and `slide` is 7. From the motor, `Screw::of`
finds 120° and the same slide, because the motor knows only the result.

**5.** Parallel axes at the distance $a$: a translation by $2a$. Axes that cross at a right
angle: a half turn around the third perpendicular direction. Axes that pass each other at a
right angle: the same half turn, with a slide by $2a$.

**6.** Dividing by the norm repairs the coefficient of 1 in $M\widetilde{M}$, but not the
one of $I$. The points do not notice, because $I$ anticommutes with them and the error
cancels in the sandwich. Lines commute with $I$, so there it adds up: the result has
$L \wedge L \neq 0$ and is no longer a line. A test that only moves points would not find
this mistake.

## Chapter 19

**1.**
$\mathbf{n}_o \wedge \mathbf{n} _\infty = \frac12(\mathbf{e}_5 - \mathbf{e}_4) \wedge (\mathbf{e}_4 + \mathbf{e}_5) = -\mathbf{e} _{45}$.

**2.** $r^2 = 3^2 - 1 = 8$. The inversion maps this sphere to itself. Points outside the
unit sphere and points inside are exchanged along it.

**3.** The distance $a$ becomes $r_1^2/a$ and then $a\thinspace r_2^2/r_1^2$, so the factor is
$(r_2/r_1)^2$.

**4.** With 10,000 there is no result at all: `points` returns `None`, because rounding
errors have changed the sign of the square. After a shift by $-10000$ and back, the answer
is exact.

**5.** The image lies outside at the distance $r^2/a$, with the charge $-q\thinspace r/a$, which is
larger than $q$. The charge is pulled toward the nearest point of the wall.

**6.** A line is a circle through infinity, so points on a line have no center and an
infinite radius. `center` returns `None`. `radius_squared` returns `None` for whole numbers.
But with measured numbers, the weight is only almost zero, and the result is absurdly large,
such as $10^{28}$. A program should treat a very large radius as a straight line.

## Chapter 20

**1.** $(2 + \varepsilon)(2 - \varepsilon) = 4$, so the quotient is
$\frac12 - \frac14\varepsilon$, and $-1/x^2 = -\frac14$ at 2.

**2.** Yes, up to rounding.

**3.** At $x = -0.2153$ and $x = 1.5486$. The second derivative $6x - 4$ is $-5.29$ and
$5.29$, so the first one is a maximum.

**4.** The slope is $-25$ at 60 mm, $-1$ at 100 mm and $-0.0028$ at 1 m. If a near object
moves by a millimeter, its image moves by 25 mm. For distant objects, the image hardly
moves.

**5.** $-1$, $1$ and `NaN`. At zero, the slope of the root is infinite and the slope of
$x^2$ is zero.

**6.** The origin has the velocity $(4, -4)$. Only the center $(4, 4)$ stands still.

## Chapter 21

**1.** With $\mathbf{v} = \mathbf{e}_1$ and $\mathbf{a} = 2\thinspace \mathbf{e}_2$, the curvature is
$2\thinspace \mathbf{e} _{12}$. The best circle has the radius $\frac12$ and its center at
$(0, \frac12)$.

**2.** $b^2/a$ at the end of the long axis, and $a^2/b$ at the end of the short one.

**3.** For a flat helix, the frame behaves as on a circle, and nothing is twisted. For a
steep one, the twist is a full turn: the rail goes almost straight up, the frame stays as it
is, and $\mathbf{N}$ turns around once with the staircase.

**4.** $0$ and $2\thinspace \mathbf{e} _{12}$. The first field is the stream against a wall.

**5.** The distance grows fastest outward, by 1 per unit. For $1/|\mathbf{x}|$ the chain
rule gives $-\mathbf{x}/|\mathbf{x}|^3$.

**6.** It remains $2\pi$. The difference between two paths is the rotation in the area
between them, and there it is zero.

## Chapter 22

**2.** Two 3×4 matrices need 36 multiplications and 27 additions. Two motors need 48
multiplications, if the 16 products with $\mathbf{e}_0^2$ are left out. The counter also
shows 48 additions, but eight of them only add something to zero, so 40 would be enough.

**3.** No, it is symmetric only up to signs. In `G3` the sign changes for two different
basis vectors, for two different planes, and for a vector with a plane that contains it. The
scalar and $I$ commute with everything, and a vector commutes with the plane perpendicular
to it.

**4.** The result is `None`. It is a good example, because this is what a user has to know
and would not expect.

**5.** The second and the third. `Vector3` with a private field can no longer be written as
`Vector3 { x, y, z }`. The order in `Rotor3` is invisible from outside, and a method with a
default does not disturb existing implementations.

## Chapter 23

**1.** $r = \sqrt[3]{\mu\thinspace (T/2\pi)^2} = 42164$ km, which is 35,793 km above the ground.

**2.** The triangle has the base $ae$ and the height $b\sin E$. So the area from the focus
is $\frac12 ab\thinspace (E - e\sin E)$, and it grows evenly from 0 to $\pi ab$.

**3.** 36 of the 92.4 minutes.

**4.** 14 km for a target directly below. At 420 s the strip is 51 km wide across the line
of sight, but on the ground it is about 320 km long in the direction in which the camera
looks, because the line of sight is so flat.

**5.** In the frame of the camera, the delta is at $(434.8, 0, 0)$ km at 600 s. The second
and third coordinates are zero, since the camera looks along $\mathbf{e}_1$.

**6.** The angle is about 40°, so it takes 20 seconds. Meanwhile the satellite flies on by
150 km, and a better program would aim at the attitude that is needed after these 20
seconds.
