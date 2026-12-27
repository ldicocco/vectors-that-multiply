// harness: run
//! An alternating-current circuit: resistance and phase shift in one number.
//!
//! Run with: `cargo run --example ch05_resonance`

use std::f64::consts::TAU;

use bladeworks::plane::Even2;

// ANCHOR: impedance
/// A resistor, a coil and a capacitor in series.
struct Circuit {
    /// Ohms.
    resistance: f64,
    /// Henries.
    inductance: f64,
    /// Farads.
    capacitance: f64,
}

impl Circuit {
    /// Voltage divided by current, at a frequency in hertz.
    fn impedance(&self, frequency: f64) -> Even2 {
        let omega = TAU * frequency;
        Even2::new(
            self.resistance,
            omega * self.inductance - 1.0 / (omega * self.capacitance),
        )
    }
}
// ANCHOR_END: impedance

fn main() {
    // ANCHOR: sweep
    let circuit = Circuit {
        resistance: 50.0,
        inductance: 0.1,
        capacitance: 1e-6,
    };
    let voltage = Even2::from(10.0);

    println!("frequency   current   phase");
    for frequency in [100.0, 300.0, 450.0, 503.3, 560.0, 800.0, 2000.0] {
        let impedance = circuit.impedance(frequency);
        let current = voltage * impedance.inverse().expect("R is not zero");
        println!(
            "{frequency:6.1} Hz   {:5.1} mA   {:+5.1}°",
            1000.0 * current.length(),
            current.angle().to_degrees()
        );
    }
    // ANCHOR_END: sweep
}
