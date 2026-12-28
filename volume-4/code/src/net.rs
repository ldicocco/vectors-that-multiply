//! Small neural networks for Chapter 13: some know about rotations, and one does not.

use std::iter;

use bladeworks::Multivector;
use bladeworks::algebra::G3;
use bladeworks::blade::Blade;
use bladeworks::random::Random;
use bladeworks::scalar::Real;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use bladeworks::tape::{Tape, Tracked};

type M<T> = Multivector<G3, T>;

/// One measurement: the air blows at a turning ball, and pushes it.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub wind: Vector3,
    pub spin: Bivector3,
    pub force: Vector3,
}

impl Sample {
    /// The same measurement in a laboratory that has been turned.
    pub fn turned(self, rotor: Rotor3) -> Self {
        Self {
            wind: rotor.rotate(self.wind),
            spin: rotor.rotate_plane(self.spin),
            force: rotor.rotate(self.force),
        }
    }
}

/// A function from wind and spin to a force, with many weights that can be chosen.
pub trait Network {
    /// The coordinates of the force. The function takes as many weights as it needs.
    fn force<T: Real>(
        &self,
        weights: &mut impl Iterator<Item = T>,
        wind: Vector3,
        spin: Bivector3,
    ) -> [T; 3];
}

/// A step from -1 to 1 without corners. Unlike `tanh`, it is the same on every
/// computer.
pub fn squash<T: Real>(x: T) -> T {
    x / (T::ONE + x * x).sqrt()
}

fn next<T: Real>(weights: &mut impl Iterator<Item = T>) -> T {
    weights.next().unwrap_or(T::ZERO)
}

// ANCHOR: layers
/// Sums of all inputs, with one weight for each grade of each input.
pub fn linear<T: Real>(
    weights: &mut impl Iterator<Item = T>,
    inputs: &[M<T>],
    outputs: usize,
) -> Vec<M<T>> {
    let mut sum = || {
        let weighted = inputs.iter().map(|&input| {
            let by_grade: [T; 4] = std::array::from_fn(|_| next(weights));
            input.map(|blade, x| x * by_grade[blade.grade() as usize])
        });
        weighted.sum()
    };
    (0..outputs).map(|_| sum()).collect()
}

/// Scales a multivector by a function of its scalar part, which no rotation changes.
pub fn gate<T: Real>(x: M<T>, bias: T) -> M<T> {
    x * squash(x.scalar() + bias)
}
// ANCHOR_END: layers

// ANCHOR: equivariant
/// A network of multivectors, with a certain number of them in each of two layers.
pub struct Geometric {
    pub width: usize,
}

impl Network for Geometric {
    fn force<T: Real>(
        &self,
        weights: &mut impl Iterator<Item = T>,
        wind: Vector3,
        spin: Bivector3,
    ) -> [T; 3] {
        let numbers = |x: Multivector<G3>| -> M<T> {
            x.terms().map(|(blade, x)| (blade, T::from(x))).collect()
        };
        let mut known = vec![numbers(wind.into()), numbers(spin.into()), T::ONE.into()];
        for _ in 0..2 {
            let left = linear(weights, &known, self.width);
            let right = linear(weights, &known, self.width);
            let products = left.into_iter().zip(right).map(|(a, b)| a * b);
            let new: Vec<_> = products.map(|x| gate(x, next(weights))).collect();
            known.extend(new);
        }
        let force = linear(weights, &known, 1);
        [0, 1, 2].map(|i| force[0][Blade::vector(i)])
    }
}
// ANCHOR_END: equivariant

// ANCHOR: plain
/// Two hidden layers of ordinary numbers, and a last one.
fn ordinary<T: Real>(
    weights: &mut impl Iterator<Item = T>,
    numbers: &[f64],
    width: usize,
) -> [T; 3] {
    let mut layer = |inputs: &[T], outputs: usize| -> Vec<T> {
        let mut sum = || {
            let bias = next(weights);
            inputs.iter().fold(bias, |sum, &x| sum + x * next(weights))
        };
        (0..outputs).map(|_| sum()).collect()
    };
    let mut values: Vec<T> = numbers.iter().map(|&x| T::from(x)).collect();
    for _ in 0..2 {
        values = layer(&values, width).into_iter().map(squash).collect();
    }
    let last = layer(&values, 3);
    [last[0], last[1], last[2]]
}

/// An ordinary network. Its input are the six coordinates of wind and spin.
pub struct Plain {
    pub width: usize,
}

impl Network for Plain {
    fn force<T: Real>(
        &self,
        weights: &mut impl Iterator<Item = T>,
        wind: Vector3,
        spin: Bivector3,
    ) -> [T; 3] {
        let numbers = [wind.x, wind.y, wind.z, spin.yz, spin.zx, spin.xy];
        ordinary(weights, &numbers, self.width)
    }
}
// ANCHOR_END: plain

// ANCHOR: invariant
/// An ordinary network that only sees numbers that no rotation changes. It decides how
/// much of three vectors is in the force.
pub struct Invariant {
    pub width: usize,
}

impl Network for Invariant {
    fn force<T: Real>(
        &self,
        weights: &mut impl Iterator<Item = T>,
        wind: Vector3,
        spin: Bivector3,
    ) -> [T; 3] {
        let along = spin.wedge(wind).xyz;
        let numbers = [wind.length_squared(), spin.area_squared(), along];
        let [a, b, c] = ordinary(weights, &numbers, self.width);
        let directions = [wind, wind.contract(spin), spin.dual() * along];
        let [p, q, r] = directions.map(|v| <[f64; 3]>::from(v).map(T::from));
        std::array::from_fn(|i| a * p[i] + b * q[i] + c * r[i])
    }
}
// ANCHOR_END: invariant

/// How many weights a network takes.
pub fn count(network: &impl Network) -> usize {
    let mut count = 0;
    let mut weights = iter::repeat_with(|| {
        count += 1;
        1.0
    });
    network.force(&mut weights, Vector3::E1, Bivector3::E12);
    count
}

/// How many operations a network needs for one force, if no coordinate of the wind and
/// of the spin is zero.
pub fn operations(network: &impl Network) -> usize {
    let tape = Tape::default();
    let mut weights = iter::repeat_with(|| tape.variable(1.0));
    let (wind, spin) = (Vector3::new(1.0, 2.0, 3.0), Bivector3::new(0.7, 0.2, 0.4));
    network.force(&mut weights, wind, spin);
    tape.len() - count(network)
}

/// The force that a network predicts.
pub fn predict(network: &impl Network, weights: &[f64], sample: &Sample) -> Vector3 {
    let weights = &mut weights.iter().copied();
    network.force(weights, sample.wind, sample.spin).into()
}

/// The typical error, as a part of the typical force.
pub fn error(network: &impl Network, weights: &[f64], samples: &[Sample]) -> f64 {
    let rest = |s: &Sample| (predict(network, weights, s) - s.force).length_squared();
    let errors: f64 = samples.iter().map(rest).sum();
    let forces: f64 = samples.iter().map(|s| s.force.length_squared()).sum();
    (errors / forces).sqrt()
}

// ANCHOR: train
/// Improves random weights in many small steps downhill.
///
/// If `turning` is set, the network never sees the same sample twice: before every
/// step, each of them is turned by a random rotation.
pub fn train(
    network: &impl Network,
    samples: &[Sample],
    turning: bool,
    steps: u32,
    random: &mut Random,
) -> Vec<f64> {
    let count = count(network);
    let mut weights: Vec<f64> = (0..count).map(|_| 0.4 * random.normal()).collect();
    // The method *Adam*: every weight has its own rate, from the size of its recent
    // slopes.
    let (mut mean, mut square) = (vec![0.0; count], vec![0.0; count]);
    let (mut old_mean, mut old_square) = (1.0, 1.0);
    for step in 0..steps {
        let mut slopes = vec![0.0; count];
        for sample in samples {
            let sample = if turning {
                sample.turned(any_rotor(random))
            } else {
                *sample
            };
            let tape = Tape::default();
            let tracked: Vec<_> = weights.iter().map(|&w| tape.variable(w)).collect();
            let inputs = &mut tracked.iter().copied();
            let force = network.force(inputs, sample.wind, sample.spin);
            let exact: [f64; 3] = sample.force.into();
            let error =
                force
                    .iter()
                    .zip(exact)
                    .fold(Tracked::from(0.0), |sum, (&f, e)| {
                        let rest = f - Tracked::from(e);
                        sum + rest * rest
                    });
            let found = error.slopes();
            for (slope, &weight) in slopes.iter_mut().zip(&tracked) {
                *slope += found.of(weight) / samples.len() as f64;
            }
        }
        old_mean *= 0.9;
        old_square *= 0.999;
        // Large steps at the beginning, and small ones at the end.
        let rate = 0.02 * (1.0 - f64::from(step) / f64::from(steps));
        for (i, slope) in slopes.into_iter().enumerate() {
            mean[i] = 0.9 * mean[i] + 0.1 * slope;
            square[i] = 0.999 * square[i] + 0.001 * slope * slope;
            let size = (square[i] / (1.0 - old_square)).sqrt() + 1e-9;
            weights[i] -= rate * mean[i] / (1.0 - old_mean) / size;
        }
    }
    weights
}
// ANCHOR_END: train

/// A rotation of any kind, all of them with the same probability.
pub fn any_rotor(random: &mut Random) -> Rotor3 {
    let mut four = [0.0; 4].map(|_| random.normal());
    if four == [0.0; 4] {
        four[0] = 1.0;
    }
    Rotor3::from_quaternion(four).unwrap_or(Rotor3::IDENTITY)
}
