//! A small seeded generator for tests and examples (Volume 1, Chapter 2).

use crate::plane::Vector2;
use crate::space::Vector3;

// ANCHOR: random
/// The SplitMix64 generator: tiny, fast, and the same sequence for the same seed.
#[derive(Clone, Debug)]
pub struct Random {
    state: u64,
}

impl Random {
    /// A generator that always produces the same sequence for the same `seed`.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number between `low` (included) and `high` (excluded).
    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        // The upper 53 bits fill the significand of an `f64` exactly.
        let unit = (self.next_u64() >> 11) as f64 / (1_u64 << 53) as f64;
        low + (high - low) * unit
    }
    // ANCHOR_END: random

    /// A whole number from `-9` to `9`, for tests in exact arithmetic.
    pub fn digit(&mut self) -> i64 {
        // The remainder is below 19, so the cast cannot lose anything.
        (self.next_u64() % 19) as i64 - 9
    }

    /// A measuring error: normally distributed, with mean 0 and standard deviation 1.
    pub fn normal(&mut self) -> f64 {
        // The sum of twelve numbers comes close enough, and is the same on every
        // computer.
        (0..12).map(|_| self.between(-0.5, 0.5)).sum()
    }

    /// Three independent measuring errors, one for each axis.
    pub fn normal3(&mut self) -> Vector3 {
        Vector3::new(self.normal(), self.normal(), self.normal())
    }

    /// A vector of the plane with components between -10 and 10.
    pub fn vector2(&mut self) -> Vector2 {
        Vector2::new(self.between(-10.0, 10.0), self.between(-10.0, 10.0))
    }

    /// A vector of space with components between -10 and 10.
    pub fn vector3(&mut self) -> Vector3 {
        Vector3::new(
            self.between(-10.0, 10.0),
            self.between(-10.0, 10.0),
            self.between(-10.0, 10.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_in_range_and_repeat_with_the_seed() {
        let (mut a, mut b) = (Random::new(7), Random::new(7));
        for _ in 0..1000 {
            let x = a.between(-2.0, 3.0);
            assert!((-2.0..3.0).contains(&x));
            assert_eq!(x, b.between(-2.0, 3.0));
            assert!((-9..=9).contains(&a.digit()));
            b.digit();
        }
    }

    #[test]
    fn errors_have_mean_zero_and_deviation_one() {
        let mut random = Random::new(8);
        let errors: Vec<f64> = (0..100_000).map(|_| random.normal()).collect();
        let mean = |power| {
            errors.iter().map(|e| e.powi(power)).sum::<f64>() / errors.len() as f64
        };
        assert!(mean(1).abs() < 0.01 && (mean(2) - 1.0).abs() < 0.02);
    }
}
