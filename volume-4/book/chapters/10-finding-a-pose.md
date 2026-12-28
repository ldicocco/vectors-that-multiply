# Chapter 10 · Finding a Pose

A satellite photographs the sky and recognizes a dozen stars. The camera has measured the
directions in which it sees them. A catalog contains the directions in which they really
are. Which rotation takes one set to the other? No rotation does so exactly, because every
measurement has an error. The question is which one does it best.

The same problem appears when two laser scans are to be laid on top of each other, or when a
camera is bolted to a robot and nobody knows precisely how. The mathematician Grace Wahba
posed it in 1965, for satellites. It has a beautiful answer. The error is a quadratic
function of the rotor, so the best rotor is an eigenvector.

**In this chapter you will learn:**

- how to find the best rotation between two sets of directions;
- why this is easier with the four coefficients of a rotor than with a matrix;
- how to predict the uncertainty of the result;
- how to align two scans when nobody says which points belong together;
- how to average rotations, and how to calibrate a camera on a robot.

## The best rotor

We have pairs of vectors $\mathbf{x}_i$ and $\mathbf{y}_i$, and look for a rotor $R$ that takes
each $\mathbf{x}_i$ close to its $\mathbf{y}_i$:

![Measured directions (blue) and those of the catalog (dashed), before and after the best rotation.](../images/ch10-stars.svg)

"Best" needs a definition. As usual, we take the sum of the squared errors. Expand the
squares. The lengths do not depend on $R$, because a rotation does not change them, and only
the mixed term is left:

$$
\sum_i \lVert \mathbf{y}_i - R\thinspace \mathbf{x}_i\widetilde{R} \rVert^2 = c - 2 \sum_i \langle \mathbf{y}_i R\thinspace  \mathbf{x}_i \widetilde{R} \rangle
$$

So the sum on the right has to be as large as possible. It contains $R$ twice. If you write
$R$ as four coefficients $q_0, \dots, q_3$, the sum is

$$
\sum_{j,k} F_{jk}\thinspace q_jq_k
$$

with a symmetric table $F$ of 4×4 numbers. This is a quadratic form, and the condition is
that $q$ has the length 1. In Volume 1, Chapter 15 and Volume 2, Chapter 14 you have seen
where such a form is the largest: along the principal direction with the largest factor. In
other words, $q$ is the eigenvector of $F$ for its largest eigenvalue.

How does one find the table? One evaluates the form for the basis elements $1$,
$\mathbf{e} _{23}$, $\mathbf{e} _{31}$ and $\mathbf{e} _{12}$. No formula has to be derived:

```rust
/// The even element with the coefficients `s`, `e23`, `e31` and `e12`.
fn even([scalar, yz, zx, xy]: [f64; 4]) -> Even3 {
    let bivector = Bivector3::new(yz, zx, xy);
    Even3 { scalar, bivector }
}

/// The four elements of which every rotor is a sum.
const BASIS: [[f64; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// The rotation that brings the first vector of each pair as close as possible to the
/// second one: the sum of the squared distances is the smallest.
///
/// Longer vectors have more weight. `None` if the pairs leave the rotation open,
/// because all vectors are parallel, or almost.
pub fn best_rotor(pairs: &[[Vector3; 2]]) -> Option<Rotor3> {
    let basis = BASIS.map(even);
    // The sum of ⟨y A x B̃⟩, for basis elements A and B.
    let form = basis.map(|a| {
        basis.map(|b| {
            let term = |&[x, y]: &[Vector3; 2]| y.dot((a * x * b.reverse()).vector);
            pairs.iter().map(term).sum::<f64>()
        })
    });
    let [_, _, (second, _), (largest, best)] = principal_directions(form);
    let total: f64 = pairs.iter().map(|[x, y]| x.length() * y.length()).sum();
    (largest - second > 1e-12 * total)
        .then(|| Rotor3::normalize(even(best)))
        .flatten()
}
```

The function `principal_directions` comes from Volume 2, Chapter 14. There it found the
vibrations of a molecule. In attitude control, the method is named after Paul Davenport, who
developed it for NASA, and its table is usually written with quaternions. It has a well-known
relative: collect the products of the coordinates in a 3×3 matrix, and take its singular
value decomposition. Both find the same rotation, since both minimize the same sum.

Why is it a good idea to look for a rotor instead of a matrix? A rotation matrix has nine
entries with six conditions. The four coefficients of a rotor have one condition, and it is
of the simplest kind. An eigenvector fulfills it by definition. This is a real advantage of
rotors. Quaternions have it as well.

A weight is not needed as a parameter. If a measurement is more reliable than the others,
make both vectors longer.

The test does not trust the derivation. It takes pairs of vectors that have nothing to do
with each other, and checks that no other rotation is better:

```rust
#[test]
fn exact_pairs_give_the_exact_motion() {
    let mut random = Random::new(100);
    for _ in 0..200 {
        let exact = motor(&mut random);
        let pairs: [_; 5] = std::array::from_fn(|_| {
            let x = random.vector3();
            [x, exact.place(x)]
        });
        let found = best_motor(&pairs).expect("five points are enough");
        assert!(found.deviation(&exact) < 1e-9);
    }
}

#[test]
fn no_small_turn_is_better() {
    let mut random = Random::new(101);
    for _ in 0..50 {
        // Vectors that have nothing to do with each other: far from an exact fit.
        let pairs: [_; 6] =
            std::array::from_fn(|_| [random.vector3(), random.vector3()]);
        let best = best_rotor(&pairs).expect("not parallel");
        let error = |rotor: Rotor3| -> f64 {
            let distance = |[x, y]: [Vector3; 2]| y - rotor.rotate(x);
            pairs.map(|p| distance(p).length_squared()).iter().sum()
        };
        for _ in 0..20 {
            let other = Rotor3::exp(random.vector3().plane() * 0.01) * best;
            assert!(error(other) > error(best));
            let far = Rotor3::exp(random.vector3().plane()) * best;
            assert!(error(far) > error(best));
        }
    }
}
```

## How sure is it?

One direction is not enough. The satellite could still turn about it, and nothing would
change. In this case the two largest eigenvalues are equal, and `best_rotor` returns `None`.
Two directions are enough in principle. But what if they are close together?

There is a picture that answers this without any calculation. Imagine the stars as small
masses on the sphere, at the ends of long rods. A small turn of this object by the angle
$\varepsilon$ about an axis moves each star by $\varepsilon$ times its distance from the
axis. The sum of the squares is $\varepsilon^2$ times the *moment of inertia*. A large moment
of inertia means that even small turns would be noticed. For errors of the size $\sigma$ in
each direction, the uncertainty of the angle is

$$
\frac{\sigma}{\sqrt{I}}
$$

with the moment of inertia $I$ about this axis, and with a mass of 1 for each star. This
holds for a principal axis. For any other one, with the components $b_1, b_2, b_3$ along the
principal axes, it is $\sigma\sqrt{b_1^2/I_1 + b_2^2/I_2 + b_3^2/I_3}$. The program
`ch10_star_tracker` uses the function `Inertia::of_points` from Volume 2, Chapter 7 for it.
It was written for tennis rackets.

The camera sees 10° to each side, and each star is measured with an error of 10 seconds of
arc. This is about the size of a coin seen from 500 meters.

```rust
println!("errors in seconds of arc   across the view    about the line of sight");
for count in [2, 4, 12, 40] {
    let seen = stars(&mut random, count);
    let mut errors = Vec::new();
    for _ in 0..1000 {
        // The attitude: from the frame of the camera to the frame of the catalog.
        let attitude = Rotor3::exp(random.vector3().plane() * 0.1);
        let photo = |star: &Vector3| *star + random.normal3() * NOISE;
        let pairs: Vec<_> = seen
            .iter()
            .map(photo)
            .zip(&seen)
            .map(|(photo, &star)| [photo, attitude.rotate(star)])
            .collect();
        let found = best_rotor(&pairs).ok_or("the stars are in one place")?;
        // What is wrong, seen from the camera.
        errors.push((attitude.inverse() * found).log());
    }
    let [x, y, z] = typical(&errors);
    println!("{count:4} stars, measured {x:12.1} {y:8.1} {z:18.1}");
    // The prediction: noise divided by the root of a moment of inertia.
    let masses: Vec<_> = seen.iter().map(|&star| (1.0, star)).collect();
    let (inertia, axes) = Inertia::of_points(&masses).ok_or("not finite")?;
    let variance = |about: Bivector3| {
        let b = axes.inverse().rotate_plane(about);
        b.yz * b.yz / inertia.yz
            + b.zx * b.zx / inertia.zx
            + b.xy * b.xy / inertia.xy
    };
    let [x, y, z] = [Bivector3::E23, Bivector3::E31, Bivector3::E12]
        .map(|plane| variance(plane).sqrt() * NOISE * ARC);
    println!("           predicted{x:12.1} {y:8.1} {z:18.1}");
}
```

```text
errors in seconds of arc   across the view    about the line of sight
   2 stars, measured          7.0     10.1               82.9
           predicted         7.1     10.0               80.8
   4 stars, measured          5.2      5.3               34.8
           predicted         5.1      5.1               33.8
  12 stars, measured          3.1      3.0               21.0
           predicted         3.0      2.9               20.7
  40 stars, measured          1.6      1.6               11.4
           predicted         1.6      1.6               11.6
```

The prediction is right, within what one can expect from 1,000 runs. With 40 stars, the
direction in which the camera looks is known to 1.6 seconds of arc. The rotation *about* this
direction is seven times less certain. All the stars are close to this axis, and their moment
of inertia about it is small. For this reason, satellites carry two star cameras that look in
different directions. Each one supplies what the other one lacks.

## Adding the translation

For points instead of directions, the motion has a translation, too. This part is easy.
For any rotation, the best translation brings the *center* of the first set to the center of
the second one. So subtract the centers, find the rotation, and shift:

```rust
/// The mean of several points. Without any points, its coordinates are not numbers.
pub fn center(points: impl ExactSizeIterator<Item = Vector3>) -> Vector3 {
    let count = points.len() as f64;
    points.sum::<Vector3>() / count
}

/// The motion that brings the first point of each pair as close as possible to the
/// second.
///
/// `None` if the pairs leave it open, because all points lie on a line.
pub fn best_motor(pairs: &[[Vector3; 2]]) -> Option<Motor> {
    let [from, to] = [0, 1].map(|side| center(pairs.iter().map(|pair| pair[side])));
    let arrows: Vec<_> = pairs.iter().map(|&[x, y]| [x - from, y - to]).collect();
    let rotor = best_rotor(&arrows)?;
    Some(Motor::from_parts(rotor, to - rotor.rotate(from)))
}
```

One could ask why the motor, with its eight coefficients, is not found in one step, as an
eigenvector. The reason is the metric of the projective algebra. The four coefficients with
$\mathbf{e}_0$ do not contribute to the length, and the condition that they have to fulfill
is of a different kind. It can be done, and it leads to the same two steps.

## Nobody knows the pairs

A laser scanner stands in front of a part and measures thousands of points. Then it is
carried to the other side. To join the scans, we need the motion from one position to the
other. But no point says to which point of the other scan it belongs.

A famous method guesses. Suppose that each point belongs to the one that is the *closest at
the moment*. For these pairs, find the best motion. Now the scans are a little closer
together, and the guess gets better. Repeat this until nothing changes. It is known as
*iterative closest point*, and was published by Paul Besl and Neil McKay in 1992.

![The method at the start, after 3 rounds and after 30: every point of the blue scan looks for its closest partner.](../images/ch10-scans.svg)

```rust
/// A point of a surface, with the direction in which the surface looks there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Where the point is.
    pub place: Vector3,
    /// The unit vector perpendicular to the surface.
    pub normal: Vector3,
}

/// A point of a scan, and its partner on a model.
pub type Pair = (Vector3, Sample);

/// For each point of a `scan`, moved by `motion`, the closest one of a `model`.
///
/// Returns only the given `share` of the pairs, those with the smallest distances.
pub fn closest_pairs(
    scan: &[Vector3],
    model: &[Sample],
    motion: Motor,
    share: f64,
) -> Vec<Pair> {
    let closest = |&point: &Vector3| {
        let place = motion.place(point);
        let distance = |other: &Sample| (other.place - place).length_squared();
        let others = model.iter().map(|other| (distance(other), other));
        let (distance, other) = others.min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some((distance, (place, *other)))
    };
    let mut pairs: Vec<_> = scan.iter().filter_map(closest).collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    pairs.truncate((share * scan.len() as f64).ceil() as usize);
    pairs.into_iter().map(|(_, pair)| pair).collect()
}

/// The motion that brings every point as close as possible to its partner.
pub fn toward_points(pairs: &[Pair]) -> Option<Motor> {
    let pairs: Vec<_> = pairs.iter().map(|&(x, y)| [x, y.place]).collect();
    best_motor(&pairs)
}
```

The parameter `share` is important. Each scanner sees sides of the part that the other one
does not see. Points on these sides have no partner, but the method gives them one all the
same, and they pull in a wrong direction. So the pairs with the largest distances are left
out.

In the figure you can see a weakness of the method. After 3 rounds, the blue curve is close
to the outline, but it is turned. To get into the right position, it has to slide along the
outline. The pairs of closest points hold it back, because each point would have to move away
from its partner. This can take many rounds, and the method can also get stuck for good.

The remedy is not to ask for the *point*, but for the *surface* at this point. A scanner
knows the direction in which the surface looks, from the neighbors of each point. The new
condition is that a point gets into the plane of its partner, and it may slide in it.

For a small motion with the screw $\Theta$, how far does a point move in the direction
$\mathbf{n}$? We know the answer from the last chapter. Let $N$ be the line through the point
in this direction. The number is $\Theta \vee N$, as the power of a force is $V \vee W$. This
is one linear equation for the six coefficients of $\Theta$:

```rust
/// The small motion that brings every point as close as possible to the *surface* at
/// its partner. It is free to slide along the surface.
pub fn toward_planes(pairs: &[Pair]) -> Option<Motor> {
    let mut equations = LeastSquares::new(6);
    for &(point, Sample { place, normal }) in pairs {
        // A small motion with the screw Θ moves the point by Θ ∨ N along the normal N.
        let Line { direction, moment } = Line::through(point, normal);
        let factors = [moment, direction].map(<[f64; 3]>::from);
        let terms: Vec<_> = factors.into_iter().flatten().enumerate().collect();
        equations.add(&terms, normal.dot(place - point));
    }
    let [a, b, c, d, e, f] = equations.solve(0.0)?.try_into().ok()?;
    Some(Motor::exp(Line {
        direction: Vector3::new(a, b, c),
        moment: Vector3::new(d, e, f),
    }))
}
```

`ch10_two_scans` tries everything on a steel bracket that is 80 mm long. It has the points of
two scans from different sides, and starts with a wrong position:

```rust
let mut random = Random::new(3);
let model = scan(&mut random, &part, Vector3::new(1.0, 1.0, 1.0), 1500);
let other: Vec<Vector3> =
    scan(&mut random, &part, Vector3::new(1.0, -0.4, 1.0), 300)
        .iter()
        .map(|sample| sample.place)
        .collect();
println!("error in mm                         after 5 rounds       20       80");
for degrees in [5.0, 20.0, 40.0, 80.0_f64] {
    // The second scanner stands somewhere else, and nobody knows exactly where.
    let turn = Bivector3::new(0.48, 0.64, 0.6) * degrees.to_radians();
    let start = Motor::from_parts(Rotor3::exp(turn), Vector3::new(4.0, -3.0, 2.0));
    let steps: [(&str, Step); 2] =
        [("points", toward_points), ("planes", toward_planes)];
    for (name, step) in steps {
        for share in [1.0, 0.7] {
            let percent = share * 100.0;
            print!("start {degrees:2.0}° wrong, {name}, {percent:3.0}% of pairs");
            let mut motion = start;
            for round in 1..=80 {
                let pairs = closest_pairs(&other, &model, motion, share);
                motion = step(&pairs).ok_or("the pairs leave it open")? * motion;
                if [5, 20, 80].contains(&round) {
                    print!(" {:8.2}", error(motion));
                }
            }
            println!();
        }
    }
}
```

```text
error in mm                         after 5 rounds       20       80
start  5° wrong, points, 100% of pairs     4.18     3.88     3.88
start  5° wrong, points,  70% of pairs     5.19     3.25     3.11
start  5° wrong, planes, 100% of pairs     6.20     6.20     6.20
start  5° wrong, planes,  70% of pairs     0.07     0.07     0.07
start 20° wrong, points, 100% of pairs     9.35     4.31     4.04
start 20° wrong, points,  70% of pairs    11.24     6.96     5.94
start 20° wrong, planes, 100% of pairs     6.04     6.04     6.04
start 20° wrong, planes,  70% of pairs     0.06     0.07     0.07
start 40° wrong, points, 100% of pairs    17.03     4.75     4.00
start 40° wrong, points,  70% of pairs    25.30    14.52    10.73
start 40° wrong, planes, 100% of pairs     5.62     6.20     6.20
start 40° wrong, planes,  70% of pairs     6.56     0.07     0.07
start 80° wrong, points, 100% of pairs    72.52    32.91     4.04
start 80° wrong, points,  70% of pairs    87.43   107.19   115.07
start 80° wrong, planes, 100% of pairs    90.92   102.77   102.78
start 80° wrong, planes,  70% of pairs    96.48    98.10    98.13
```

- With planes and with 70% of the pairs, the error falls to 0.07 mm, in five rounds or a few
  more. The points themselves have errors of 0.05 mm.
- With all pairs, the result is wrong by several millimeters. The hidden sides pull.
- With points as partners, the result is not good either, and more rounds do not help. The
  method is stuck in a position in which the pairs hold each other back. There are 1,500
  points of the model, and between them there is a distance of one or two millimeters, so a
  point seldom has an exact partner. A denser model helps only if the start is good.
- If the start is wrong by 80°, every method fails, or needs luck. All of them look only at
  what is near.

The last item is the real limit. No linear algebra helps against wrong pairs. One needs a
good first guess, for example from the encoders of a turntable, or from a few points that can
be recognized.

There is also a trap that has to do with the shape. In a first version, the bracket had only
flat sides, at right angles. The two scanners had only two directions of surfaces in common,
the top and the front. So the part could slide along both, and the result was wrong by more
than two millimeters, with excellent distances to all planes. The real part now has a pin and
a beveled edge. In measuring technology, one places small spheres next to the part for this
purpose.

## The mean of rotations

Three star cameras give three slightly different attitudes. What is the mean? Adding the
rotors and scaling the result is a good approximation, as in Chapter 8. But $R$ and $-R$ are
the same rotation, and one has to choose the signs.

With an eigenvector, the question of signs disappears. The product $q_jq_k$ of two
coefficients does not change if all of them change their sign. So sum these products over all
rotors, and look for the direction in which the sum is the largest:

```rust
/// The rotation in the middle of several others: the sum of the squared distances of
/// their *matrices* is the smallest, so `R` and `-R` count as the same.
///
/// `None` if there is no single one, as for two rotations that are half a turn apart.
pub fn mean_rotor(rotors: &[Rotor3]) -> Option<Rotor3> {
    let mut form = [[0.0; 4]; 4];
    for &rotor in rotors {
        let Even3 { scalar, bivector } = rotor.into();
        let q = [scalar, bivector.yz, bivector.zx, bivector.xy];
        for (row, a) in form.iter_mut().zip(q) {
            for (entry, b) in row.iter_mut().zip(q) {
                *entry += a * b;
            }
        }
    }
    let [.., (second, _), (largest, best)] = principal_directions(form);
    if largest - second <= 1e-12 * largest {
        return None;
    }
    Rotor3::normalize(even(best))
}
```

There is another definition that is closer to the geometry. In the mean of ordinary numbers,
the differences from the mean have the sum zero. For rotations, the differences are
logarithms. Start somewhere, take the mean of the logarithms of what is missing, turn by it,
and repeat. Do both agree?

```text
spread of 20 rotations   between the two means
                    1°                  0.000°
                   10°                  0.024°
                   40°                  4.670°
                   80°                 12.359°
```

For measurements of the same thing, there is no difference that matters. For rotations that
point everywhere, there is one. But then it is a good question whether there should be a mean
at all.

## A camera on a robot

At the end, a problem from the factory. A camera is mounted on the hand of a robot. The arm
knows exactly where its hand is. The camera knows where it is relative to a board with a
pattern. But where is the camera, relative to the hand? One cannot measure this with a ruler,
because the center of the camera is somewhere inside the lens.

So let the robot look at the same board from several poses. Between two of them, the hand has
made the motion $A$, which the arm reports. The camera has made the motion $B$, which follows
from the images of the board. Both are the same motion, seen from two frames, and between them
is the unknown pose $X$:

![Two ways from the old camera to the new hand. They must agree.](../images/ch10-loop.svg)

$$
AX = XB
$$

Multiply with $\widetilde{X}$ from the right, and this is $A = XB\widetilde{X}$. The motor $X$
*moves the motion* $B$ to $A$. The logarithm goes along:

$$
\log A = X\thinspace (\log B)\thinspace \widetilde{X}
$$

And what is the logarithm? A screw: a line in space, with an angle and a slide. So the
problem has turned into something that we can imagine. **The camera sees an axis of rotation,
and the arm sees an axis of rotation. Bring these lines on top of each other.** If you have
two axes that are not parallel, there is only one way to do it.

The directions of the lines supply the rotation, and we already know how. The moments supply
the translation. If a line with the direction $\mathbf{d}$ is shifted by $\mathbf{t}$, its
moment changes by $\mathbf{t} \times \mathbf{d}$. That is linear in $\mathbf{t}$:

```rust
/// The motion that brings the first line of each pair as close as possible to the
/// second.
///
/// It works for sums of lines too, such as the logarithms of motions. `None` if the
/// pairs leave the motion open, because all lines are parallel.
pub fn best_motor_for_lines(pairs: &[[Line; 2]]) -> Option<Motor> {
    let directions: Vec<_> =
        pairs.iter().map(|pair| pair.map(|l| l.direction)).collect();
    let rotor = best_rotor(&directions)?;
    // A shift by `t` changes the moment of a line by `t × d`: three linear equations.
    let mut equations = LeastSquares::new(3);
    for &[from, to] in pairs {
        let d = rotor.rotate(from.direction);
        let rest = to.moment - rotor.rotate(from.moment);
        equations.add(&[(1, d.z), (2, -d.y)], rest.x);
        equations.add(&[(2, d.x), (0, -d.z)], rest.y);
        equations.add(&[(0, d.y), (1, -d.x)], rest.z);
    }
    let shift: [f64; 3] = equations.solve(0.0)?.try_into().ok()?;
    Some(Motor::from_parts(rotor, shift.into()))
}

/// The pose `X` of a camera on a hand, from several poses of the hand, and of a board
/// that the camera saw at the same moments.
///
/// `None` if the hand never turned, or always about parallel axes.
pub fn hand_from_camera(views: &[[Motor; 2]]) -> Option<Motor> {
    let mut pairs = Vec::new();
    for (i, [hand, board]) in views.iter().enumerate() {
        for [other_hand, other_board] in &views[..i] {
            // The same motion, seen from the hand and seen from the camera: A X = X B.
            let of_hand = hand.inverse() * *other_hand;
            let of_camera = *board * other_board.inverse();
            pairs.push([of_camera.log(), of_hand.log()]);
        }
    }
    best_motor_for_lines(&pairs)
}
```

Rotations by large angles have long direction vectors, and so they get more weight. This is
what we want, because their axes are known better.

Homer Chen described the problem with the axes of screws in 1991. Konstantinos Daniilidis
turned this into a method with dual quaternions in 1999, which finds the rotation and the
translation in one step. Dual quaternions are the motors of the projective algebra under
another name. Our method takes two steps, like the older one by Roger Tsai and Reimar Lenz
(1989), which uses matrices. This is one of the best examples for the algebra of lines.

By the way, there is a check that needs no $X$ at all. The angle of $A$ must be that of $B$,
and the slides along the axes must agree, too. If they do not, somebody has bumped into the
board.

## At work: planning a calibration

How many poses does one need, and which ones? `ch10_hand_eye` simulates it, with errors that
are typical for a good arm and a good camera:

```rust
/// Poses of the hand, as the robot reports them, and of a board, as the camera sees it.
/// The camera looks at the board from half a meter, tilted by up to `tilt` radians.
fn views(
    random: &mut Random,
    mounting: Motor,
    tilt: f64,
    count: u32,
) -> Vec<[Motor; 2]> {
    let base_from_board = Motor::translation(Vector3::new(600.0, 100.0, 0.0));
    (0..count)
        .map(|i| {
            // The tilt goes once around, and the camera also turns about its view.
            let toward = TAU * f64::from(i) / f64::from(count);
            let tilted = Bivector3::E23 * toward.cos() + Bivector3::E31 * toward.sin();
            let look = Rotor3::exp(Bivector3::E12 * random.between(-tilt, tilt))
                * Rotor3::exp(tilted * (tilt * random.between(0.5, 1.0)));
            let board_from_camera =
                Motor::from(look) * Motor::translation(Vector3::E3 * -500.0);
            let hand = base_from_board * board_from_camera * mounting.inverse();
            [
                error(random, 1e-4, 0.05) * hand,
                error(random, 3e-4, 0.1) * board_from_camera.inverse(),
            ]
        })
        .collect()
}
```

```text
tilt   poses   error of the mounting: in degrees   in mm
  5°      10                            0.146        1.29
 15°      10                            0.053        0.43
 40°      10                            0.021        0.17
 40°       4                            0.036        0.31
 40°      40                            0.009        0.08
```

Each row is the result of 200 simulated calibrations. Compare the first three rows. With the
same number of poses, the error gets seven to eight times smaller if the hand turns by up to 40°
instead of 5°. Compare the last one with the third. Four times as many poses make the error
only half as large.

So a careful choice of poses is worth more than patience. The picture with the lines says
why. If the hand turns by a small angle, the axis is uncertain, as the crossing of two lines
at a small angle is uncertain. Tsai and Lenz derived the same rule from their formulas. With
the lines, one can see it.

## Common confusions

**"More pairs give a better result."** Only if the errors are independent, and with the
square root of their number. Good directions are worth more, and wrong pairs do harm.

**"The best rotor has a small error, so it is right."** The error says how well the pairs fit
together. A scan of a flat table fits perfectly, wherever you push it.

**"The mean of the rotation angles is the angle of the mean."** Only if all rotations have
the same plane.

**"The arm is exact, so the calibration must be exact."** The camera has errors as well, and
they remain in the result. Many poses make them smaller, but slowly. In Chapter 12, we will
use the images themselves instead.

## Summary

- The best rotation between two sets of vectors is the eigenvector for the largest eigenvalue
  of a 4×4 table. A rotor has only one condition, and an eigenvector fulfills it.
- The uncertainty about an axis is the measuring error, divided by the root of the moment of
  inertia of the directions.
- For points, the centers supply the translation.
- If the pairs are unknown, guess the closest points and repeat. Leave out the pairs that are
  far apart, and use the planes of the surface instead of its points.
- A camera on a robot is calibrated by laying axes of rotation on top of each other. Large
  angles about different axes make it exact.

## Exercises

1. Two stars are measured, one of them with an error ten times smaller than the other. How do
   you tell `best_rotor`? *Hint:* the squared errors have to be divided by the squares of the
   uncertainties.

2. A magnetometer and an accelerometer supply the directions north and down. Find the attitude
   of a phone with `best_rotor`. What is wrong with the result if the phone is accelerated?
   *Hint:* Volume 2, Chapter 2.

3. In `ch10_two_scans`, start with several rotations, such as the 24 that take a cube to
   itself, and keep the best result. *Hint:* you need a number that says how good a result
   is. The mean distance of the pairs is a candidate.

4. Each scan of a rotating table is aligned with the one before. After a full turn, the last
   scan should match the first one, and it does not. How would you distribute the error?
   *Hint:* `log`, and Chapter 8.

5. Calibrate with a hand that only turns about the vertical axis and moves along it. Which
   part of $X$ remains open? *Hint:* shift the camera along the axis, and turn it about the
   axis. Do the lines change?

6. Show that the angle and the slide of $A$ and $B$ agree. *Hint:* for the scalar part, use
   $\langle XB\widetilde{X}\rangle = \langle B\widetilde{X}X\rangle$. What about the part with
   $\mathbf{e} _{0123}$?
