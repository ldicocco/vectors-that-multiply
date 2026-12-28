// harness: run
//! A table of facts in one long row of bits.
//!
//! Run with: `cargo run --example ch15_spatter`

use std::array;

use bladeworks::random::Random;

// ANCHOR: row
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
// ANCHOR_END: row

/// How many of all questions get a wrong answer, for rows of `64 N` bits?
fn failures<const N: usize>(random: &mut Random, pairs: usize) -> f64 {
    // ANCHOR: recall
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
    // ANCHOR_END: recall
    100.0 * wrong as f64 / (runs * pairs) as f64
}

fn main() {
    let mut random = Random::new(16);
    // ANCHOR: instrument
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
    // ANCHOR_END: instrument
    println!("\npairs in the table   wrong answers with 1024 bits   with 4096 bits");
    for pairs in [5, 15, 31, 61] {
        let short = failures::<16>(&mut random, pairs);
        let long = failures::<64>(&mut random, pairs);
        println!("{pairs:18} {short:28.1}% {long:15.1}%");
    }
}
