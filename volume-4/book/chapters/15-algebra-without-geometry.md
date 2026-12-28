# Chapter 15 · Algebra without Geometry

Chapter 10 of Volume 1 made a small discovery on the way to the engine. A basis blade is a row
of bits, and the product of two blades is an exclusive or, with a sign that comes from
counting swaps. Nothing in that sentence mentions length, angle or space.

The same machine turns up wherever things either commute or anticommute. The errors in a
quantum computer do. So do the operations that add and remove electrons. And a branch of
machine learning binds concepts together with an exclusive or, without the sign. This chapter
visits these three places. In none of them is geometric algebra the standard language, and it
does not need to be. The point is that you already know how the machine works.

**In this chapter you will learn:**

- how the operations on many qubits are stored in two rows of bits;
- how a code finds an error without looking at the data;
- why some circuits with a hundred qubits can be simulated on any computer;
- how electrons on a chain of atoms become a rotor in many dimensions, and when they do not;
- how a table of facts fits into one long row of bits, and what this is worth.

## Strings of letters

In the last chapter, X, Y and Z were half turns about the three axes. As elements of the
algebra, take the axes themselves. X is $\mathbf{e}_1$, Y is $\mathbf{e}_2$ and Z is
$\mathbf{e}_3$. They square to 1, and different ones anticommute. For the product of all
three, the books write $XYZ = i$. This is our $I$, the unit volume.

For several qubits, write one letter for each of them, and I for a qubit to which nothing
happens. (Here, the letter I is the number 1, and not the unit volume. Both names are too old
to change.) XZZXI is an operation on five qubits. It is called a *Pauli string*.

How do we store such a string? Y is $i$ times XZ. So X and Z are enough, and each letter needs
two bits: is there an X, and is there a Z?

```rust
/// One of I, X, Y, Z for each of up to 128 qubits, with a factor 1, i, -1 or -i.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PauliString {
    /// Where there is an X or a Y.
    x: u128,
    /// Where there is a Z or a Y.
    z: u128,
    /// The power of `i` in front of the X's, which are followed by the Z's.
    power: u8,
}

impl Mul for PauliString {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        // Each Z of the left factor that has to pass an X of the right one changes the
        // sign.
        Self {
            x: self.x ^ rhs.x,
            z: self.z ^ rhs.z,
            power: (self.power + rhs.power + 2 * parity(self.z & rhs.x)) % 4,
        }
    }
}

impl PauliString {
    /// Is `self * other` the same as `other * self`? Otherwise the sign is different.
    pub fn commutes_with(self, other: Self) -> bool {
        parity(self.x & other.z) == parity(self.z & other.x)
    }
}

/// 1 for an odd number of ones, and 0 for an even one.
fn parity(row: u128) -> u8 {
    u8::from(row.count_ones() % 2 == 1)
}
```

Compare this with the product of blades. The letters are combined by exclusive or, since
$X^2 = Z^2 = 1$. The sign comes from the Z's of the left factor that have to pass an X of the
right one. It is the same idea with a different count. Letters on different qubits always
commute, and so only the pairs on the *same* qubit matter.

Two strings either commute or anticommute. There is nothing in between. Look at each qubit.
If the letters are equal, or if one of them is I, they commute. If they are different, there is
a factor $-1$. An even number of such places makes the strings commute, and an odd number
makes them anticommute. For blades of the grades $r$ and $s$ with $c$ vectors in common, the
rule was that $rs - c$ is even. You found it in an exercise of Volume 1, Chapter 10.

This yes-or-no is all we need for the next section.

## A code that catches errors

Qubits are delicate. A bit of heat, or a pulse that is slightly wrong, and the state is
damaged. An ordinary computer would store each bit three times and take the majority. With
qubits, this is not possible. One cannot copy an unknown state, as we have seen with
teleportation, and looking at it destroys it.

The way out is to ask questions that say nothing about the data. Take these four strings:

```rust
/// The strings that leave the protected states alone.
const CODE: [&str; 4] = ["XZZXI", "IXZZX", "XIXZZ", "ZXIXZ"];

/// What an error does to the answers of the four questions.
fn pattern(code: &[PauliString; 4], error: PauliString) -> Pattern {
    code.map(|string| !string.commutes_with(error))
}

/// All errors that hit a single qubit.
fn single_errors() -> impl Iterator<Item = PauliString> {
    let letters = [PauliString::x, PauliString::y, PauliString::z];
    (0..5).flat_map(move |qubit| letters.map(|letter| letter(qubit)))
}
```

They commute with each other. So there are states that *all* four leave as they are. Five
qubits have $2^5 = 32$ dimensions, and each of the four conditions halves them. Two
dimensions remain. Two dimensions are the space of one qubit. We store our one qubit there,
spread over all five.

Now an error happens, for instance Y on the third qubit. What do the four strings say about the
damaged state? Let $S$ be one of them, and $E$ the error. If they commute, then
$S E \psi = E S \psi = E\psi$, and the string still has the value 1. If they anticommute, then
$S E \psi = -E\psi$, and the value has changed to $-1$. So the four values show which strings
anticommute with the error:

![The error Y on the third qubit meets a different letter in three of the four strings. These three change their answer.](../images/ch15-answers.svg)

The answers depend on the error only, and not on the state $\psi$. We learn what has happened
to the qubit, and nothing about what it contains. That is why the question does no damage.

Does each error have its own pattern? The program goes through all of them:

```rust
// For each pattern the error that explains it.
let mut repairs = HashMap::from([([false; 4], PauliString::default())]);
println!("error   changed answers");
for error in single_errors() {
    let pattern = pattern(&code, error);
    println!(
        "{error:5}   {}",
        pattern.map(|bit| if bit { "1" } else { "0" }).concat()
    );
    repairs.insert(pattern, error);
}
println!("different patterns: {} of 16", repairs.len());
```

```text
error   changed answers
XIIII   0001
YIIII   1011
ZIIII   1010
IXIII   1000
IYIII   1101
IZIII   0101
IIXII   1100
IIYII   1110
IIZII   0010
IIIXI   0110
IIIYI   1111
IIIZI   1001
IIIIX   0011
IIIIY   0111
IIIIZ   0100
different patterns: 16 of 16
```

Four answers have 16 possible patterns. There are 15 errors on a single qubit, and one case
without any error. It fits exactly. No code with fewer than five qubits can repair every error
on one qubit. This one was found in 1996.

One question remains. Real errors are not letters. A pulse that is a bit too strong turns a
qubit by a small angle, and the small angle may have any value. But we know what a turn is: a
rotor $s + B$, a number and a bivector. The number is no error at all, and the bivector is a
sum of X, Y and Z. **Every error on a qubit is a sum of the four letters.** Asking the
questions forces the state to decide for one of them. Then the error is a letter, and can be
repaired as one.

## At work: does it help?

The code repairs one error among five qubits. But five qubits also have more errors than one.
With two of them, the pattern points to a wrong repair. So is it better to have five qubits
with this protection, or one without?

```rust
// Every qubit is hit with a certain probability, by one of the three errors.
let mut random = Random::new(15);
println!("\nerror of a qubit   error of five, after repair");
for percent in [20.0, 10.0, 3.0, 1.0] {
    let runs = 400_000;
    let failures = (0..runs)
        .filter(|_| {
            let letters = [PauliString::x, PauliString::y, PauliString::z];
            let error = (0..5).fold(PauliString::default(), |error, qubit| {
                let is_hit = random.between(0.0, 100.0) < percent;
                let letter = letters[random.between(0.0, 3.0) as usize];
                if is_hit { error * letter(qubit) } else { error }
            });
            let rest = error * repairs[&pattern(&code, error)];
            // Harmless is only what the code itself contains.
            !is_product(&code, rest)
        })
        .count();
    println!(
        "{percent:14.0}%   {:21.2}%",
        100.0 * failures as f64 / f64::from(runs)
    );
}
```

```text
error of a qubit   error of five, after repair
            20%                   24.91%
            10%                    7.93%
             3%                    0.84%
             1%                    0.09%
```

It depends on the quality of the qubits. If each is hit with a probability of 20%, the code
makes everything worse. At 1%, the error is more than ten times rarer than without it. You can
check the last line by hand. There are 10 pairs of qubits with 9 combinations of letters. Each
of these 90 errors has the probability $(p/3)^2$, and all of them are repaired wrongly. This
makes $10p^2$, or 0.1% for $p = 0.01$. The square is the important part. **Qubits that are
ten times better make the protected qubit a hundred times better.**

The program is too optimistic in one respect. It asks the four questions without any mistake.
In a machine, the questions themselves consist of gates with errors. This moves the limit from
which a code helps to much smaller values. Real machines therefore use other codes, with many
more qubits, in which each question involves only a few neighbors. But they work with strings
and patterns in the same way.

## A hundred qubits in a few kilobytes

We have never written down the state of the five qubits. The strings that leave it alone were
enough. This works for many states. Three examples: the qubit 0 is the state that Z leaves
alone. The state that H makes from it is left alone by X. And for the entangled pair of the
last chapter, it is XX and ZZ. For $n$ qubits, $n$ such strings determine the state.

What does a gate do to the strings? If $S$ leaves $\psi$ alone and the gate is $G$, then
$G S G^{-1}$ leaves $G\psi$ alone. It is the sandwich again, and here it acts on strings:

```rust
impl PauliString {
    /// What becomes of the string if H acts on a qubit: X and Z are exchanged.
    pub fn after_h(self, qubit: u32) -> Self {
        let swap = (self.x ^ self.z) & 1 << qubit;
        // Y becomes Z X = -X Z.
        let is_y = (self.x & self.z) >> qubit & 1 == 1;
        Self {
            x: self.x ^ swap,
            z: self.z ^ swap,
            power: (self.power + 2 * u8::from(is_y)) % 4,
        }
    }

    /// What becomes of the string if a controlled X acts on two qubits.
    pub fn after_cx(self, control: u32, target: u32) -> Self {
        // An X of the control spreads to the target, and a Z of the target to the
        // control.
        Self {
            x: self.x ^ (self.x >> control & 1) << target,
            z: self.z ^ (self.z >> target & 1) << control,
            ..self
        }
    }
}
```

A gate changes a few bits in each string. To measure, one compares strings:

```rust
/// A state of several qubits, given by strings that do not change it.
#[derive(Clone, Debug)]
pub struct Stabilized {
    /// One string for each qubit. They commute, and none is a product of the others.
    pub strings: Vec<PauliString>,
}

impl Stabilized {
    /// All qubits are 0: every Z leaves the state as it is.
    pub fn zeros(qubits: u32) -> Self {
        let strings = (0..qubits).map(PauliString::z).collect();
        Self { strings }
    }

    /// Applies H to a qubit.
    pub fn h(&mut self, qubit: u32) {
        for string in &mut self.strings {
            *string = string.after_h(qubit);
        }
    }

    /// Applies a controlled X.
    pub fn cx(&mut self, control: u32, target: u32) {
        for string in &mut self.strings {
            *string = string.after_cx(control, target);
        }
    }

    /// Asks whether a string has the value 1 (`false`) or -1 (`true`).
    pub fn measure(&mut self, question: PauliString, random: &mut Random) -> bool {
        let differs = |string: &PauliString| !string.commutes_with(question);
        let Some(place) = self.strings.iter().position(differs) else {
            // Nothing is open. The answer is in the product of some of the strings.
            return self.sign_of(question);
        };
        // The answer is random, and it replaces a string that does not fit with it.
        let answer = random.between(0.0, 1.0) < 0.5;
        let old = self.strings[place];
        for string in &mut self.strings {
            if !string.commutes_with(question) {
                *string = *string * old;
            }
        }
        self.strings[place] = if answer { -question } else { question };
        answer
    }
}
```

With this, a hundred entangled qubits are no problem:

```rust
// A hundred qubits, all entangled with the first one.
let mut state = Stabilized::zeros(100);
state.h(0);
for qubit in 1..100 {
    state.cx(0, qubit);
}
let bytes = state.strings.len() * size_of::<PauliString>();
println!("\n100 qubits in {bytes} bytes");
for run in 1..=3 {
    let mut copy = state.clone();
    let mut ask = |qubit| copy.measure(PauliString::z(qubit), &mut random);
    let ones = (0..100).filter(|&qubit| ask(qubit)).count();
    println!("run {run}: {ones} of them say 1");
}
```

```text
100 qubits in 4800 bytes
run 1: 0 of them say 1
run 2: 100 of them say 1
run 3: 0 of them say 1
```

The first answer is random, and all the others agree with it. A list of amplitudes would have
needed $2^{100}$ of them. No computer will ever store this.

The last chapter said that no notation removes the $2^n$ amplitudes. How does this fit
together? The answer is in the picture of the arrows. H exchanges the axes $\mathbf{e}_1$ and
$\mathbf{e}_3$. S takes $\mathbf{e}_1$ to $\mathbf{e}_2$. These gates map axes to axes. For one
qubit, they generate exactly the 24 rotations of a cube. So a letter becomes a letter, and a
string becomes *one* string. But T turns by 45°, and $\mathbf{e}_1$ lands in the middle between
two axes. X becomes a sum of X and Y, and the string becomes a sum of two strings. Every
further T can double their number, and soon there are too many again.

The gates that map strings to strings are called *Clifford gates*, after the same William
Clifford. They can be simulated quickly, however entangled the state is. This is known as the
theorem of Gottesman and Knill. So entanglement alone does not make a quantum computer
powerful. One needs at least one gate that is not in the cube.

For real work, there is a better way to measure than ours. If the answer is already certain,
our program has to combine strings until it finds it. Scott Aaronson and Daniel Gottesman keep
a second list of strings that makes this step unnecessary. Their paper *Improved Simulation of
Stabilizer Circuits* (2004) is well written, and after this section you can read it.

## Electrons

Strings and blades are similar. Are they the same? Let us count. For $n$ qubits there are
$4^n$ strings, if one ignores the factor in front. An algebra with $2n$ basis vectors has
$2^{2n}$ blades. That is the same number.

And there is a translation. We need $2n$ strings that square to 1 and all anticommute with each
other. Pascual Jordan and Eugene Wigner found them in 1928. For each qubit, there are two:

$$
\gamma_{2j-1} = Z_1 \cdots Z_{j-1}\thinspace  X_j \qquad\qquad \gamma_{2j} = Z_1 \cdots Z_{j-1}\thinspace  Y_j
$$

X and Y on the same qubit anticommute. For different qubits, the row of Z's makes sure that
there is exactly one place with different letters.

```rust
/// A basis blade, as a string on half as many qubits: the transformation of Jordan and
/// Wigner.
impl From<Blade> for PauliString {
    fn from(blade: Blade) -> Self {
        // The vectors 2j and 2j + 1 become X and Y for the qubit j, after a row of Z's.
        let vector = |index: u32| {
            let qubit = index / 2;
            let before = Self {
                z: (1 << qubit) - 1,
                ..Self::default()
            };
            before
                * if index % 2 == 0 {
                    Self::x(qubit)
                } else {
                    Self::y(qubit)
                }
        };
        blade.factors().map(vector).fold(Self::default(), Self::mul)
    }
}
```

Every blade becomes a string, and the products agree, with all signs. The test compares a
thousand random pairs with the engine of Volume 1:

```rust
#[test]
fn blades_and_strings_have_the_same_products() {
    // Twelve vectors that square to 1, or six qubits: all signs must be the same.
    let mut random = Random::new(151);
    for _ in 0..1000 {
        let mut blade = || Blade::from_bits(random.between(0.0, 4096.0) as u32);
        let (a, b) = (blade(), blade());
        let product = PauliString::from(a) * PauliString::from(b);
        let expected = PauliString::from(a.symmetric_difference(b));
        let sign = a.order_sign(b);
        assert_eq!(product, if sign == 1 { expected } else { -expected });
    }
}
```

Why did Jordan and Wigner need this? They thought of electrons, and not of computers. In
Volume 1, Chapter 10, we put electrons into numbered slots. Each slot is empty or full, like a
bit. To put an electron into a slot, one has to pass the electrons in the slots before it, and
each of them changes the sign. The row of Z's does this. Z is $-1$ for a full slot and 1 for an
empty one. So their product is the swap count of the blades, translated into qubits.

## An electron on a chain

Now let the electrons move. Take a chain of $n$ atoms, and each atom has one slot. (We leave
out that electrons have a spin.) Now and then, an electron hops to a neighboring atom. In
physics, one describes this by an operator for each pair of neighbors, which removes an electron
from one atom and adds it to the other. Write it with the $2n$ vectors $\gamma$, and it is a sum
of two *bivectors*. One is the plane of $\gamma _{2j-1}$ and $\gamma _{2j+2}$, and the other the
plane of $\gamma _{2j+1}$ and $\gamma _{2j}$.

You know what comes next. The state changes by $e^{-tB/2}$, and $B$ is a sum of bivectors. **The
motion of the electrons is a rotor in $2n$ dimensions.** A rotor turns vectors into vectors, and
"an electron at the atom $j$" is a vector. So we can follow it by turning one vector with $2n$
components:

```rust
/// Turns a vector of `2n` dimensions by a small angle in the planes of two neighbors.
fn turn(vector: &mut [f64], step: f64) {
    let (sin, cos) = step.sin_cos();
    for site in 0..vector.len() / 2 - 1 {
        // The planes of the vectors 2j and 2j + 3, and of 2j + 2 and 2j + 1.
        for (a, b) in [(2 * site, 2 * site + 3), (2 * site + 2, 2 * site + 1)] {
            let (x, y) = (vector[a], vector[b]);
            (vector[a], vector[b]) = (cos * x - sin * y, sin * x + cos * y);
        }
    }
}

/// How probable it is to find the electron at each atom.
fn by_rotor(sites: usize, start: usize, steps: u32) -> Vec<f64> {
    let mut vector = vec![0.0; 2 * sites];
    vector[2 * start] = 1.0;
    for _ in 0..steps {
        turn(&mut vector, STEP);
    }
    vector
        .as_chunks()
        .0
        .iter()
        .map(|[x, y]| x * x + y * y)
        .collect()
}
```

The planes of neighboring pairs do not commute. So the program takes small steps and turns in
one plane after the other. To check it, we do the same with all $2^n$ amplitudes. Here each
plane is a string:

```rust
/// The same with one amplitude for each way to fill the atoms with electrons.
fn by_amplitudes(sites: u32, start: u32, steps: u32) -> Vec<f64> {
    let mut state = vec![Even2::from(0.0); 1 << sites];
    state[1 << start] = Even2::ONE;
    let (sin, cos) = (0.5 * STEP).sin_cos();
    // Each plane is a string, and `e^(-θB/2)` is `cos(θ/2) - sin(θ/2) B` for strings
    // too.
    let planes: Vec<PauliString> = (0..sites - 1)
        .flat_map(|site| [(2 * site, 2 * site + 3), (2 * site + 2, 2 * site + 1)])
        .map(|(a, b)| {
            PauliString::from(Blade::vector(a)) * PauliString::from(Blade::vector(b))
        })
        .collect();
    for _ in 0..steps {
        for plane in &planes {
            let turned = plane.apply(&state);
            for (old, new) in state.iter_mut().zip(turned) {
                *old = *old * cos - new * sin;
            }
        }
    }
    let there = |site: u32| {
        let rows = state.iter().enumerate();
        let filled = rows.filter(move |(row, _)| row >> site & 1 == 1);
        filled
            .map(|(_, amplitude)| amplitude.length_squared())
            .sum()
    };
    (0..sites).map(there).collect()
}
```

```text
time   probability at each of eight atoms
 0.0   1.000  0.000  0.000  0.000  0.000  0.000  0.000  0.000
 1.0   0.333  0.495  0.151  0.019  0.001  0.000  0.000  0.000
 2.0   0.001  0.130  0.411  0.318  0.113  0.023  0.003  0.000
 3.0   0.009  0.026  0.012  0.220  0.360  0.248  0.091  0.033
 4.0   0.003  0.003  0.048  0.011  0.044  0.278  0.236  0.376
numbers: 16 and 256, with the same result: true
```

With eight atoms, the vector has 16 components and the list 256 amplitudes, and the results are
the same. With a thousand atoms, the vector has 2000 components, and the list is impossible.

```text
time   typical distance from the start, in atoms
  10     14.14
  20     28.29
  40     56.57
  80    113.14
```

In twice the time, the electron gets twice as far. A person who takes a random step now and
then, forward or backward, would need four times as long for this. The electron spreads as a
wave, and the most likely places are near the two fronts:

![Where the electron is found on a chain of 81 atoms.](../images/ch15-chain.svg)

This should not be oversold. For a single electron, any physicist would write down one complex
number for each atom, and these are just our $2n$ real numbers. Nobody would think of
$2^n$ amplitudes. The $2n$ vectors become useful if there are many electrons, and above all if
their number can change. In a superconductor, electrons appear and disappear in pairs. Then
there is no list with one number for each atom, but there still is a rotor. In the books it is
called a Bogoliubov transformation.

And there is a wall. Electrons repel each other. If two of them are on neighboring atoms, this
costs energy, and the operator for it contains *four* vectors: two for each atom. It has
grade 4, and $e^{-tB/2}$ with a $B$ of grade 4 is not a rotor. It turns a vector into a sum of
vectors, trivectors and more. The shortcut is gone, and one is back at $2^n$ amplitudes. This
is one reason why electrons that repel each other are so much harder to calculate than electrons
that do not. The grade shows you on which side of the wall you are.

## Facts in a long row

The third place is far from physics. Suppose we choose a random row of 10,000 bits for the
word "range", and another one for "accuracy". How much do they differ? In about half of the
bits, of course. And the deviation from one half is tiny, about half a percent. In so many
dimensions, any two random rows are practically equally far from each other. So each concept
can have its own row, without any planning.

From this one can build a memory. It is called *hyperdimensional computing*, and the version
with bits is due to Pentti Kanerva. There are two operations:

```rust
/// A long row of bits that stands for a concept.
#[derive(Clone, Copy, PartialEq)]
struct Row<const N: usize>([u64; N]);

impl<const N: usize> Row<N> {
    fn random(random: &mut Random) -> Self {
        // 32 bits at a time, since an `f64` has no 64 random ones.
        let mut half = || random.between(0.0, 4_294_967_296.0) as u64;
        Self(array::from_fn(|_| half() << 32 | half()))
    }

    /// Binds two concepts, and separates them again.
    fn bind(self, other: Self) -> Self {
        Self(array::from_fn(|i| self.0[i] ^ other.0[i]))
    }

    /// In how many places do two rows differ?
    fn distance(self, other: Self) -> u32 {
        self.bind(other)
            .0
            .iter()
            .map(|word| word.count_ones())
            .sum()
    }

    /// For each place, the opinion of the majority. The number of rows should be odd.
    fn majority(rows: &[Self]) -> Self {
        Self(array::from_fn(|i| {
            (0..64).fold(0, |word, bit| {
                let ones = rows.iter().filter(|row| row.0[i] >> bit & 1 == 1).count();
                word | u64::from(2 * ones > rows.len()) << bit
            })
        }))
    }
}
```

*Binding* is the exclusive or. The result resembles neither of its parts, but binding with one
part again gives back the other. It is the product of blades without the sign. It cancels for
the same reason, since every basis vector squares to 1.

The *majority* is the counterpart of the sum. Its result resembles each of the rows from which
it was made. So here is a caliper, with three properties, in a single row:

```rust
let mut concept = || Row::<156>::random(&mut random);
let names = [
    "range", "accuracy", "owner", "150 mm", "0.02 mm", "workshop",
];
let rows: [Row<156>; 6] = array::from_fn(|_| concept());
let [range, accuracy, owner, length, error, place] = rows;
let pairs = [range.bind(length), accuracy.bind(error), owner.bind(place)];
let caliper = Row::majority(&pairs);
println!("the range of the caliper, compared with 9984 bits of each concept:");
let blurred = caliper.bind(range);
for (name, row) in names.iter().zip(rows) {
    let share = f64::from(blurred.distance(row)) / 9984.0;
    println!("  {name:9} {:5.1}% different", 100.0 * share);
}
```

```text
the range of the caliper, compared with 9984 bits of each concept:
  range      49.7% different
  accuracy   50.3% different
  owner      49.7% different
  150 mm     25.5% different
  0.02 mm    50.1% different
  workshop   50.8% different
```

To ask for the range, bind the whole table with "range". The pair with the range falls apart,
and its value remains. The two other pairs become noise. The result differs from "150 mm" in only
a quarter of the bits, and from everything else in half of them. A quarter is right. With three
rows, the majority differs from the first one only if the two others agree against it.

## At work: how much fits in?

The noise grows with the number of facts. At some point, the wrong value will be the nearest.
The program fills tables with random pairs from a list of 200 concepts, and asks for
everything:

```rust
// A list of 200 concepts. Some of them are properties, and some are values.
let concepts: Vec<Row<N>> = (0..200).map(|_| Row::random(random)).collect();
let mut wrong = 0;
let runs = 40;
for run in 0..runs {
    // One table: the properties `p` with the values `v`, in a single row.
    let index = |i: usize| (7 * run + i) % 100;
    let bound = |i| concepts[index(i)].bind(concepts[100 + index(i + 31)]);
    let table = Row::majority(&(0..pairs).map(bound).collect::<Vec<_>>());
    for i in 0..pairs {
        // Take the property out again. What is left resembles its value.
        let blurred = table.bind(concepts[index(i)]);
        let nearest = (0..200).min_by_key(|&k| blurred.distance(concepts[k]));
        wrong += usize::from(nearest != Some(100 + index(i + 31)));
    }
}
```

```text
pairs in the table   wrong answers with 1024 bits   with 4096 bits
                 5                          0.0%             0.0%
                15                          0.0%             0.0%
                31                          4.6%             0.0%
                61                         28.3%             0.0%
```

With 1024 bits, 15 pairs are no problem, and with 61 more than a quarter of the answers are
wrong. With 4096 bits, all of them are right again.

Is that good? Compare it with an ordinary table. There are 100 properties and 100 values, so a
pair needs 14 bits. For 61 pairs these are 854 bits, and no answer is ever wrong. **As a memory,
the long row is wasteful.** What it offers is something else. No bit is more important than
another, and so a few defective ones do no harm. Two whole tables can be compared by counting
the bits in which they differ. And the operations are so simple that one can build them directly
into cheap hardware. If you need none of this, use a table.

And what about the sign? Diederik Aerts, Marek Czachor and Bart De Moor proposed to use real
blades: the product for binding and an ordinary sum instead of the majority. Their paper is
called *On Geometric Algebra Representation of Binary Spatter Codes* (2006). It is an elegant
idea, since everything then has a meaning in the algebra. But think of what a computer has to
store. A sum of 61 different blades has 61 terms, each with its own row of bits. It is a list of
the pairs. The majority throws information away, and this is what makes the row short. Whether
the sign helps in any practical task is an open question.

## What the three have in common

In all three examples, the objects are rows of bits, and the product is an exclusive or. What
differs is the sign. For blades, it counts swaps. For strings, it counts Z's that pass an X. For
the long rows, there is none.

A sum of such objects can be anything, and it gets longer with every product. **Everything was
easy as long as there was a single row, or a single grade.** One string stays one string under
the gates of the cube. A vector stays a vector under a rotor. When this ends, with the gate T or
with grade 4, the effort explodes. It is the same reason for which geometric computations are
fast: a point, a line or a motion uses only a few grades of a large algebra. It is worth looking
for such closed islands, in any field.

## Common confusions

**"The four questions tell us the state."** They tell us the error. On the undamaged code, all
four answers are always the same, whatever the qubit contains.

**"Entanglement makes simulation impossible."** Each of the hundred qubits is entangled with the
others, and they fit into 4800 bytes. It gets hard with gates that do not map strings to
strings.

**"The $2n$ dimensions are directions of space."** They are places for electrons, two for each
atom. The chain itself has one dimension, and the algebra does not know it.

**"In 10,000 dimensions, nearly parallel rows are frequent."** It is the opposite. Two random
rows are nearly always almost perpendicular. This is what makes the memory work.

## Summary

- A Pauli string is two rows of bits. Its product is an exclusive or with a sign, and two
  strings either commute or anticommute.
- An error changes the answers of those strings that anticommute with it. Five qubits are enough
  to identify every error on one of them.
- States that are given by strings can be simulated quickly, as long as the gates map strings to
  strings. The gate T does not.
- The transformation of Jordan and Wigner translates $2n$ basis vectors into strings on $n$
  qubits. Free electrons then move by a rotor, and electrons that repel each other do not.
- Long random rows can be bound and combined. As a memory they are wasteful, but robust.

## Exercises

1. Which of the strings XXI, ZZI, IYY and YIY commute with each other? *Hint:* count the
   places with two different letters.

2. In the five-qubit code, what do XXXXX and ZZZZZ do? *Hint:* do they commute with the four
   strings, and with each other? Compare with X and Z for one qubit.

3. Write the gate S for `PauliString`. *Hint:* X becomes Y, and Y becomes $-X$. Test it with
   amplitudes, as the library does for H.

4. Let several electrons start on the chain. *Hint:* without repulsion, the probabilities for
   each atom add up. Compare with `by_amplitudes`, beginning with several ones in the row.

5. Let the electrons of the chain appear and disappear in pairs. *Hint:* use other angles in
   the two planes for a pair of neighbors. Is the sum of all probabilities still 1? What does
   the vector mean now?

6. Flip a part of the bits in a table with 15 pairs. How many can you flip before the recall
   fails? *Hint:* begin with 10% of 4096 bits.

7. For a table with $K$ pairs, by how much is the right value nearer than a random row?
   *Hint:* the majority is decided by a single row only if the others are split evenly. How
   likely is this for $K = 3$, and for $K = 61$? Then explain why twice the pairs need twice
   the bits.
