// harness: run
//! The principal axes of a bracket, and of a cloud of measured points.
//!
//! Run with: `cargo run --example ch15_inertia`

use bladeworks::algebra::G3;
use bladeworks::mechanics::Inertia;
use bladeworks::random::Random;
use bladeworks::{LinearMap, Multivector, assert_close};

type M = Multivector<G3>;

// ANCHOR: spread
/// Point masses: how much, and where.
struct Body(Vec<(f64, M)>);

impl Body {
    /// The same body, with positions measured from its center of mass.
    fn centered(self) -> Self {
        let mass: f64 = self.0.iter().map(|(m, _)| m).sum();
        let moment = self.0.iter().fold(M::zero(), |sum, &(m, x)| sum + x * m);
        let center = moment * (1.0 / mass);
        Self(self.0.into_iter().map(|(m, x)| (m, x - center)).collect())
    }

    /// How the mass is spread: `S(a) = Σ m (a · x) x`.
    fn spread(&self) -> LinearMap<G3> {
        LinearMap::from_fn(|a| {
            self.0.iter().fold(M::zero(), |sum, &(m, x)| {
                sum + x * (m * a.scalar_product(x))
            })
        })
    }

    /// The angular momentum at the rate `Ω`: `Σ m x ∧ (x ⌋ Ω)`.
    fn momentum(&self, rate: M) -> M {
        self.0.iter().fold(M::zero(), |sum, &(m, x)| {
            sum + x.wedge(x.contract(rate)) * m
        })
    }
}
// ANCHOR_END: spread

fn main() -> Result<(), &'static str> {
    let [e1, e2, e3] = [0, 1, 2].map(M::basis);
    let at = |x: f64, y: f64, z: f64| e1 * x + e2 * y + e3 * z;

    // ANCHOR: bracket
    // An angle bracket: masses in kilograms, positions in centimeters.
    let bracket = Body(vec![
        (0.4, at(0.0, 0.0, 0.0)),
        (0.3, at(4.0, 0.0, 0.0)),
        (0.3, at(8.0, 0.0, 0.0)),
        (0.2, at(0.0, 0.0, 5.0)),
        (0.1, at(0.0, 3.0, 5.0)),
    ])
    .centered();

    // Turn it in the plane e12, and look at the angular momentum.
    println!("Ω = e12: L = {:.2}", bracket.momentum(e1 * e2));
    // ANCHOR_END: bracket

    // ANCHOR: principal
    let axes = bracket.spread().principal_axes();
    let axes = axes.ok_or("a spread is symmetric")?.axes;
    for (axis, spread) in &axes {
        println!("spread {spread:5.2} along {axis:.3}");
    }
    let [(a, sa), (b, sb), (c, sc)] = axes[..] else {
        return Err("space has three axes");
    };
    for (plane, moment) in [(b * c, sb + sc), (c * a, sc + sa), (a * b, sa + sb)] {
        println!("moment {moment:5.2} in the plane {plane:.3}");
        // The momentum lies in the same plane as the turning: no wobble.
        assert_close!(bracket.momentum(plane), plane * moment);
    }
    let inertia = Inertia {
        yz: sb + sc,
        zx: sc + sa,
        xy: sa + sb,
    };
    // ANCHOR_END: principal
    println!("{inertia:.2?}");

    // ANCHOR: scan
    // A scanner measures 500 points on a tilted table, each 0.2 cm off or less.
    let mut random = Random::new(15);
    let (u, v) = (at(1.0, 0.0, 0.2), at(0.0, 1.0, -0.1));
    let points = (0..500).map(|_| {
        let [p, q] = std::array::from_fn(|_| random.between(-50.0, 50.0));
        let noise = at(0.0, 0.0, random.between(-0.2, 0.2));
        (1.0, at(10.0, 20.0, 70.0) + u * p + v * q + noise)
    });
    let cloud = Body(points.collect()).centered();
    let axes = cloud.spread().principal_axes();
    let axes = axes.ok_or("a spread is symmetric")?.axes;
    let thinnest = axes.iter().min_by(|(_, s), (_, t)| s.total_cmp(t));
    let (normal, spread) = thinnest.ok_or("space has three axes")?;
    println!("\nnormal of the table    {normal:.4}");
    let truth = u.wedge(v).dual().normalized().ok_or("a flat table")?;
    println!("true normal            {truth:.4}");
    println!("roughness              {:.3} cm", (spread / 500.0).sqrt());
    // ANCHOR_END: scan
    Ok(())
}
