// harness: run
//! Lines and points of the plane: crossings, joins, distances, and motions.
//!
//! Run with: `cargo run --example ch17_points_and_lines`

use std::f64::consts::FRAC_PI_2;

use bladeworks::algebra::Pga2;
use bladeworks::{Multivector, Versor};

type M = Multivector<Pga2>;

fn main() -> Result<(), &'static str> {
    // ANCHOR: cross
    let falling = M::line(1.0, 1.0, -4.0); // x + y - 4 = 0
    let rising = M::line(2.0, -1.0, -2.0); // 2x - y - 2 = 0
    let crossing = rising.wedge(falling);
    println!("falling line      {falling}");
    println!("crossing          {crossing}");
    println!("at                {:?}", crossing.position());
    println!("(2, 2) directly   {}", M::point([2.0, 2.0]));
    // ANCHOR_END: cross

    // ANCHOR: parallel
    let parallel = M::line(1.0, 1.0, -1.0); // x + y - 1 = 0
    let far = falling.wedge(parallel);
    println!("\nparallel lines    {far}, at {:?}", far.position());
    println!("a direction       {}", M::direction([1.0, -1.0]));
    // ANCHOR_END: parallel

    // ANCHOR: join
    let (p, q) = (M::point([1.0, 0.0]), M::point([4.0, 4.0]));
    let line = p.vee(q);
    println!("\np ∨ q             {line}, size {}", line.norm());
    let line = line.normalized().ok_or("the points are equal")?;
    for (name, x) in [("left", [0.0, 5.0]), ("right", [5.0, 2.0])] {
        let x = M::point(x);
        let foot = x.onto(line).and_then(M::position).ok_or("no foot")?;
        println!(
            "{name:<18}distance {:5.2}, foot {foot:.2?}",
            line.vee(x).scalar()
        );
    }
    // ANCHOR_END: join

    // ANCHOR: product
    let wall = M::line(1.0, 0.0, -3.0); // x = 3
    let slanted = M::line(1.0, 1.0, -5.0).normalized().ok_or("no line")?;
    println!("\nwall times line   {:.3}", wall * slanted);
    // ANCHOR_END: product

    // ANCHOR: motions
    let place = |motion: Versor<Pga2>, x| motion.apply(M::point(x)).position();
    let turn = Versor::<Pga2>::rotation([4.0, 4.0], FRAC_PI_2);
    println!("\nturned            {:.2?}", place(turn, [1.0, 0.0]));
    let shift = Versor::<Pga2>::translation([10.0, 0.0]);
    println!("shifted           {:.2?}", place(shift, [1.0, 0.0]));
    println!(
        "a line, turned    {:.2}",
        turn.apply(M::line(0.0, 1.0, 0.0))
    );
    // ANCHOR_END: motions

    // ANCHOR: center
    // First a quarter turn around the origin, then the shift.
    let both = shift * Versor::<Pga2>::rotation([0.0, 0.0], FRAC_PI_2);
    println!("\nboth              {both:.3}");
    let center = M::from(both).grade(2).position();
    println!("one turn around   {center:.2?}");
    // The same angle back, but around another point.
    let back = Versor::<Pga2>::rotation([4.0, 4.0], -FRAC_PI_2) * turn;
    println!("there and back    {back:.3}");
    let elsewhere = Versor::<Pga2>::rotation([0.0, 0.0], -FRAC_PI_2) * turn;
    println!("back elsewhere    {elsewhere:.3}");
    // ANCHOR_END: center

    // ANCHOR: mass
    // A plate of 6 kg with its center at (3, 2), and a weight of 2 kg at (6, 4).
    let plate = M::point([3.0, 2.0]) * 6.0;
    let weight = M::point([6.0, 4.0]) * 2.0;
    println!("\nplate and weight  {:.2?}", (plate + weight).position());
    // The plate with a hole: 1 kg is missing around (1, 1).
    let hole = M::point([1.0, 1.0]);
    println!("plate with hole   {:.2?}", (plate - hole).position());
    // ANCHOR_END: mass
    Ok(())
}
