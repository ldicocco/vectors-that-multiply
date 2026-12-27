// harness: run
//! Planes, lines and points of space, a bolt, and the screw hidden in every motion.
//!
//! Run with: `cargo run --example ch18_screw`

use std::f64::consts::{FRAC_PI_2, TAU};

use bladeworks::algebra::Pga3;
use bladeworks::pga3::Screw;
use bladeworks::space::Vector3;
use bladeworks::{Multivector, Versor};

type M = Multivector<Pga3>;

// ANCHOR: place
/// The place of a point as a vector, which prints more nicely than an array.
fn place(point: M) -> Result<Vector3, &'static str> {
    let position = point.position().ok_or("a point at infinity")?;
    Ok(position.into())
}
// ANCHOR_END: place

fn main() -> Result<(), &'static str> {
    // ANCHOR: elements
    // A table top through three points, and a drill along a line.
    let [p, q, r] = [[0.0, 0.0, 1.0], [2.0, 0.0, 1.0], [0.0, 1.0, 1.5]].map(M::point);
    let table = p.vee(q).vee(r).normalized().ok_or("points on a line")?;
    let drill = M::point([1.0, 0.4, 3.0]).vee(M::direction([0.0, 0.0, -1.0]));
    let hole = table.wedge(drill);
    println!("table    {table:.3}");
    println!("drill    {drill}");
    println!("hole     {:.2}", place(hole)?);
    let tip = M::point([1.0, 0.4, 3.0]);
    println!("tip      {:.3} above the table", table.vee(tip).scalar());
    let foot = tip.onto(table).ok_or("no plane")?;
    println!("nearest  {:.2}", place(foot)?);
    // ANCHOR_END: elements

    // ANCHOR: bores
    // Two bores through a block, in millimeters.
    let first = M::point([0.0, 20.0, 15.0]).vee(M::direction([1.0, 0.0, 0.0]));
    let second = M::point([30.0, 0.0, 12.5]).vee(M::direction([0.6, 0.64, 0.48]));
    let cosine = -first.scalar_product(second);
    let gap = first.vee(second).scalar().abs() / (1.0 - cosine * cosine).sqrt();
    println!("\nbores    pass each other at {gap:.2} mm");
    // ANCHOR_END: bores

    // ANCHOR: bolt
    // An M8 bolt advances by 1.25 mm per turn. Give it three and a quarter turns.
    let axis = M::point([5.0, 0.0, 0.0]).vee(M::direction([0.0, 0.0, 1.0]));
    let turns = 3.25;
    let screw = Screw {
        axis,
        angle: turns * TAU,
        slide: turns * 1.25,
    };
    let bolt = Versor::from(screw);
    println!("\naxis     {axis}");
    println!("motor    {bolt:.4}");
    let mark = M::point([9.0, 0.0, 0.0]);
    println!("a mark   {:.4}", place(bolt.apply(mark))?);
    // The turn and the slide, one after the other, in both orders.
    let turn = Versor::<Pga3>::rotation(axis, screw.angle).ok_or("no axis")?;
    let slide = Versor::<Pga3>::translation([0.0, 0.0, screw.slide]);
    println!("turn, then slide: {:.4}", slide * turn);
    println!("slide, then turn: {:.4}", turn * slide);
    // ANCHOR_END: bolt

    // ANCHOR: chasles
    // A crate is turned by 90° where it stands, then carried to another place.
    let up = M::point([0.0; 3]).vee(M::direction([0.0, 0.0, 1.0]));
    let turn = Versor::<Pga3>::rotation(up, FRAC_PI_2).ok_or("no axis")?;
    let carried = Versor::<Pga3>::translation([3.0, 1.0, 2.0]) * turn;
    let Screw { axis, angle, slide } = Screw::of(carried).ok_or("it does not turn")?;
    println!("\ncarried  {carried:.3}");
    println!("axis     {axis:.3}");
    let foot = M::point([0.0; 3]).onto(axis).ok_or("no line")?;
    println!("through  {:.2}", place(foot)?);
    println!("angle    {:.1}°, slide {slide:.2}", angle.to_degrees());
    // ANCHOR_END: chasles

    // ANCHOR: path
    let corner = M::point([1.0, 0.0, 0.0]);
    let start = Versor::identity();
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let motion = start.interpolate(carried, t).ok_or("a mirror")?;
        println!("t = {t:.2} {:.3}", place(motion.apply(corner))?);
    }
    // ANCHOR_END: path
    Ok(())
}
