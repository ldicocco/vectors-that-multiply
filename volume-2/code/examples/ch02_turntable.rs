// harness: run
//! A puck slides straight across a turning table, and somebody on the table watches it.
//!
//! Run with: `cargo run --example ch02_turntable`

use bladeworks::mechanics::{Motion, rk4_step};
use bladeworks::space::{Bivector3, Rotor3, Vector3};

// ANCHOR: forces
/// The acceleration that is observed in a turning frame when no force acts.
///
/// `rate` is the rate of turning in the frame's own directions; it is constant here.
fn apparent(puck: Motion<Vector3>, rate: Bivector3) -> Vector3 {
    let coriolis = puck.velocity.contract(rate) * -2.0;
    let centrifugal = -puck.position.contract(rate).contract(rate);
    coriolis + centrifugal
}
// ANCHOR_END: forces

fn main() {
    // ANCHOR: compare
    // The table makes a quarter turn per second. The puck crosses it in four.
    let rate = Bivector3::E12 * std::f64::consts::FRAC_PI_2;
    let table = |t: f64| Rotor3::exp(rate * t);
    let start = Vector3::new(-2.0, 0.5, 0.0);
    let velocity = Vector3::new(1.0, 0.0, 0.0);

    // Seen from the table, the puck has an additional velocity at the start.
    let seen = Motion {
        position: start,
        velocity: velocity - start.contract(rate),
    };
    let dt = 0.001;
    let change = |puck: Motion<Vector3>| Motion {
        position: puck.velocity,
        velocity: apparent(puck, rate),
    };

    println!("time   seen from the table              straight line, turned back");
    let mut puck = seen;
    for step in 0..=4000_u32 {
        if step % 500 == 0 {
            let t = f64::from(step) * dt;
            let line = table(t).inverse().rotate(start + velocity * t);
            // Rounding first, and adding 0.0, avoids a minus sign in front of a zero.
            let round = |x: f64| (x * 1000.0).round() / 1000.0 + 0.0;
            let show =
                |x: Vector3| format!("{:6.3} e1 {:+6.3} e2", round(x.x), round(x.y));
            println!("{t:.1}    {}          {}", show(puck.position), show(line));
        }
        puck = rk4_step(puck, dt, change);
    }
    // ANCHOR_END: compare
}
