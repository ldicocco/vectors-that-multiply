# Appendix B · Measuring Performance

This volume makes claims such as "faster" and "not worth the trouble", and every one of them
has to rest on a measurement that you can repeat. This appendix describes how the
measurements are made, what can go wrong, and how to read the results. It contains no
timings: numbers belong to the chapter that needs them, next to the name of the machine that
produced them.

## Say what you want to know

A measurement answers one question. "Is the typed motor faster than the engine?" is not yet
a question. Faster at composing two motors? At moving one point, or a million? With data
that is already in the cache, or fresh from memory? The chapters measure **tasks** with a
meaning, such as "move 10,000 points by one motion", because a task includes the loading,
storing and looping that a single product hides.

Write the question down before the code, and decide what result would change your mind. It
is surprisingly easy to go on measuring until the favorite wins.

## Release builds

A debug build of a numerical library can be slower than the release build by a large factor,
and by different factors for different designs: small functions on small types depend on
inlining, and debug builds do not inline. Timings from debug builds say nothing. All
measurements use

```sh
cargo run --release --example ch01_baseline
```

with Cargo's default release profile. A chapter that changes the profile (link-time
optimization, one codegen unit, instructions of the local processor) says so and shows both
results.

> [!WARNING]
> `RUSTFLAGS="-C target-cpu=native"` lets the compiler use everything your processor has. The
> program may then fail on another machine, and the comparison with somebody else's numbers
> is off. Use it as an experiment, not as a default.

## Keeping the compiler honest

The optimizer removes work whose result nobody uses, and computes in advance whatever it can.
A naive benchmark multiplies two constant motors, ignores the product, and reports that the
product takes no time at all. That is a correct measurement of an empty loop.

The standard library has the remedy: `std::hint::black_box` returns its argument unchanged,
and asks the compiler to assume nothing about it. Two places need it:

- around the **inputs**, so that the result cannot be computed at compile time;
- around the **result**, so that the computation cannot be dropped.

The documentation calls it a hint, with no guarantee, so the assembly has the last word (see
below).

## Batches, warm-up and spread

A single rotor product takes less time than reading the clock. So the clock is read before
and after a *batch* of many calls, and the time is divided. This is the
idea. The programs of this volume use a version that also finds a suitable number of calls,
`measure` in `volume-4/code/src/timing.rs`:

```rust
use std::hint::black_box;
use std::time::Instant;

/// The time per call of `work` in nanoseconds, for `samples` batches, sorted.
fn measure<R>(samples: usize, calls: u32, mut work: impl FnMut() -> R) -> Vec<f64> {
    let mut batch = || {
        let start = Instant::now();
        for _ in 0..calls {
            black_box(work());
        }
        start.elapsed().as_secs_f64() * 1e9 / f64::from(calls)
    };
    batch(); // warm-up: this result is thrown away
    let mut times: Vec<f64> = (0..samples).map(|_| batch()).collect();
    times.sort_by(f64::total_cmp);
    times
}
```

Four decisions are hidden in it.

- **The unit.** A `Duration` counts whole nanoseconds. Dividing one by the number of calls
  rounds a fast operation down to zero, so the function computes with `f64`.
- **The warm-up.** The first batch pays for loading the code and the data into the caches and
  for waking up the processor. Its result is discarded.
- **Several samples.** One number cannot tell you how much to trust it. The function returns
  all batches, sorted, so that the caller can report the fastest, the middle one and the
  slowest.
- **The calls.** Choose enough of them that a batch lasts at least a few milliseconds, or the
  clock and the operating system dominate the result.

The caller hides the input: `measure(21, 100_000, || black_box(a) * black_box(b))`.

## Which number to report

Noise on a computer almost always makes a program slower: another process runs, the processor
cools down by slowing down, memory is busy. The **minimum** therefore estimates how fast the
code can be, and the **median** how fast it usually is. The mean is the least useful of the
three, since one interruption can move it far.

The chapters report the median and give the fastest and slowest sample with it. Two results
whose ranges overlap are reported as equal, even when one median is smaller. For decisions
that hang on a few percent, use a tool that does the statistics: the crate `criterion` is the
usual choice in Rust. It repeats, detects outliers and compares with the previous run.

## The machine

A result without its machine is a rumor. Each table names the processor and the compiler
version. The operating system was macOS, and the flags are those of `cargo build --release`
without any change. Some rules while measuring:

- plug in the laptop, and close what you can;
- do not measure two things at the same time: they share caches, memory and heat;
- interleave the candidates (A, B, A, B) instead of running all of A first, so that a slow
  change of conditions hits both (`measure` does not do this, which is one more reason to
  distrust small differences);
- remember that many processors have fast and slow cores, and that the operating system
  decides which one you get.

Then repeat the comparison on a second, different machine if you can. A ranking that changes
from one processor to the next is a result too, and an important one.

## Latency and throughput

A processor starts new operations before old ones are finished. If each product needs the
result of the previous one, as in composing a long chain of motors, the time per product is
its *latency*. If the products are independent, as in moving many points, several overlap,
and the time per product, the inverse *throughput*, can be several times shorter. Both are
true, and they answer different questions. The programs of this volume work on many
independent items, so their tables show the throughput.

## Counting instead of timing

Some costs can be counted exactly, and counts do not vary from run to run:

- multiplications and additions, by running the generic engine with a scalar type that counts
  its operations;
- bytes per object, with `size_of`;
- instructions executed, with a simulator such as Valgrind on Linux.

Counts explain timings and make good regression tests, because CI machines are too noisy for
timing. They do not replace timings: two programs with the same number of multiplications can
differ widely in speed when one of them waits for memory.

This is also how the volume keeps its outputs checkable. A program prints its counts and
results to standard output, which is compared with a snapshot. Timings go to standard error,
which is not.

## Reading the assembly

When a result is surprising, look at what the compiler produced. The compiler itself can
print it:

```sh
cargo rustc --release --lib -- --emit asm
```

The file is written below `target/release/`, and it is long.

> [!WARNING]
> With `--emit asm`, the compiler puts the whole crate into a single unit. Without it, a
> release build is divided into up to 16 of them, and may inline differently. So the file can
> show a program that you have not measured. If it matters, disassemble the program itself,
> with `objdump -d target/release/examples/<name>`.

Three habits make such a listing readable:

- mark the function under study `#[inline(never)]`, so that it exists as a unit of its own;
- keep it small: one product, arguments by reference, the result by value;
- look for the few things that matter instead of reading line by line.

The things that matter are: **calls** where you expected inlining; **branches** to a panic,
which reveal a bounds check inside a loop; **scalar or vector** instructions, visible in the
register names; and **loads and stores** that move data around without computing. The
subcommand of the crate `cargo-show-asm` prints one function at a time, with its source lines,
and is more comfortable than searching a file.

An empty function where you expected arithmetic is the sign of a benchmark that measures
nothing.

## Comparing accuracy along with speed

A faster formula is sometimes a less accurate one. Single precision doubles what fits into a
register, and leaves about seven decimal digits. Scaling a motor back to length 1 after every
step costs time, and leaving it out lets errors grow. A chapter that offers a faster version
also states the largest difference from the reference engine over a set of random inputs, and
the length of the chain after which it was measured.

## A checklist

Before you believe a benchmark, your own or someone else's:

1. Is the question stated, and does the task resemble the real use?
2. Is it a release build, with the flags given?
3. Do all candidates compute the same thing, and is that tested?
4. Are inputs and results protected with `black_box`, and does the assembly contain the work?
5. Was there a warm-up, and are several samples reported with their spread?
6. Are the machine and the compiler named?
7. Was each candidate given a fair chance: its natural data layout, its recommended settings?
8. Is a difference smaller than the noise called a tie?

The seventh point is the hardest. The author of a comparison knows one of the candidates
better than the others, and it is usually the winner.
