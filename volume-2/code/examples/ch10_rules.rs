// harness: run
//! The rules for derivatives by multivectors, tested with dual numbers.
//!
//! Run with: `cargo run --example ch10_rules`

use bladeworks::algebra::{G2, G3, Sta, blades};
use bladeworks::calculus::{constant, multivector_derivative};
use bladeworks::random::Random;
use bladeworks::subspace::Nondegenerate;
use bladeworks::{Approx, Dual, Multivector};

// ANCHOR: random
/// A multivector with random components of all grades.
fn element<A: Nondegenerate>(random: &mut Random) -> Multivector<A> {
    let all = blades::<A>().into_iter();
    all.map(|blade| (blade, random.between(-1.0, 1.0)))
        .collect()
}
// ANCHOR_END: random

// ANCHOR: rules
/// The largest deviation of each rule from the derivative by dual numbers.
fn check<A: Nondegenerate>() -> [f64; 4] {
    let mut random = Random::new(10);
    let [x, a, b] = std::array::from_fn(|_| element::<A>(&mut random));
    let (da, db) = (constant(a), constant(b));
    let one = multivector_derivative(|x| (x * da).scalar(), x);
    let two = multivector_derivative(|x| (x.reverse() * da).scalar(), x);
    let three = multivector_derivative(|x| (x * x.reverse()).scalar(), x);
    let four = multivector_derivative(|x| (x * da * x.reverse() * db).scalar(), x);
    let back = x.reverse();
    [
        one.deviation(&a),
        two.deviation(&a.reverse()),
        three.deviation(&(back * 2.0)),
        four.deviation(&(a * back * b + a.reverse() * back * b.reverse())),
    ]
}
// ANCHOR_END: rules

// ANCHOR: top
/// The kinetic energy of a body with the moments 1, 2 and 3, for a rotor `r` and its
/// rate of change.
fn kinetic(r: Multivector<G3, Dual>, change: Multivector<G3, Dual>) -> Dual {
    let rate = r.reverse() * change * Dual::from(-2.0);
    (rate * momentum(rate)).scalar() * Dual::from(-0.5)
}

/// The angular momentum: every plane has its own factor.
fn momentum<T: bladeworks::Real>(rate: Multivector<G3, T>) -> Multivector<G3, T> {
    rate.map(|blade, x| match blade.bits() {
        0b110 => x,
        0b101 => x * T::from(2.0),
        0b011 => x * T::from(3.0),
        _ => T::ZERO,
    })
}
// ANCHOR_END: top

fn main() {
    // ANCHOR: report
    println!("rule              G2     G3     Sta");
    let names = ["<X A>", "<X~ A>", "<X X~>", "<X A X~ B>"];
    let [g2, g3, sta] = [check::<G2>(), check::<G3>(), check::<Sta>()];
    for (i, name) in names.into_iter().enumerate() {
        let [a, b, c] =
            [g2[i], g3[i], sta[i]].map(|x| if x < 1e-12 { "ok" } else { "wrong" });
        println!("{name:<16}  {a:<5}  {b:<5}  {c}");
    }
    // ANCHOR_END: report

    // ANCHOR: momentum
    let mut random = Random::new(11);
    // The formulas hold for a rotor. A bivector as its rate keeps the length constant.
    let turn = element::<G3>(&mut random).grade(2);
    let r =
        (Multivector::from(1.0) + turn) * (1.0 + turn.norm_squared()).sqrt().recip();
    let rate = element::<G3>(&mut random).grade(2);
    let change = r * rate * -0.5;

    let by_change = multivector_derivative(|c| kinetic(constant(r), c), change).even();
    let by_rotor = multivector_derivative(|r| kinetic(r, constant(change)), r).even();
    let m = momentum(rate);
    println!("\n2 M R~  = {:.4}", m * r.reverse() * 2.0);
    println!("by dR/dt: {by_change:.4}");
    println!("-2 M (dR/dt)~ = {:.4}", m * change.reverse() * -2.0);
    println!("by R:           {by_rotor:.4}");
    // ANCHOR_END: momentum
}
