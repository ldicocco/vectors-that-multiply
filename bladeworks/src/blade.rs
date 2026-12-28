//! Basis blades as bit patterns (Volume 1, Chapter 10).

use std::fmt;

// ANCHOR: blade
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
// ANCHOR_END: blade

// ANCHOR: product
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
// ANCHOR_END: product

impl fmt::Binary for Blade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: slow_check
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
    // ANCHOR_END: slow_check

    #[test]
    fn reversing_counts_pairs() {
        for blade in (0..64).map(Blade::from_bits) {
            let k = blade.grade();
            let pairs = k * k.saturating_sub(1) / 2;
            assert_eq!(blade.reverse_sign(), if pairs % 2 == 0 { 1 } else { -1 });
        }
    }

    #[test]
    #[should_panic(expected = "at most 32 factors")]
    fn there_is_no_vector_for_every_index() {
        Blade::vector(32);
    }
}
