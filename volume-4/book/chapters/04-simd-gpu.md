# Chapter 4 · Data Layout, SIMD and the GPU

A laser scanner delivers a point cloud: millions of points, all to be moved by the same
rigid motion. There is one motion, and there are many points. So the interesting question is
no longer how to write the product. It is how to feed it.

A processor core can apply one instruction to several numbers at once, and a graphics card
does the same for thousands of points. Both ask for the same thing: data in long, regular
rows, and no surprises. In this chapter you will see how much this is worth. You will also
see that it is worth a lot to turn the motor into a matrix first, that the layout of the
points matters less than is often said, and that on a graphics card both matter less than
the way to the card and back.

**In this chapter you will learn:**

- arrays of structures and structures of arrays;
- how to write a loop that the compiler can turn into vector instructions, and how to find
  out whether it did;
- what single precision costs, for a point and for a long chain of motions;
- how the same calculation looks on a graphics card, as a matrix and as a motor;
- where the time goes when a graphics card helps.

## One motion, many points

From Chapter 3 we know the sum. A motor becomes a matrix with 21 multiplications, and each
point then needs 9. With a hundred thousand points, the 21 do not count. So the plan for
this chapter is settled before we begin: *convert once, then use the matrix.*

This is no defeat for motors. A motor is the better form for composing motions, for
interpolating them, for storing them and for finding them from measurements. All of this
happens before the points come in. The conversion is a function call, `to_matrix`, and it
goes in one direction only. Going back from a matrix that is not quite a rotation any more
is the unpleasant one.

## Rows and columns

How do the points lie in memory? The natural way is a list of points, each of them with its
three coordinates:

![Eight points in memory, in three layouts.](../images/ch04-layouts.svg)

The first row is called an *array of structures*. The other way stores all $x$, then all $y$, then
all $z$, a *structure of arrays*:

```rust
/// Many points, stored as three long rows: all `x`, all `y`, all `z`.
///
/// The rows have the same length, so the fields are private.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Points<T = f64> {
    x: Vec<T>,
    y: Vec<T>,
    z: Vec<T>,
}

impl<T: Scalar> FromIterator<[T; 3]> for Points<T> {
    fn from_iter<I: IntoIterator<Item = [T; 3]>>(points: I) -> Self {
        // Pairs can be unzipped into two collections, so nest them for three.
        let ((x, y), z) = points.into_iter().map(|[x, y, z]| ((x, y), z)).unzip();
        Self { x, y, z }
    }
}

impl<T: Scalar> Points<T> {
    /// The number of points.
    pub fn len(&self) -> usize {
        self.x.len()
    }

    /// Are there no points?
    pub fn is_empty(&self) -> bool {
        self.x.is_empty()
    }

    /// The points, one after the other.
    pub fn iter(&self) -> impl Iterator<Item = [T; 3]> {
        let rows = self.x.iter().zip(&self.y).zip(&self.z);
        rows.map(|((&x, &y), &z)| [x, y, z])
    }

    /// Moves all points by a motion, given as three rows of a matrix.
    pub fn transform(&mut self, rows: &[[T; 4]; 3]) {
        let points = self.x.iter_mut().zip(&mut self.y).zip(&mut self.z);
        for ((x, y), z) in points {
            let (p, q, r) = (*x, *y, *z);
            [*x, *y, *z] = rows.map(|[a, b, c, d]| a * p + b * q + c * r + d);
        }
    }
}
```

Why should this be better? A core of the machine on which we measure, an Apple M4 Pro, has
registers with 128 bits. They hold two `f64` or four `f32`, and one instruction multiplies
all of them. Many processors in desktop computers and servers have registers with 256 or 512
bits. This is *SIMD*, for "single instruction, multiple data". To use it, two neighboring
$x$ have to get into the same register. In a structure of arrays they are neighbors in
memory already.

The first layout has an advantage too. A point is in one piece. Code that jumps around in
the cloud, for example to find the neighbors of a point, loads one place instead of three. A
compromise is to cut the rows into short pieces, the last layout in the picture. The program
uses blocks of eight points:

```rust
/// Eight points: rows again, but short ones.
#[derive(Clone, Copy)]
struct Block<T, const N: usize = 8> {
    x: [T; N],
    y: [T; N],
    z: [T; N],
}

impl<T: Scalar, const N: usize> Block<T, N> {
    fn transform(&mut self, rows: &[[T; 4]; 3]) {
        let points = self.x.iter_mut().zip(&mut self.y).zip(&mut self.z);
        for ((x, y), z) in points {
            let (p, q, r) = (*x, *y, *z);
            [*x, *y, *z] = rows.map(|[a, b, c, d]| a * p + b * q + c * r + d);
        }
    }

    /// The same, one new row after the other.
    fn transform_by_rows(&mut self, rows: &[[T; 4]; 3]) {
        let [x, y, z] = rows.map(|[a, b, c, d]| {
            std::array::from_fn(|i| a * self.x[i] + b * self.y[i] + c * self.z[i] + d)
        });
        *self = Self { x, y, z };
    }
}
```

The two methods of `Block` compute the same numbers in a different order. Remember them.
One of them will surprise us.

## Letting the compiler do it

There are no vector instructions in the listings. Stable Rust has functions for them, one
set for each family of processors, in `std::arch`. A portable version, `std::simd`, exists
only in the nightly compiler at this time. But in most cases one does not need either,
because the compiler finds the vector instructions by itself, if the loop allows it:

- the number of rounds is known when the loop starts, and nothing leaves it early;
- there is no bounds check inside. Iterators such as `zip` have none, and `row[i]` may have
  one;
- no round needs the result of the previous one;
- it can be sure that writing to one row does not change another. In Rust, mutable
  references guarantee this.

The matrix loop fulfills all four. These are the times for a hundred thousand points:

| Way | Median, per point | Fastest to slowest |
|---|---|---|
| the engine, `Versor::apply` | 238 ns | 214 to 260 |
| typed motor, each point on its own | 5.7 ns | 4.9 to 6.9 |
| matrix, points one after the other | 0.85 ns | 0.77 to 0.97 |
| matrix, three rows | 0.67 ns | 0.58 to 0.84 |
| matrix, blocks of 8 | 0.68 ns | 0.61 to 0.88 |
| matrix, blocks of 8, `transform_by_rows` | 3.7 ns | 3.4 to 4.9 |
| matrix, three rows, `f32` | 0.30 ns | 0.28 to 0.47 |
| matrix, blocks of 8, `f32` | 0.35 ns | 0.31 to 0.44 |

(Apple M4 Pro, Rust 1.101, `ch04_point_cloud times`.)

Three things are remarkable.

First, after the step from the engine to the types, the next big one is that from the motor
to the matrix. It is bigger than the count of multiplications says. The count went from 51
to 9, but the time fell to a seventh or an eighth.

Second, the layout matters *less* than everybody says. The ranges of the third and the
fourth row overlap. According to our rules, this is a tie. To see why, look at what the
compiler made of the third version. This is the loop, copied from the program that was
measured:

```text
ld3.2d   { v20, v21, v22 }, [x16]
fmul.2d  v23, v20, v0[0]
fmul.2d  v24, v21, v1[0]
fadd.2d  v23, v23, v24
fmul.2d  v24, v22, v2[0]
fadd.2d  v23, v23, v24
fmul.2d  v24, v20, v3[0]
fmul.2d  v25, v21, v4[0]
fadd.2d  v24, v24, v25
fmul.2d  v25, v22, v5[0]
fadd.2d  v24, v24, v25
fmul.2d  v25, v20, v6[0]
fmul.2d  v26, v21, v7[0]
fadd.2d  v25, v25, v26
fmul.2d  v20, v22, v16[0]
fadd.2d  v20, v25, v20
fadd.2d  v22, v17, v20
fadd.2d  v20, v19, v23
fadd.2d  v21, v18, v24
st3.2d   { v20, v21, v22 }, [x16], #48
subs     x17, x17, #0x2
b.ne     0x100001408
```

You do not have to know the language of this processor to read it. `fmul.2d` multiplies two
doubles at once, and `fadd.2d` adds two. There are nine of each. That is the matrix, applied
to two points. The first instruction, `ld3`, loads six numbers and sorts them into three
registers: two $x$, two $y$, two $z$. The hardware changes the layout on the way. Not every
processor can do this so cheaply, and with longer registers and more numbers for each point
the rows win clearly. But one should measure before rewriting a program.

Third, look at `transform_by_rows`. It does the same arithmetic with the same blocks and is
five times slower. The assembly shows the reason: the inner closure was not inlined, so
every number was fetched by a call. The compiler divides a crate into pieces, and works on
them in parallel. By default a release build has 16 such *codegen units*, and here a small
function of the standard library ended up in a different piece than its caller. With

```toml
[profile.release]
codegen-units = 1
```

the same source takes 0.64 ns, as fast as the others, and the build takes longer. Nothing in
the source tells you this. If a loop is important, look at the times, and if they are odd,
at the instructions.

> [!WARNING]
> The option `--emit asm` of the compiler uses a single codegen unit. It showed a perfect
> loop for the slow version. To see what really runs, disassemble the finished program, for
> example with `objdump -d`.

## Half the digits

`f32` takes half of the memory, and twice as many numbers fit into a register. So the last
two rows are twice as fast. What do we pay?

```text
largest difference to typed motors, in m
engine                 below 1e-12
matrix, f64            below 1e-12
matrix, f32            7e-6
```

A hall of 40 meters, and the largest error is 7 thousandths of a millimeter. The scanner
measures with an error of 2 millimeters. For a single motion, single precision is more than
good enough.

For a chain of motions it is a different matter. The program turns a joint of a robot in
small steps, a thousand for a full turn, and composes the motors:

```rust
/// A robot joint makes many small steps. How far is the product of all of them from a
/// motion, and what does it make of a meter?
fn drift() -> Option<()> {
    let axis = Line::through(Vector3::new(1.0, 0.0, 0.0), Vector3::E3);
    // A full turn needs exactly 1000 steps.
    let step = Motor::rotation(axis, std::f64::consts::TAU / 1000.0)?;
    let double = step.coefficients();
    let single = double.map(|x| x as f32);
    println!("\nsteps      |M|² - 1, f32    |M|² - 1, f64    length of a meter, f32");
    let (mut a, mut b) = (Motor::IDENTITY.coefficients(), [0.0_f32; 8]);
    b[0] = 1.0;
    let excess = |m: [f64; 8]| m[..4].iter().map(|x| x * x).sum::<f64>() - 1.0;
    for count in 1..=1_000_000 {
        a = compose(&double, &a);
        b = compose(&single, &b);
        if [1000, 10_000, 100_000, 1_000_000].contains(&count) {
            let (long, short) = (excess(a), excess(b.map(f64::from)));
            // A sandwich with a motor of the wrong size stretches everything.
            let [s, yz, zx, xy, ..] = b.map(f64::from);
            let turn = Even3::from(s) + Bivector3::new(yz, zx, xy).into();
            let meter = (turn * Vector3::E1 * turn.reverse()).vector.length();
            println!("{count:7} {short:16.1e} {long:16.0e} {meter:25.6}");
        }
    }
    Some(())
}
```

```text
steps      |M|² - 1, f32    |M|² - 1, f64    length of a meter, f32
   1000          -2.6e-5            1e-13                  0.999974
  10000          -2.5e-4            1e-12                  0.999746
 100000          -2.6e-3            9e-12                  0.997374
1000000          -2.4e-2            9e-11                  0.975512
```

A motor should satisfy $\lvert M\rvert^2 = 1$. After a million steps in `f32`, it is 2.4%
too small. In the engine this does no harm: the weight of a point shrinks along with it, and
the position stays right. But fast code relies on $\lvert M\rvert^2 = 1$. The `apply` of
Chapter 2 leaves the weight alone, so everything that this motor moves shrinks by 2.4%, and
a meter is 975 millimeters long. The error grows in proportion to the number of steps. The
step itself has been rounded, and its length is wrong by a few parts in $10^8$, the same in
every step. So the errors do not average out.

In `f64` the same thing happens, a few hundred million times smaller. For both, the remedy
is to call `renormalized` from time to time. A better remedy is not to compute long chains
at all: a joint that has made $n$ steps is at the angle $n\theta$, and one exponential gives
its motor.

So a good division of labor is: motions in `f64`, points in `f32`. Compose the few motors
with all digits, make a matrix, round it once, and send it to the many points.

## On the graphics card

A graphics card has thousands of small arithmetic units. It was built to do the same
calculation for each pixel, and a *compute shader* lets it do the same for each point. The
program for the card is written in a language of its own. In Rust, the crate `wgpu` is the
usual way to the card, and its language is called WGSL.

This is the first program of the book that needs outside crates. It lives in a package of
its own, `volume-4/gpu/`, so that you download them only if you want to run it.

First, the shader declares what it receives: the motion, the points, and a place for the
results.

```wgsl
struct Motion {
    // Three rows of the matrix.
    rows: array<vec4<f32>, 3>,
    // The motor q + p I, each part as (e23, e31, e12, 1).
    turn: vec4<f32>,
    shift: vec4<f32>,
}

@group(0) @binding(0) var<uniform> motion: Motion;
@group(0) @binding(1) var<storage, read> before: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> after: array<vec4<f32>>;
```

Everything is in `f32`, and most cards have nothing else that is fast. Then comes the
function that runs once for each point. It gets the number of the point as an argument:

```wgsl
@compute @workgroup_size(64)
fn by_matrix(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= arrayLength(&before) {
        return;
    }
    let p = before[id.x];
    let r = motion.rows;
    after[id.x] = vec4(dot(r[0], p), dot(r[1], p), dot(r[2], p), p.w);
}
```

The points have four numbers here, $x$, $y$, $z$ and the weight. With this, the shift is
part of the product: `dot(r[0], p)` contains $d \cdot w$. The points of projective geometry
have a practical side.

And this is the motor, without a detour through the matrix:

```wgsl
@compute @workgroup_size(64)
fn by_motor(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= arrayLength(&before) {
        return;
    }
    let p = before[id.x];
    let b = motion.turn.xyz;
    let s = motion.turn.w;
    let c = motion.shift.xyz;
    let t = motion.shift.w;
    // q x q̃, with the bivector of q as the vector b; then the shift of the origin.
    let turned = p.xyz + 2.0 * cross(b, cross(b, p.xyz) - s * p.xyz);
    let origin = 2.0 * (s * c - t * b + cross(c, b));
    after[id.x] = vec4(turned + origin * p.w, p.w);
}
```

It is the formula $q\thinspace \mathbf{x}\thinspace \widetilde{q}$ from Volume 1, Part II, written with cross
products because WGSL has them built in. The bivector of $q$ is stored as the vector
$\mathbf{b}$ of its three coefficients.

The largest part of the program is neither of these. It is the traffic:

```rust
/// Sends the points to the card, moves them `repeats` times, and reads the result.
fn run(
    &self,
    pipeline: &ComputePipeline,
    motion: Motor,
    points: &[[f32; 4]],
    repeats: u32,
) -> Result<Vec<[f32; 4]>, Box<dyn Error>> {
    let buffer = |contents: &[u8], usage| {
        let descriptor = BufferInitDescriptor {
            label: None,
            contents,
            usage,
        };
        self.device.create_buffer_init(&descriptor)
    };
    let bytes = bytemuck::cast_slice(points);
    let motion = buffer(&motion_bytes(motion), BufferUsages::UNIFORM);
    let before = buffer(bytes, BufferUsages::STORAGE);
    let empty = |usage| {
        let descriptor = wgpu::BufferDescriptor {
            label: None,
            size: bytes.len() as u64,
            usage,
            mapped_at_creation: false,
        };
        self.device.create_buffer(&descriptor)
    };
    let after = empty(BufferUsages::STORAGE | BufferUsages::COPY_SRC);
    let result = empty(BufferUsages::MAP_READ | BufferUsages::COPY_DST);

    let entries: Vec<_> = (0..)
        .zip([&motion, &before, &after])
        .map(|(binding, buffer)| wgpu::BindGroupEntry {
            binding,
            resource: buffer.as_entire_binding(),
        })
        .collect();
    let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });

    let mut encoder = self.device.create_command_encoder(&Default::default());
    for _ in 0..repeats {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        // One group of the shader handles 64 points.
        let groups = u32::try_from(points.len().div_ceil(64))?;
        pass.dispatch_workgroups(groups, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&after, 0, &result, 0, bytes.len() as u64);
    self.queue.submit([encoder.finish()]);

    let slice = result.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    self.device.poll(wgpu::PollType::wait_indefinitely())?;
    let view = slice.get_mapped_range()?;
    Ok(bytemuck::cast_slice(&view).to_vec())
}
```

The program creates buffers on the card, copies the points into one of them, describes which
buffer belongs to which number in the shader, puts the commands into a list, sends it off,
waits, and copies the result back. It does not look so, but this is a short version.

| 4 million points | Matrix | Motor |
|---|---|---|
| largest error | 0.003 mm | 0.006 mm |
| there and back, per point | 4.2 ns (4.1 to 5.5) | 4.2 ns (4.1 to 4.3) |
| only the shader, per point | 0.145 ns (0.144 to 0.159) | 0.145 ns (0.144 to 0.147) |

(Apple M4 Pro, wgpu 30. The median of 21 runs, with the fastest and the slowest. For the
last row, the shader runs a hundred additional times, and the difference is divided by a
hundred.)

Compare this with the 0.30 ns of a single processor core. The shader itself is faster, but
not by a large factor. *The way to the card and back takes almost thirty times longer than
the calculation.* For moving points once, the card is the wrong tool. It pays off if the
points stay there: if they are displayed, or if a hundred calculations follow one after the
other. On a card with its own memory, behind a cable or a bus, the way is longer and the
shader is faster, and the conclusion is the same.

And the motor against the matrix? A tie. The motor needs three times as much arithmetic. But
the shader spends its time waiting for the points, not computing. If each point has its *own*
motion, the picture changes. A motor has 8 numbers and a matrix 12, and what costs time is
loading them. This speaks for motors, in addition to the reason for which programs that
animate characters use dual quaternions: they can be blended (Chapter 8).

## At work: a scan of a hall

The program for the processor simulates what a scanner sees in a hall, points on the floor
and on two walls:

```rust
/// What a scanner in a hall of 40 m by 20 m by 8 m sees: points on the floor and on two
/// walls, with an error of up to 2 mm.
fn scan(count: usize) -> Vec<Vector3> {
    let mut random = Random::new(6);
    let mut point = |i: usize| {
        let [u, v] = [40.0, 20.0].map(|size| random.between(0.0, size));
        let noise = random.between(-0.002, 0.002);
        match i % 3 {
            0 => Vector3::new(u, v, noise),
            1 => Vector3::new(u, 20.0 + noise, 0.4 * v),
            _ => Vector3::new(40.0 + noise, v, 0.2 * u),
        }
    };
    (0..count).map(&mut point).collect()
}
```

The scanner stood somewhere in the hall, and looked in some direction. To combine its points
with those of other positions, all of them have to be moved into the same frame. The
comparison takes the typed motor of Chapter 2 as the reference and determines the distance
of each point from its place, for each of the other ways:

```rust
let exact: Vec<Vector3> = points
    .iter()
    .map(|&p| motion.apply(Point::from(p)).vector)
    .collect();
let farthest = |moved: &mut dyn Iterator<Item = Vector3>| {
    let errors = moved.zip(&exact).map(|(a, b)| a.deviation(b));
    errors.fold(0.0, f64::max)
};
```

How would a real program be built? The files of large scans have more points than fit into
the memory. So one reads a piece of some thousand points, moves it, and writes it. A piece
should fit into the cache of the core. Then use several cores, one piece for each. With 0.3
ns for each point, a core moves three billion points per second, and *reading* them is by
far the slowest part. At this point, nobody should improve the product any more.

How the program found out *where* the scanner stood is another question, and a more
interesting one. It is the subject of Chapter 10.

## Common confusions

**"SIMD code has to be written with special functions."** Sometimes. First write a simple
loop over slices of equal length, and look at what the compiler does with it.

**"A structure of arrays is always faster."** It was a tie here. It wins if a loop needs only
some of the fields, or if the registers are longer. It loses if you visit points in random
order.

**"The GPU is a hundred times faster."** It may be, for the part of the work that happens on
the card. The number that counts is the time from the question to the answer.

**"A drifting motor means that motors are numerically bad."** Matrices drift as well, and in
six ways instead of two, since all six conditions on the columns can be violated. A motor
is repaired with a square root and a division.

## Summary

- For one motion and many points, convert the motor to a matrix once. In a loop that uses
  vector instructions, a point takes less than a nanosecond.
- The compiler vectorizes simple loops: a fixed number of rounds, no bounds checks, no
  dependence between rounds. Look at the disassembled program if a time is odd.
- The layout in rows helps, but on this machine not beyond the spread of the measurements.
- `f32` is accurate enough for points, and too coarse for long chains of motions. Keep motions
  in `f64`, and renormalize.
- On the graphics card, motor and matrix are equally fast. The transfer takes much longer
  than the arithmetic, so it pays to leave data on the card.

## Exercises

1. Which angle does a joint have after $n$ steps of $\theta$ if every step is wrong by
   $10^{-8}$ of its size? How large is the error at the end of an arm of 1 m after a million
   steps of 0.36°? *Hint:* the total angle is $2\pi \cdot 1000$.

2. Write a method `Points::centroid` that computes the mean of all points. Does the compiler
   use vector instructions for it? *Hint:* a sum depends on the previous sum, and additions
   must not be reordered. What changes if you keep four sums and add them at the end?

3. Write the method `renormalized` of `Motor` for eight `f32` numbers, and call it every
   thousand steps in `drift`. How large is the error of the length now, and how large is the
   error of the *angle*? *Hint:* normalizing repairs the size, but it does not know the
   angle.

4. Measure `Points::transform` for 100, 10,000 and 1,000,000 points. Where does the time per
   point change? *Hint:* compare the size of the data with the caches of your processor.

5. Move the points with several threads. *Hint:* `std::thread::scope`, and `chunks_mut` for
   each of the three rows. From how many points on is it worth it?

6. Let the shader apply a different motor to each point. *Hint:* the motions become a
   storage buffer like the points. How many bytes per point have to be loaded now, with
   motors and with matrices?
