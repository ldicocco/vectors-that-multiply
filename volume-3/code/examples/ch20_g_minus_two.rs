// harness: run
//! The spin of an electron runs ahead of its velocity, by a little more than a
//! thousandth.
//!
//! Run with: `cargo run --example ch20_g_minus_two`

use bladeworks::Versor;
use bladeworks::algebra::Sta;
use bladeworks::fields::join;
use bladeworks::random::Random;
use bladeworks::space::Vector3;
use bladeworks::spacetime::{Spacetime, field_parts, time_and_place};
use std::f64::consts::{PI, TAU};

// ANCHOR: electron
/// One rotor for everything: it takes `γ0` to the velocity and `e3` to the spin.
#[derive(Clone, Copy)]
struct Electron {
    frame: Versor<Sta>,
    /// The number `(g - 2) / 2`.
    anomaly: f64,
}

impl Electron {
    /// A step in a uniform field: half a turn with the field, as in Chapter 12, then
    /// the additional turn that leaves the velocity alone, and the other half.
    fn step(self, field: Spacetime, time: f64) -> Self {
        let half = Versor::exp(field * (-time / 2.0));
        let middle = half * self.frame;
        let [_, magnetic] = field_parts(field, middle.velocity());
        let more = Versor::exp(magnetic * (-time * self.anomaly));
        Self {
            frame: half * more * middle,
            ..self
        }
    }
}
// ANCHOR_END: electron

/// The angle of a vector in the plane `e12`, clockwise, as the charge circles.
fn angle(v: Vector3) -> f64 {
    -v.y.atan2(v.x)
}

// ANCHOR: beat
/// Two frequencies in units of the free circle: that of the velocity, and that of the
/// angle between the spin and the velocity.
fn frequencies(speed: f64, anomaly: f64, turns: u32) -> Option<[f64; 2]> {
    let field = Spacetime::from(join(Vector3::default(), Vector3::E3));
    let gamma = 1.0 / (1.0 - speed * speed).sqrt();
    let start = Versor::boost(Vector3::E1 * speed.atanh());
    let mut electron = Electron {
        frame: start,
        anomaly,
    };
    let (steps, mut angles, mut before) = (20, [0.0; 2], [0.0; 2]);
    for _ in 0..turns * steps {
        electron = electron.step(field, TAU / f64::from(steps));
        let velocity = time_and_place(electron.frame.velocity()).1;
        // The spin in the rest frame of the electron.
        let (_, turn) = electron.frame.boost_and_turn()?;
        let velocity = angle(velocity);
        let now = [velocity, angle(turn.rotate(Vector3::E1)) - velocity];
        for ((sum, before), now) in angles.iter_mut().zip(&mut before).zip(now) {
            // Count the full turns, too.
            *sum += (now - *before + PI).rem_euclid(TAU) - PI;
            *before = now;
        }
    }
    let time = gamma * TAU * f64::from(turns);
    Some(angles.map(|sum| sum / time))
}
// ANCHOR_END: beat

fn main() -> Result<(), &'static str> {
    let lost = "the electron has no rest frame";
    // ANCHOR: table
    println!("particle        speed    circle         beat   beat / (circle × γ)");
    for (name, anomaly, speed) in [
        ("electron", 0.001_159_652, 0.01),
        ("fast electron", 0.001_159_652, 0.5),
        ("proton", 1.792_847, 0.01),
    ] {
        let [circle, beat] = frequencies(speed, anomaly, 1000).ok_or(lost)?;
        let gamma = 1.0 / (1.0 - speed * speed).sqrt();
        let ratio = beat / (circle * gamma);
        println!("{name:14} {speed:6}  {circle:.6}  {beat:.9}   {ratio:19.9}");
    }
    // ANCHOR_END: table

    // ANCHOR: noise
    // Every frequency is measured with an error of about one part in a million.
    let anomaly = 0.001_159_652;
    let mut random = Random::new(2023);
    let mut errors = [0.0; 2];
    for _ in 0..10_000 {
        let mut measure = |x: f64| x * (1.0 + 1e-6 * random.between(-1.0, 1.0));
        let (circle, spin, beat) =
            (measure(1.0), measure(1.0 + anomaly), measure(anomaly));
        // Two ways to calculate `g / 2`.
        for (sum, g) in errors.iter_mut().zip([spin / circle, 1.0 + beat / circle]) {
            *sum += (g - 1.0 - anomaly).powi(2) / 10_000.0;
        }
    }
    let [direct, by_beat] = errors.map(f64::sqrt);
    println!("\nerror of g/2 from the spin and the circle: {direct:.1e}");
    println!("error of g/2 from the beat and the circle: {by_beat:.1e}");
    // ANCHOR_END: noise

    // ANCHOR: theory
    // The contributions of quantum electrodynamics, in powers of the constant `α`.
    let alpha = 1.0 / 137.035_999_206;
    let terms = [0.5, -0.328_478_965_579, 1.181_241_456_587, -1.912_245_765];
    let mut sum = 0.0;
    println!("\npower of α   (g-2)/2");
    for (power, factor) in (1..).zip(terms) {
        sum += factor * f64::powi(alpha / PI, power);
        println!("{power:10}   {sum:.11}");
    }
    println!("measured     {:.11}", 0.001_159_652_180_59);
    // ANCHOR_END: theory
    Ok(())
}
