# Chapter 10 · Basis Blades as Bits

Parts I and II wrote every product out by hand: `x * rhs.x + y * rhs.y`, with a careful sign
in front of each term. For the plane that was a pleasure, for space it was work, and for the
sixteen basis elements of spacetime it would be a punishment. There must be a rule behind
the tables. A machine should apply it, and we should never write a sign again.

There is such a rule, and it is short. A product of basis vectors is a word, such as
$\mathbf{e}_1\mathbf{e}_3$. To multiply two words, write them one after the other, sort the
letters, and cancel the pairs. In this chapter the words become bit patterns. Canceling
pairs turns out to be the operation XOR, and sorting them is counting ones.

**In this chapter you will learn:**

- how a set of basis vectors fits into the bits of an integer;
- why XOR multiplies basis blades, up to a sign;
- how to count the swaps of a sort without sorting anything;
- why the geometric product is associative in every dimension;
- how many basis blades an algebra has;
- what this has to do with electrons.

## Words with sorted letters

A product of basis vectors can be simplified with two rules. Neighbors that are different
may be swapped, which changes the sign. Neighbors that are equal cancel, and leave their
square, which for now is 1. So every product can be brought into a standard form, in which
each basis vector appears at most once and the indices increase:

$$
\mathbf{e}_1\mathbf{e}_3 \cdot \mathbf{e}_2\mathbf{e}_3 =
-\mathbf{e}_1\mathbf{e}_2\mathbf{e}_3\mathbf{e}_3 = -\mathbf{e}_1\mathbf{e}_2
$$

The dot in the middle only marks where one factor ends. The products in standard form are
the **basis blades**. The number 1 is one of them: the empty product.

A basis blade is determined by *which* basis vectors it contains, since their order is
fixed. Each vector is either in it or not. That is one bit of information, and computers
store sets of small numbers as bits of an integer: bit 0 stands for $\mathbf{e}_1$, bit 1
for $\mathbf{e}_2$, and so on. The blade $\mathbf{e} _{13}$ is the number `0b101`, which is 5.

This is `bladeworks/src/blade.rs`:

```rust
/// A product of different basis vectors in increasing order, such as `e1 e3`.
///
/// Bit `i` says whether the `i`-th basis vector is a factor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Blade(u32);

impl Blade {
    /// The empty product, the number 1.
    pub const SCALAR: Self = Self(0);

    /// The blade with these bits.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// The basis vector with this index, counted from 0.
    ///
    /// # Panics
    ///
    /// If the index is not below 32.
    pub const fn vector(index: u32) -> Self {
        assert!(index < u32::BITS, "a blade has at most 32 factors");
        Self(1 << index)
    }

    /// The bit pattern.
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// The number of factors.
    pub const fn grade(self) -> u32 {
        self.0.count_ones()
    }

    /// The position of the blade in an array indexed by bit pattern.
    pub const fn index(self) -> usize {
        // A blade has at most 32 factors, and `usize` at least 32 bits here.
        self.0 as usize
    }

    /// The indices of the factors, in increasing order.
    pub fn factors(self) -> impl Iterator<Item = u32> {
        (0..u32::BITS).filter(move |i| self.0 & (1 << i) != 0)
    }
}
```

`Blade` is a newtype like `Rotor2`, but for another reason. Every `u32` is a valid blade, so
there is no invariant to protect. The type protects against a confusion: a blade is not a
quantity, and adding 1 to it makes no sense.

The **grade**, the number of vectors in the blade, is the number of ones. `count_ones` is a
single instruction on most processors. Most functions here are `const fn`: they can also run
while a program is being compiled, which Volume 4 will use.

> [!NOTE]
> The general engine puts the indices in increasing order, so it knows $\mathbf{e} _{13}$,
> where the module `space` has $\mathbf{e} _{31} = -\mathbf{e} _{13}$. Neither is more
> correct. For a machine, increasing order is the only choice that needs no exceptions.

## XOR cancels the pairs

Which vectors remain when we multiply two blades? Those that are in one of them but not in
both, because a vector that appears twice cancels. "In one, but not in both" is the
definition of the exclusive or, applied bit by bit:

| | binary | blade |
|---|---|---|
| $a$ | `101` | $\mathbf{e} _{13}$ |
| $b$ | `110` | $\mathbf{e} _{23}$ |
| $a$ XOR $b$ | `011` | $\mathbf{e} _{12}$ |

So the whole multiplication table of any geometric algebra, without the signs, is the table
of XOR. The vectors that both contain are found by AND. We will need them in Chapter 11,
where a basis vector can have a square other than 1.

## Counting swaps

What remains is the sign. We need the number of swaps that sort the factors of $a$ followed
by the factors of $b$, or at least whether it is even or odd.

Think of people in two queues, each sorted by height, that are joined into one. Everyone in
the second queue has to walk forward past exactly those people of the first queue who are
taller. So the number of swaps is the number of pairs (one factor of $a$, one factor of $b$)
in which the factor of $a$ has the larger index.

The bits can count these pairs in groups. Shift $a$ to the right by one position. A bit of
$a$ that now stands above a bit of $b$ belonged to an index that is larger by one. The
number of ones in the AND of the two is the number of pairs with distance one. Shift again,
and you count the pairs with distance two, and so on until nothing is left of $a$:

```rust
impl Blade {
    /// The factors that two blades share.
    pub const fn common(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }

    /// The factors left when the shared ones have canceled in pairs.
    pub const fn symmetric_difference(self, rhs: Self) -> Self {
        Self(self.0 ^ rhs.0)
    }

    /// How many swaps of neighbors sort the factors of `self` followed by `rhs`.
    pub const fn swaps(self, rhs: Self) -> u32 {
        // Every factor of `rhs` moves left past the larger factors of `self`.
        // Shifting `self` right by one step at a time lines those pairs up.
        let mut higher = self.0 >> 1;
        let mut count = 0;
        while higher != 0 {
            count += (higher & rhs.0).count_ones();
            higher >>= 1;
        }
        count
    }

    /// The sign from sorting: -1 for an odd number of swaps.
    pub const fn order_sign(self, rhs: Self) -> i8 {
        if self.swaps(rhs) % 2 == 0 { 1 } else { -1 }
    }

    /// The sign from writing the factors backward.
    ///
    /// Reversing `k` factors takes `k (k - 1) / 2` swaps.
    pub const fn reverse_sign(self) -> i8 {
        match self.grade() % 4 {
            0 | 1 => 1,
            _ => -1,
        }
    }
}
```

Follow it for $\mathbf{e} _{13}\mathbf{e} _{23}$. After one shift, `101` has become `010`,
which meets one bit of `110`: one pair. After two shifts it is `001`, which meets none. One
swap in total, so the sign is $-1$. The program `code/examples/ch10_bits.rs` prints these
steps:

```rust
let e13 = Blade::from_bits(0b101);
let e23 = Blade::from_bits(0b110);
println!("e13 = {e13:03b}, e23 = {e23:03b}");
println!("shared factors: {:03b}", e13.common(e23));
println!("what is left:   {:03b}", e13.symmetric_difference(e23));
println!("swaps to sort:  {}", e13.swaps(e23));
println!("sign:           {:+}", e13.order_sign(e23));
```

```text
e13 = 101, e23 = 110
shared factors: 100
what is left:   011
swaps to sort:  1
sign:           -1
```

What about a vector that both blades contain? It needs no swap past its own twin. The two
end up next to each other in the sorted word and cancel there.

The last method counts the swaps that write a blade backward, for the reverse of Chapter 5.
The first factor has to pass $k - 1$ others, the next one $k - 2$, together
$\frac{k(k-1)}{2}$. Whether that is even depends only on the remainder of $k$ divided by 4:
the signs for the grades 0, 1, 2, 3 are $+, +, -, -$, and then they repeat.

### Names for the operations

Rust has the operator traits `BitAnd` and `BitXor`, and for a set of flags they would be the
natural choice. The library uses the names `common` and `symmetric_difference` instead. The
second is also the name of the method on `HashSet`. The reason is the sign `^`. Many
programs for geometric algebra use it for the outer product, and Chapter 4 explained why
this course does not. A line `a ^ b` that is XOR to one reader and the outer product to
another would be a trap.

## Trusting the count

The method `swaps` is short and a little clever, and clever code deserves suspicion. The
best check is a second version that is too simple to be wrong. The test really sorts, one
swap of neighbors at a time, and counts:

```rust
/// Counts the swaps by really sorting the factors, one swap at a time.
fn swaps_by_sorting(a: Blade, b: Blade) -> u32 {
    let mut factors: Vec<u32> = a.factors().chain(b.factors()).collect();
    let mut swaps = 0;
    while let Some(i) = factors.windows(2).position(|w| w[0] > w[1]) {
        factors.swap(i, i + 1);
        swaps += 1;
    }
    swaps
}

#[test]
fn counting_agrees_with_sorting() {
    let blades = || (0..64).map(Blade::from_bits);
    for (a, b) in blades().flat_map(|a| blades().map(move |b| (a, b))) {
        assert_eq!(a.swaps(b), swaps_by_sorting(a, b), "{a:b} {b:b}");
    }
}
```

`windows(2)` looks at all neighbors, and `position` finds the first pair in the wrong order.
The condition is `>`, not `>=`, so equal factors stay where they are. The test compares the
two versions for *all* pairs of blades of a six-dimensional algebra. There are only
$64 \cdot 64 = 4096$ pairs, so nothing has to be random.

## Why the product is associative

In Chapter 4 we checked the associativity of the product in the plane. Now we can see why it
holds in every dimension.

Consider three blades $a$, $b$, $c$, and write their factors one after the other in one long
word. To compute $(ab)c$, we sort and cancel in the first two parts, then in the whole. To
compute $a(bc)$, we begin with the last two. In both cases we take the same word to its
standard form by swapping neighbors and canceling equal ones. So the question is: can
different ways of tidying up the same word give different results?

The letters that remain are the same, since they are those that occur an odd number of
times. For the sign, count the pairs of *different* letters that stand in the wrong order,
the larger one first.

- A swap of two different neighbors changes this number by exactly one, and it changes the
  sign.
- Canceling two equal neighbors changes the number by an even amount, because every other
  letter is in the same relation to both. It does not change the sign.

So the sign changes exactly when the number switches between even and odd. In the standard
form the number is zero. Whichever way we take, the sign is therefore $+1$ if the original
word had an even number of wrong pairs, and $-1$ if it had an odd number. It depends on the
word, not on the way, and so $(ab)c = a(bc)$.

Every multivector is a sum of blades with numbers in front, and the product is distributive,
so what holds for blades holds for all of them. This also settles the doubt from the end of
Chapter 1. The rule $\mathbf{a}^2 = |\mathbf{a}|^2$ is not a contradictory wish, because
here is a set of objects that satisfies it: lists of numbers, one for each bit pattern.

## How many blades?

With $n$ basis vectors there are $n$ bits, and so $2^n$ basis blades. How many of them have
grade $k$? That is the number of ways to choose $k$ out of $n$. The example counts them:

```rust
println!("\nblades of each grade");
for dimension in 2..=5 {
    let mut counts = vec![0; dimension + 1];
    for blade in (0..1 << dimension).map(Blade::from_bits) {
        counts[blade.factors().count()] += 1;
    }
    println!(
        "{dimension} dimensions: {counts:?}, together {}",
        1 << dimension
    );
}
```

```text
blades of each grade
2 dimensions: [1, 2, 1], together 4
3 dimensions: [1, 3, 3, 1], together 8
4 dimensions: [1, 4, 6, 4, 1], together 16
5 dimensions: [1, 5, 10, 10, 5, 1], together 32
```

These are the rows of Pascal's triangle. Each number is the sum of two in the row above, and
there is a reason: a blade of the larger algebra either contains the new vector or does not.

The rows are symmetric. In $n$ dimensions there are as many blades of grade $k$ as of grade
$n - k$, because choosing what is in is the same as choosing what is out. In space this
gives three vectors and three planes, the coincidence behind the cross product. In four
dimensions, four vectors stand against six planes, and no plane can be replaced by a vector.

The growth is something to keep in mind. The conformal algebra of Chapter 19 has 32 blades,
so its full multiplication table has $32 \cdot 32 = 1024$ entries. Volume 4 is largely about
not computing most of them.

## At work: electrons in slots

The minus sign of anticommuting vectors appears in a place that has nothing to do with
geometry. Electrons in an atom occupy states that are like numbered slots. The **Pauli
principle** says that no slot can take two of them, and quantum mechanics adds that
exchanging two electrons changes the sign of the state. This is the outer product:
$\mathbf{e}_2 \wedge \mathbf{e}_2 = 0$ and
$\mathbf{e}_2 \wedge \mathbf{e}_4 = -\mathbf{e}_4 \wedge \mathbf{e}_2$.

So programs for quantum chemistry represent a state with several electrons as a bit pattern,
one bit for each slot, and calculate the sign by counting. The operation "put an electron
into this slot" is, in terms of our library:

```rust
/// Puts an electron into a slot: a sign and the new state, or `None` if it is taken.
fn put(slot: Blade, state: Blade) -> Option<(i8, Blade)> {
    (slot.common(state) == Blade::SCALAR)
        .then(|| (slot.order_sign(state), slot.symmetric_difference(state)))
}
```

```rust
println!("\nelectrons in slots");
let (second, fourth) = (Blade::vector(1), Blade::vector(3));
for (first, then) in [(second, fourth), (fourth, second), (second, second)] {
    match put(then, first) {
        Some((sign, state)) => {
            println!("{first:04b}, then {then:04b}: {sign:+} times {state:04b}");
        }
        None => println!("{first:04b}, then {then:04b}: impossible"),
    }
}
```

```text
electrons in slots
0010, then 1000: -1 times 1010
1000, then 0010: +1 times 1010
0010, then 0010: impossible
```

The same two electrons end up in the same two slots, but with opposite signs, depending on
the order. The third attempt fails, as Pauli demands. There is no geometry here, and the
slots are not directions in space. Only the algebra is the same. Volume 4, Chapter 15
follows this thread.

## Common confusions

**"Is every bivector a basis blade?"** No. $\mathbf{e} _{12} + \mathbf{e} _{23}$ is a sum of
two basis blades. The bit patterns name the *elements of the basis*. A general multivector
has a number for each of them, and Chapter 12 stores those numbers.

**"Bit 0 is $\mathbf{e}_1$?"** Yes. The mathematics counts from 1, the bits count from 0.
The type hides the shift: names are for people, and Chapter 11 attaches them.

**"Why count swaps if only even or odd matters?"** The parity would be enough. The count
costs the same and is easier to test, because the slow version produces the same number.

## Summary

- A basis blade is a set of basis vectors, stored as the bits of an integer. Its grade is
  the number of ones.
- The product of two blades is the XOR of their bits, with a sign.
- The sign is $-1$ to the number of pairs in the wrong order. It is found by shifting, AND
  and counting ones.
- The product is associative because the sign depends only on the word made of all the
  factors, not on how it is sorted.
- $n$ basis vectors give $2^n$ blades, distributed over the grades as in Pascal's triangle.

## Exercises

1. Multiply `1011` by `0110` by hand: the shared factors, what is left, the number of swaps
   and the sign. Check with a program.
   *Hint:* the blades are $\mathbf{e} _{124}$ and $\mathbf{e} _{23}$. Join the two queues.

2. Which blades of space commute with each other? Write a program that prints a table for
   all pairs.
   *Hint:* `a.order_sign(b) == b.order_sign(a)`.

3. Show that two blades of grades $r$ and $s$ with $m$ common factors satisfy
   $ab = (-1)^{rs - m}\thinspace ba$.
   *Hint:* moving a factor of $a$ past all of $b$ costs $s$ swaps, or $s - 1$ if $b$
   contains it.

4. When does $I = \mathbf{e}_1\mathbf{e}_2 \cdots \mathbf{e}_n$ commute with all vectors?
   When is $I^2 = +1$?
   *Hint:* use Exercise 3 for the first question, and `reverse_sign` for the second, since
   $I\widetilde{I} = 1$ if all squares are 1.

5. Write `swaps` as an iterator expression, without `let mut`.
   *Hint:* `std::iter::successors(Some(self.0 >> 1), |&x| (x != 0).then_some(x >> 1))`, then
   `map` and `sum`. Which version is easier to read?
