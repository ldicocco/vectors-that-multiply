// harness: run
//! A free body turning about its middle axis flips over, again and again.
//!
//! Run with: `cargo run --example ch11_tennis_racket`

use bladeworks::mechanics::{Inertia, RigidBody};
use bladeworks::space::{Bivector3, Rotor3, Vector3};

fn main() {
    // ANCHOR: racket
    let inertia = Inertia {
        yz: 1.0,
        zx: 2.0,
        xy: 3.0,
    };
    // Turning in the plane e31, the middle one, with a slight wobble.
    let mut body = RigidBody {
        inertia,
        attitude: Rotor3::IDENTITY,
        momentum: inertia.momentum(Bivector3::new(0.001, 1.0, 0.0)),
    };
    let (energy, momentum) = (body.energy(), body.space_momentum());

    println!("time   rate in the body              axis seen from space");
    let steps_per_row = 400;
    for row in 0..=9 {
        // Two decimals, and no minus sign in front of a zero.
        let Bivector3 { yz, zx, xy } = body.rate();
        let [yz, zx, xy] = [yz, zx, xy].map(|x| (x * 100.0).round() / 100.0 + 0.0);
        let axis = body.attitude.rotate(Vector3::E2);
        println!("{:3}    {yz:5.2} {zx:5.2} {xy:5.2}    {axis:.2}", 4 * row);
        body = (0..steps_per_row).fold(body, |body, _| body.free_step(0.01));
    }
    // ANCHOR_END: racket

    // ANCHOR: conserved
    let drift = (body.space_momentum() - momentum).area();
    println!("momentum changed by less than 1e-10: {}", drift < 1e-10);
    println!("energy changed by less than 1e-4:    {}", {
        (body.energy() - energy).abs() < 1e-4
    });
    // ANCHOR_END: conserved
}
