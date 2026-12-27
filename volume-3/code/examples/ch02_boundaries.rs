// harness: run
//! Two sides of one theorem: the derivative inside a region, and the field on its edge.
//!
//! Run with: `cargo run --example ch02_boundaries`

use bladeworks::algebra::{Algebra, G2, G3};
use bladeworks::calculus::{value_at, vector_derivative};
use bladeworks::subspace::Nondegenerate;
use bladeworks::{Blade, Dual, Multivector};
use std::f64::consts::TAU;

// ANCHOR: region
/// A region, cut into small pieces.
struct Region<A: Algebra> {
    /// The middle of each piece, and its size.
    inside: Vec<(Multivector<A>, f64)>,
    /// The middle of each piece of the boundary, and its normal times its size.
    boundary: Vec<(Multivector<A>, Multivector<A>)>,
}
// ANCHOR_END: region

// ANCHOR: sides
impl<A: Nondegenerate> Region<A> {
    /// The integral of `∇F` over the inside.
    fn inside(&self, field: Field<A>) -> Multivector<A> {
        let pieces = self.inside.iter();
        pieces
            .map(|&(x, size)| vector_derivative(field, x) * size)
            .sum()
    }

    /// The integral of `n F` over the boundary.
    fn boundary(&self, field: Field<A>) -> Multivector<A> {
        let pieces = self.boundary.iter();
        pieces.map(|&(x, normal)| normal * value_at(field, x)).sum()
    }
}
// ANCHOR_END: sides

type Field<A> = fn(Multivector<A, Dual>) -> Multivector<A, Dual>;

/// The middles of `n` equal parts of the interval from `a` to `b`, and their length.
fn parts(a: f64, b: f64, n: u32) -> impl Iterator<Item = (f64, f64)> + Clone {
    let h = (b - a) / f64::from(n);
    (0..n).map(move |i| (a + (f64::from(i) + 0.5) * h, h))
}

fn vector<A: Algebra>(coordinates: &[f64]) -> Multivector<A> {
    let terms = (0..).map(Blade::vector).zip(coordinates.iter().copied());
    terms.collect()
}

/// The square from (0, 0) to (1, 1).
fn square(n: u32) -> Region<G2> {
    let side = parts(0.0, 1.0, n);
    let inside = side
        .clone()
        .flat_map(|(x, dx)| parts(0.0, 1.0, n).map(move |(y, dy)| ([x, y], dx * dy)))
        .map(|(x, size)| (vector(&x), size));
    let boundary = side.flat_map(|(s, ds)| {
        [
            ([s, 0.0], [0.0, -ds]),
            ([1.0, s], [ds, 0.0]),
            ([s, 1.0], [0.0, ds]),
            ([0.0, s], [-ds, 0.0]),
        ]
        .map(|(x, normal)| (vector(&x), vector(&normal)))
    });
    Region {
        inside: inside.collect(),
        boundary: boundary.collect(),
    }
}

/// The disk with the radius 1.
fn disk(n: u32) -> Region<G2> {
    let directions = parts(0.0, TAU, 4 * n);
    let directions = directions.map(|(a, da)| (vector(&[a.cos(), a.sin()]), da));
    let inside = directions.clone().flat_map(|(u, da)| {
        parts(0.0, 1.0, n).map(move |(r, dr)| (u * r, r * dr * da))
    });
    Region {
        inside: inside.collect(),
        boundary: directions.map(|(u, da)| (u, u * da)).collect(),
    }
}

// ANCHOR: ball
/// The ball with the radius 1.
///
/// A ring of the sphere has the same area as a ring of the cylinder around it, so equal
/// steps of the height give equal areas.
fn ball(n: u32) -> Region<G3> {
    let directions = parts(-1.0, 1.0, 2 * n).flat_map(|(z, dz)| {
        let r = (1.0 - z * z).sqrt();
        parts(0.0, TAU, 4 * n)
            .map(move |(a, da)| (vector(&[r * a.cos(), r * a.sin(), z]), dz * da))
    });
    let inside = directions.clone().flat_map(|(u, size)| {
        parts(0.0, 1.0, n).map(move |(r, dr)| (u * r, r * r * dr * size))
    });
    Region {
        inside: inside.collect(),
        boundary: directions.map(|(u, size)| (u, u * size)).collect(),
    }
}
// ANCHOR_END: ball

// ANCHOR: field
/// A field of vectors with no symmetry worth mentioning.
fn field<A: Algebra>(x: Multivector<A, Dual>) -> Multivector<A, Dual> {
    let [e1, e2] = [0, 1].map(Multivector::basis);
    (x * e1 * x + x + e2) * (x * x * x * (e1 + e2)).scalar()
}
// ANCHOR_END: field

// ANCHOR: compare
/// Both sides for finer and finer pieces.
fn compare<A: Nondegenerate>(name: &str, region: fn(u32) -> Region<A>) {
    println!("{name}");
    for n in [4, 8, 16] {
        let region = region(n);
        let (inside, boundary) = (region.inside(field), region.boundary(field));
        let difference = (inside - boundary).norm_squared().sqrt();
        println!("  {n:2}  difference {difference:.5}");
        if n == 16 {
            println!("      ∇F inside     {inside:.3}");
            println!("      n F outside   {boundary:.3}");
        }
    }
}
// ANCHOR_END: compare

// ANCHOR: stokes
/// The rotation of a flow through a dome over the unit circle, and the flow around it.
///
/// The dome is stretched to the given height, and a flat disk has the height 0.
fn dome(height: f64, flow: Field<G3>) -> [f64; 2] {
    let n = 60;
    let point = |r: f64, a: f64| {
        vector::<G3>(&[r * a.cos(), r * a.sin(), height * (1.0 - r * r)])
    };
    let through = parts(0.0, 1.0, n)
        .flat_map(|(r, dr)| parts(0.0, TAU, n).map(move |(a, da)| (r, dr, a, da)))
        .map(|(r, dr, a, da)| {
            let outward = point(r + dr / 2.0, a) - point(r - dr / 2.0, a);
            let around = point(r, a + da / 2.0) - point(r, a - da / 2.0);
            let rotation = vector_derivative(flow, point(r, a)).grade(2);
            // How much of the rotation lies in this small piece of the dome.
            rotation.scalar_product(outward.wedge(around).reverse())
        });
    let along = parts(0.0, TAU, 720).map(|(a, da)| {
        let step = point(1.0, a + da / 2.0) - point(1.0, a - da / 2.0);
        step.scalar_product(value_at(flow, point(1.0, a)))
    });
    [through.sum(), along.sum()]
}
// ANCHOR_END: stokes

fn main() {
    // ANCHOR: main
    compare("a square", square);
    compare("a disk", disk);
    compare("a ball", ball);

    println!("\nheight of the dome   rotation through it   flow around the edge");
    for height in [0.0, 1.0, 3.0] {
        let [through, along] = dome(height, field);
        println!("{height:18}   {through:19.3}   {along:20.3}");
    }
    // ANCHOR_END: main
}
