// harness: run
//! Linear maps of vectors, areas, volumes and surfaces.
//!
//! Run with: `cargo run --example ch15_determinant`

use std::f64::consts::FRAC_PI_4;

use bladeworks::algebra::G3;
use bladeworks::{LinearMap, Multivector};

type M = Multivector<G3>;

// ANCHOR: mesh
/// A closed surface: corners, and triangles that turn counterclockwise from outside.
#[derive(Clone)]
struct Mesh {
    corners: Vec<M>,
    triangles: Vec<[usize; 3]>,
}

impl Mesh {
    /// The enclosed volume: one slanted box, divided by 6, for every triangle.
    fn volume(&self) -> f64 {
        let boxes = self.triangles.iter().map(|triangle| {
            let [p, q, r] = triangle.map(|i| self.corners[i]);
            p.wedge(q).wedge(r).dual().scalar()
        });
        boxes.sum::<f64>() / 6.0
    }

    fn map(&self, map: &LinearMap<G3>) -> Self {
        Self {
            corners: self.corners.iter().map(|&p| map.apply(p)).collect(),
            ..self.clone()
        }
    }
}
// ANCHOR_END: mesh

fn main() -> Result<(), &'static str> {
    // ANCHOR: maps
    let [e1, e2, e3] = [0, 1, 2].map(M::basis);
    // A quarter turn, so the rotor has half of that angle.
    let rotor = M::from(FRAC_PI_4.cos()) - e1 * e2 * FRAC_PI_4.sin();

    let stretch = LinearMap::from_fn(|v: M| v + e1 * v.scalar_product(e1));
    let shear = LinearMap::from_fn(|v: M| v + e1 * v.scalar_product(e2));
    let rotation = LinearMap::from_fn(|v: M| rotor * v * rotor.reverse());
    let mirror = LinearMap::from_fn(|v: M| -(e1 * v * e1));
    // ANCHOR_END: maps

    // ANCHOR: blades
    println!(
        "shear of e1, e2, e3: {}, {}, {}",
        shear.apply(e1),
        shear.apply(e2),
        shear.apply(e3)
    );
    println!("shear of e12:        {}", shear.apply(e1 * e2));
    println!("shear of e23:        {}", shear.apply(e2 * e3));
    let product = (e1 + e2) * e2;
    println!("F(a b)   = {}", shear.apply(product));
    println!("F(a)F(b) = {}", shear.apply(e1 + e2) * shear.apply(e2));
    println!("rotation of e1:      {:.1}", rotation.apply(e1));
    println!("rotation of e12:     {:.1}", rotation.apply(e1 * e2));
    // ANCHOR_END: blades

    // ANCHOR: chain
    // The tetrahedron with three perpendicular edges of length 1.
    let mut mesh = Mesh {
        corners: vec![M::zero(), e1, e2, e3],
        triangles: vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
    };
    println!("\nstart     det        volume {:.4}", mesh.volume());
    for (name, map) in [
        ("stretch", &stretch),
        ("shear", &shear),
        ("rotation", &rotation),
        ("mirror", &mirror),
    ] {
        mesh = mesh.map(map);
        println!(
            "{name:<9} {:<6.1} -> volume {:.4}",
            map.determinant(),
            mesh.volume()
        );
    }
    let all = &(&(&mirror * &rotation) * &shear) * &stretch;
    println!("in one map: det {:.1}", all.determinant());
    // ANCHOR_END: chain

    // ANCHOR: repair
    for triangle in &mut mesh.triangles {
        triangle.swap(1, 2);
    }
    println!("triangles turned over: volume {:.4}", mesh.volume());
    // ANCHOR_END: repair

    // ANCHOR: normals
    // A roof with a slope of 45 degrees, in a building made twice as long along e1.
    let (up_the_roof, along_the_ridge) = (e1 + e3, e2);
    let roof = up_the_roof.wedge(along_the_ridge);
    let normal = roof.dual();
    println!("\nroof {roof}, normal {normal}");
    let steep = stretch.apply(up_the_roof);
    println!("stretched roof line:   {steep}");
    let wrong = stretch.apply(normal);
    println!(
        "normal as an arrow:    {wrong}, off by {}",
        wrong.scalar_product(steep)
    );
    let right = stretch.apply(roof).dual();
    println!(
        "normal from the plane: {right}, off by {}",
        right.scalar_product(steep)
    );
    // ANCHOR_END: normals

    // ANCHOR: inverse
    let inverse = all.inverse().ok_or("the map is flat")?;
    let x = e1 * 2.0 - e2 + e3 * 0.5;
    println!("\nx        = {x}");
    println!("F(x)     = {:.2}", all.apply(x));
    println!("back     = {:.2}", inverse.apply(all.apply(x)));
    let area = e1 * e2 + e2 * e3 * 2.0;
    println!(
        "an area  = {area}, there and back {:.2}",
        inverse.apply(all.apply(area))
    );
    // ANCHOR_END: inverse
    Ok(())
}
