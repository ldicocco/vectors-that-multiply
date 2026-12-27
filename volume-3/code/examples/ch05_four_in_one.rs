// harness: run
//! One equation, and the four equations that it contains.
//!
//! Run with: `cargo run --example ch05_four_in_one`

use bladeworks::algebra::G3;
use bladeworks::calculus::{constant, derivative_along, vector_derivative};
use bladeworks::fields::{Field, split};
use bladeworks::random::Random;
use bladeworks::space::Vector3;
use bladeworks::{Approx, Dual, Multivector};
use std::array;

type Space = Multivector<G3, Dual>;

// ANCHOR: field
/// A field with random coefficients: every component of `E` and `B` is a polynomial of
/// degree two in the time and the place.
struct Polynomial {
    constants: [[Field; 3]; 2],
}

impl Polynomial {
    fn new(random: &mut Random) -> Self {
        // A vector and an area with random components.
        let mut field = || {
            let (e, b) = (random.vector3(), random.vector3());
            Field::from(e) + b.plane().into()
        };
        Self {
            constants: array::from_fn(|_| array::from_fn(|_| field())),
        }
    }

    fn at(&self, t: Dual, x: Space) -> Space {
        let [[a, b, c], [d, e, f]] = self.constants.map(|row| row.map(constant));
        // Products with numbers only, so that vectors and areas stay what they are.
        let number = |y: Field| x.scalar_product(constant(y.grade(1)));
        a + b * t
            + c * (t * t)
            + d * number(Field::basis(0)) * t
            + e * (number(Field::basis(1)) * number(Field::basis(2)))
            + f * (x * x).scalar()
    }
}
// ANCHOR_END: field

fn main() {
    let mut random = Random::new(51);
    let field = Polynomial::new(&mut random);
    let (t, x) = (
        random.between(-1.0, 1.0),
        Field::from(random.vector3() / 5.0),
    );

    // ANCHOR: one
    // The change with time at a fixed place, and the vector derivative at a fixed time.
    let changing = field.at(Dual::variable(t), constant(x));
    let in_time: Field = changing.terms().map(|(b, f)| (b, f.slope)).collect();
    let in_space = vector_derivative(|x| field.at(t.into(), x), x);
    let one = in_time + in_space;
    // ANCHOR_END: one

    // ANCHOR: four
    // The slopes of the six components along the three axes.
    let slopes = [0, 1, 2].map(|k| {
        let along = derivative_along(|x| field.at(t.into(), x), x, Field::basis(k));
        split(along).map(<[f64; 3]>::from)
    });
    let divergence = |f: usize| (0..3).map(|k| slopes[k][f][k]).sum::<f64>();
    let curl = |f: usize| {
        let d = |k: usize, component: usize| slopes[k][f][component];
        Vector3::new(d(1, 2) - d(2, 1), d(2, 0) - d(0, 2), d(0, 1) - d(1, 0))
    };
    let [e_changes, b_changes] = split(in_time);
    let four = [
        ("div E", Field::from(divergence(0))),
        ("dE/dt - curl B", (e_changes - curl(1)).into()),
        (
            "dB/dt + curl E, as an area",
            (b_changes + curl(0)).plane().into(),
        ),
        ("div B, as a volume", volume(divergence(1))),
    ];
    // ANCHOR_END: four

    // ANCHOR: compare
    for ((name, classical), grade) in four.into_iter().zip(0..) {
        let part = one.grade(grade);
        println!("grade {grade}: {part:.3}");
        println!("         {name}: {}", part.is_close(&classical));
    }
    // ANCHOR_END: compare
}

/// A volume with a size.
fn volume(size: f64) -> Field {
    Field::basis(0) * Field::basis(1) * Field::basis(2) * size
}
