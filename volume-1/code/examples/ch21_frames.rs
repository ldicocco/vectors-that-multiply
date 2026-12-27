// harness: run
//! A handrail along a spiral staircase, and two ways to carry a frame along it.
//!
//! Run with: `cargo run --example ch21_frames`

use std::f64::consts::TAU;

use bladeworks::calculus::Moment;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use bladeworks::{Dual, Real};

fn main() -> Result<(), &'static str> {
    // ANCHOR: helix
    // Radius 1 m, and 3 m up in one turn.
    let (radius, rise): (f64, f64) = (1.0, 3.0 / TAU);
    let rail = |t: Dual<Dual>| {
        let [radius, rise] = [radius, rise].map(Dual::from);
        [radius * t.cos(), radius * t.sin(), rise * t]
    };
    let start = Moment::of(rail, 0.0);
    let bend = start.curvature().ok_or("no velocity")?;
    println!("velocity     {:.4}", start.velocity);
    println!("acceleration {:.4}", start.acceleration);
    println!(
        "curvature    {bend:.4}, best circle {:.4} m",
        1.0 / bend.area()
    );
    // ANCHOR_END: helix

    // ANCHOR: transport
    // Carry a frame up one turn. Each step turns it only as far as the rail bends.
    let steps = 10_000_u32;
    let direction = |i: u32| {
        let t = TAU * f64::from(i) / f64::from(steps);
        Moment::of(rail, t).velocity
    };
    let turn = (0..steps)
        .map(|i| Rotor3::between(direction(i), direction(i + 1)))
        .try_fold(Rotor3::exp(Bivector3::default()), |all, step| {
            Some(step? * all)
        })
        .ok_or("the rail turns back")?;
    // ANCHOR_END: transport

    // ANCHOR: compare
    // After a full turn the rail points in the same direction again.
    let along = start.velocity.normalized().ok_or("no velocity")?;
    println!("\nalong the rail  {along:.4}");
    println!("carried along   {:.4}", turn.rotate(along));
    let twist = turn.log().inner(along.plane());
    println!("the frame has turned by {:.2}°", twist.to_degrees());
    let length_per_turn = TAU * start.velocity.length();
    let torsion = rise / (radius * radius + rise * rise);
    let expected = torsion * length_per_turn;
    println!("torsion times length    {:.2}°", expected.to_degrees());
    // ANCHOR_END: compare

    // ANCHOR: angle
    // Where a hook that pointed to the axis of the staircase points now.
    println!("hook before {:.4}", -Vector3::E1);
    println!("hook after  {:.4}", turn.rotate(-Vector3::E1));
    // ANCHOR_END: angle
    Ok(())
}
