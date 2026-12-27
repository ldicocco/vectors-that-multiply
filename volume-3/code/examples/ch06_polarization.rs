// harness: run
//! Polarized light: two circles, a wave plate, and glasses for the cinema.
//!
//! Run with: `cargo run --example ch06_polarization`

use bladeworks::plane::{Bivector2, Even2, Rotor2, Vector2};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

// ANCHOR: light
/// Light of one color, seen by the eye that it hits.
///
/// The electric field is the sum of two arrows that turn in opposite directions. In the
/// plane of the wave, `e1 E = a e^(Iωt) + b e^(-Iωt)`.
#[derive(Clone, Copy)]
struct Light {
    a: Even2,
    b: Even2,
}

impl Light {
    /// Light that swings along a line, at an angle to the horizontal.
    fn linear(angle: f64) -> Self {
        let half = Even2::from(Rotor2::new(-2.0 * angle)) * 0.5;
        Self { a: half, b: half }
    }

    /// The electric field at a moment, given by the angle `ωt`.
    fn field(self, phase: f64) -> Vector2 {
        let turn = turn(phase);
        Vector2::E1 * (self.a * turn + self.b * turn.reverse())
    }

    /// The energy, averaged over one swing.
    fn intensity(self) -> f64 {
        self.a.length_squared() + self.b.length_squared()
    }
}

/// The complex number `e^(Iφ)`.
fn turn(angle: f64) -> Even2 {
    Even2::from(angle.cos()) + Bivector2 { xy: angle.sin() }.into()
}
// ANCHOR_END: light

// ANCHOR: devices
impl Light {
    /// The same light, seen by an eye that is tilted.
    fn tilted(self, angle: f64) -> Self {
        let back = turn(-angle);
        Self {
            a: self.a * back,
            b: self.b * back,
        }
    }

    /// The light behind a crystal that delays the vertical swing by the angle `delay`,
    /// and lets the fraction `vertical` of it pass.
    fn through(self, vertical: f64, delay: f64) -> Self {
        // The horizontal and the vertical part of both circles.
        let (a, b) = (self.a, self.b);
        let along = [(a + b.reverse()) * 0.5, (b + a.reverse()) * 0.5];
        let across = [(a + -b.reverse()) * 0.5, (b + -a.reverse()) * 0.5];
        Self {
            a: along[0] + across[0] * turn(-delay) * vertical,
            b: along[1] + across[1] * turn(delay) * vertical,
        }
    }

    /// A filter that lets only the horizontal swing pass.
    fn polarizer(self) -> Self {
        self.through(0.0, 0.0)
    }
}
// ANCHOR_END: devices

fn main() {
    // ANCHOR: plate
    println!("light at 45° behind a crystal: longest and shortest arrow, direction");
    for degrees in [0.0_f64, 45.0, 90.0, 180.0, 270.0] {
        let light = Light::linear(FRAC_PI_4).through(1.0, degrees.to_radians());
        let moments = (0..360).map(|i| light.field(TAU * f64::from(i) / 360.0));
        let lengths = moments.map(Vector2::length);
        let (short, long) = lengths.fold((f64::MAX, 0.0), |(short, long), x| {
            (f64::min(short, x), f64::max(long, x))
        });
        let area = light.field(0.0).wedge(light.field(0.1)).xy;
        let sense = match area {
            x if x > 1e-9 => "counterclockwise",
            x if x < -1e-9 => "clockwise",
            _ => "a line",
        };
        println!("  delay {degrees:3}°   {long:.3}  {short:.3}   {sense}");
    }
    // ANCHOR_END: plate

    // ANCHOR: cinema
    println!("\nthe wrong picture in 3D glasses, in percent");
    println!("head tilted     linear filters     circular filters");
    for degrees in [0.0_f64, 5.0, 10.0, 20.0, 45.0] {
        let tilt = degrees.to_radians();
        // The left eye must not see light that is meant for the right one.
        let vertical = Light::linear(FRAC_PI_2);
        let linear = vertical.tilted(tilt).polarizer();
        let circular = Light::linear(FRAC_PI_4).through(1.0, FRAC_PI_2);
        // A crystal turns circular light into linear light, and a filter blocks it.
        let seen = circular.tilted(tilt).through(1.0, FRAC_PI_2);
        let seen = seen.tilted(FRAC_PI_4).polarizer();
        let percent = |x: Light, whole: Light| {
            (100.0 * x.intensity() / whole.intensity() * 1e6).round() / 1e6
        };
        println!(
            "{degrees:9}°   {:13.1}   {:18.1}",
            percent(linear, vertical),
            percent(seen, circular)
        );
    }
    // ANCHOR_END: cinema
}
