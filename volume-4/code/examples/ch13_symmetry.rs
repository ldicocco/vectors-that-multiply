// harness: run
//! Which operations go along with rotations, and which with mirrors?
//!
//! Run with: `cargo run --example ch13_symmetry`

use bladeworks::algebra::G3;
use bladeworks::approx::Approx;
use bladeworks::random::Random;
use bladeworks::space::Vector3;
use bladeworks::versor::Versor;
use bladeworks::{Blade, Multivector};
use volume_4::net::{any_rotor, gate, squash};

type M = Multivector<G3>;
/// Something that is done with one or two elements.
type Operation = fn(M, M) -> M;
/// Two random elements, a rotation and a mirror.
type Trial = ([M; 2], Versor<G3>, Versor<G3>);

// ANCHOR: test
/// Does it make no difference whether the motion comes before the operation or after
/// it?
fn agrees(operation: Operation, motion: Versor<G3>, [x, y]: [M; 2]) -> bool {
    let first = operation(motion.apply(x), motion.apply(y));
    let last = motion.apply(operation(x, y));
    first.deviation(&last) < 1e-9
}
// ANCHOR_END: test

fn main() -> Result<(), &'static str> {
    // ANCHOR: operations
    let operations: [(&str, Operation); 9] = [
        ("geometric product", |x, y| x * y),
        ("outer product", |x, y| x.wedge(y)),
        ("reverse", |x, _| x.reverse()),
        ("a weight for each grade", |x, _| {
            x.map(|blade, c| c * [0.3, -1.2, 0.7, 2.0][blade.grade() as usize])
        }),
        ("scaled by its scalar part", |x, _| gate(x, 0.5)),
        ("times the volume I", |x, _| {
            x * M::term(Blade::from_bits(0b111), 1.0)
        }),
        ("a weight for each coefficient", |x, _| {
            x.map(|blade, c| c * (1.0 + 0.1 * f64::from(blade.bits())))
        }),
        ("squash each coefficient", |x, _| x.map(|_, c| squash(c))),
        ("add a fixed vector", |x, _| x + M::from(Vector3::E3)),
    ];
    // ANCHOR_END: operations
    // ANCHOR: table
    let mut random = Random::new(1);
    let trials: Vec<Trial> = (0..100)
        .map(|_| {
            let mut any = || {
                (0..8)
                    .map(|b| (Blade::from_bits(b), random.normal()))
                    .collect()
            };
            let elements: [M; 2] = [any(), any()];
            let rotation = Versor::from(any_rotor(&mut random));
            let mirror = Versor::mirror(random.normal3().into())?;
            Some((elements, rotation, mirror))
        })
        .collect::<Option<_>>()
        .ok_or("a mirror without a direction")?;
    println!("goes along with                 rotations   mirrors");
    for (name, operation) in operations {
        let word = |yes| if yes { "yes" } else { "no" };
        let rotations = trials.iter().all(|&(x, r, _)| agrees(operation, r, x));
        let mirrors = trials.iter().all(|&(x, _, m)| agrees(operation, m, x));
        println!("{name:31} {:9}   {}", word(rotations), word(mirrors));
    }
    // ANCHOR_END: table
    Ok(())
}
