//! A number that counts what is done with it, as in Volume 1, Chapter 22.

use std::cell::Cell;
use std::fmt;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

use bladeworks::Scalar;

thread_local! {
    static MULTIPLICATIONS: Cell<u64> = const { Cell::new(0) };
    static ADDITIONS: Cell<u64> = const { Cell::new(0) };
}

/// A number that counts how often it is multiplied and added.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Counted(pub f64);

/// How often numbers were multiplied and added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    pub multiplications: u64,
    pub additions: u64,
}

/// Counts the operations with [`Counted`] numbers in `work`.
pub fn count<R>(work: impl FnOnce() -> R) -> (R, Count) {
    MULTIPLICATIONS.set(0);
    ADDITIONS.set(0);
    let result = work();
    let count = Count {
        multiplications: MULTIPLICATIONS.get(),
        additions: ADDITIONS.get(),
    };
    (result, count)
}

impl Mul for Counted {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        MULTIPLICATIONS.set(MULTIPLICATIONS.get() + 1);
        Self(self.0 * rhs.0)
    }
}

impl Add for Counted {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        ADDITIONS.set(ADDITIONS.get() + 1);
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for Counted {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Neg for Counted {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Sub for Counted {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl fmt::Display for Counted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Scalar for Counted {
    const ZERO: Self = Self(0.0);
    const ONE: Self = Self(1.0);
}
