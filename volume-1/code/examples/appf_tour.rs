// harness: run
//! A tour of the library: the calls of Appendix F, in one program.
//!
//! Run with: `cargo run --example appf_tour`

use bladeworks::algebra::{Cga3, G3, Pga3, Sta};
use bladeworks::plane::{Even2, Rotor2, Vector2};
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use bladeworks::{Dual, LinearMap, Multivector, Real, Versor};

fn main() -> Result<(), &'static str> {
    // ANCHOR: plane
    let (a, b) = (Vector2::new(3.0, 1.0), Vector2::new(1.0, 2.0));
    println!("product     {}", a * b);
    println!("parts       {} and {}", a.dot(b), a.wedge(b));
    println!("along b     {:.3}", a.along(b).ok_or("b is zero")?);
    println!("mirrored    {:.3}", a.reflect(b).ok_or("b is zero")?);
    println!("rotated     {:.3}", Rotor2::new(0.5).rotate(a));
    println!("as complex  {:.3}", Even2::from_polar(2.0, 0.5));
    // ANCHOR_END: plane

    // ANCHOR: space
    let (u, v) = (Vector3::new(1.0, 2.0, 2.0), Vector3::E3);
    let plane = u.wedge(v);
    println!("\nplane       {plane}, normal {}", plane.dual());
    let turn = Rotor3::new(plane, 0.5).ok_or("u and v are parallel")?;
    println!("rotor       {turn:.3}");
    println!("applied     {:.3}", turn.rotate(u));
    println!("logarithm   {:.3}", turn.log());
    let shortest = Rotor3::between(u, v).ok_or("u and v are opposite")?;
    println!("u to v      {:.3}", shortest.rotate(u));
    let half = Rotor3::IDENTITY.interpolate(shortest, 0.5);
    println!("halfway     {:.3}", half.rotate(u));
    println!("same plane  {:.3}", half.rotate_plane(Bivector3::E12));
    // ANCHOR_END: space

    // ANCHOR: engine
    let [e1, e2, e3] = [0, 1, 2].map(Multivector::<G3, i64>::basis);
    let m = (e1 + e2 * 2) * (e2 + e3) * e1;
    println!("\nM           {m}");
    println!("grade 3     {}", m.grade(3));
    println!("reverse     {}", m.reverse());
    println!("e1 ⌋ M      {}", e1.contract(m));
    let g0 = Multivector::<Sta>::basis(0);
    println!("in Sta      {}", g0 * g0 * 1.5);
    // ANCHOR_END: engine

    // ANCHOR: dual
    let x = Dual::variable(2.0);
    let y = x * x + x.sqrt();
    println!("\nx² + √x     {:.4}, slope {:.4}", y.value, y.slope);
    // ANCHOR_END: dual

    // ANCHOR: geometry
    let [e1, e2, e3] = [0, 1, 2].map(Multivector::<G3>::basis);
    let (floor, wall) = (e1.wedge(e2), e2.wedge(e3));
    println!("\nnormal      {}", floor.dual());
    println!("meet        {}", floor.vee(wall));
    let slope = (e1 + e3).along(floor).ok_or("the floor is zero")?;
    println!("shadow      {slope}");
    let double = LinearMap::from_fn(|v: Multivector<G3>| v * 2.0);
    println!("volumes     grow by {}", double.determinant());
    let mirror = Versor::mirror(e1).ok_or("the normal is zero")?;
    let motion = Versor::exp(floor * 0.5) * mirror;
    println!("motion      {:.3}", motion.apply(e1));
    // ANCHOR_END: geometry

    // ANCHOR: places
    type P = Multivector<Pga3>;
    let [p, q, r] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(P::point);
    let plane = p.vee(q).vee(r).normalized().ok_or("points on a line")?;
    println!("\nplane       {plane:.3}");
    println!(
        "distance    {:.3}",
        plane.vee(P::point([1.0, 1.0, 1.0])).scalar()
    );
    let lift = Versor::<Pga3>::translation([0.0, 0.0, 2.0]);
    let turn = Versor::<Pga3>::rotation(p.vee(q), 1.0).ok_or("no axis")?;
    println!("motor       {:.3}", lift * turn);
    let balls = [0.0, 6.0].map(|x| Multivector::<Cga3>::sphere([x, 0.0, 0.0], 5.0));
    let circle = balls[0].wedge(balls[1]);
    println!(
        "center      {}",
        Vector3::from(circle.center().ok_or("no circle")?)
    );
    println!(
        "radius²     {}",
        circle.radius_squared().ok_or("no circle")?
    );
    // ANCHOR_END: places
    Ok(())
}
