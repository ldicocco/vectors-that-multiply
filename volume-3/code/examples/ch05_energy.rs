// harness: run
//! Where the energy flows: in a cable, and in a capacitor that is being charged.
//!
//! Run with: `cargo run --example ch05_energy`

use bladeworks::fields::{Field, energy};
use bladeworks::space::Vector3;
use std::f64::consts::{PI, TAU};

// ANCHOR: cable
/// The field between the rod and the tube of a round cable.
struct Cable {
    rod: f64,
    tube: f64,
    voltage: f64,
    current: f64,
}

impl Cable {
    fn field(&self, at: Vector3) -> Field {
        // The part of the place across the cable, and its size.
        let across = Vector3::new(at.x, at.y, 0.0);
        let r2 = across.length_squared();
        let electric = across * (self.voltage / (self.tube / self.rod).ln() / r2);
        let magnetic = Vector3::E3.wedge(across) * (self.current / TAU / r2);
        Field::from(electric) + magnetic.into()
    }

    /// The power that flows along the cable between two distances from the axis.
    fn power(&self, from: f64, to: f64) -> f64 {
        let parts = 1000;
        let dr = (to - from) / f64::from(parts);
        (0..parts)
            .map(|i| from + (f64::from(i) + 0.5) * dr)
            .map(|r| {
                let (_, flow) = energy(self.field(Vector3::E1 * r));
                flow.dot(Vector3::E3) * TAU * r * dr
            })
            .sum()
    }
}
// ANCHOR_END: cable

// ANCHOR: capacitor
/// The field between two round plates, `t` seconds after the charging began.
///
/// The electric field grows evenly. The magnetic area is spanned by `e3`, the direction
/// of the change, and the line of sight from the axis.
fn between_plates(growth: f64, t: f64, at: Vector3) -> Field {
    let electric = Vector3::E3 * (growth * t);
    let magnetic = Vector3::E3.wedge(at) * (growth / 2.0);
    Field::from(electric) + magnetic.into()
}
// ANCHOR_END: capacitor

fn main() {
    // ANCHOR: report_cable
    let cable = Cable {
        rod: 0.5,
        tube: 1.75,
        voltage: 12.0,
        current: 2.0,
    };
    println!("distance from the axis   power in this ring");
    let borders = [0.5, 0.75, 1.0, 1.25, 1.5, 1.75];
    for pair in borders.windows(2) {
        let power = cable.power(pair[0], pair[1]);
        println!("    {:.2} to {:.2} mm      {power:8.2} W", pair[0], pair[1]);
    }
    println!("    all together      {:8.2} W", cable.power(0.5, 1.75));
    // ANCHOR_END: report_cable

    // ANCHOR: report_capacitor
    let (radius, distance, growth) = (2.0, 0.1, 3.0);
    let volume = PI * radius * radius * distance;
    let edge = Vector3::E1 * radius;
    println!("\ntime   energy inside   grows by   flows in at the edge");
    for t in [0.0, 1.0, 2.0, 3.0] {
        let inside = |t| {
            // The electric part only: the magnetic part does not change.
            let electric = between_plates(growth, t, Vector3::default());
            energy(electric).0 * volume
        };
        let grows = (inside(t + 0.001) - inside(t - 0.001)) / 0.002;
        let (_, flow) = energy(between_plates(growth, t, edge));
        let wall = TAU * radius * distance;
        let flows_in = -flow.dot(Vector3::E1) * wall + 0.0;
        println!("{t:4}   {:13.3}   {grows:8.3}   {flows_in:20.3}", inside(t));
    }
    // ANCHOR_END: report_capacitor
}
