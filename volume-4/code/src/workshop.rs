//! The robot arm of Chapters 9, 11 and 16.

use std::f64::consts::FRAC_PI_2;

use bladeworks::linkage::{Arm, Link};
use bladeworks::mechanics::Inertia;
use bladeworks::rigid::{Line, Motor};
use bladeworks::round::Capsule;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

// ANCHOR: arm
/// An arm with six joints, in meters. At home, the upper arm points up and the forearm
/// forward, along `e1`.
pub fn arm() -> Arm<6> {
    let p = Vector3::new;
    let (shoulder, elbow, wrist) =
        (p(0.1, 0.0, 0.4), p(0.1, 0.0, 1.0), p(0.6, 0.0, 1.0));
    // The tool looks along its third axis, which points forward.
    let forward = Rotor3::exp(Bivector3::E31 * FRAC_PI_2);
    Arm {
        axes: [
            Line::through(Vector3::default(), Vector3::E3),
            Line::through(shoulder, Vector3::E2),
            Line::through(elbow, Vector3::E2),
            Line::through(wrist, Vector3::E1),
            Line::through(wrist, Vector3::E2),
            Line::through(wrist, Vector3::E1),
        ],
        tool: Motor::from_parts(forward, p(0.7, 0.0, 1.0)),
    }
}
// ANCHOR_END: arm

// ANCHOR: links
/// The links, as boxes with a mass in kilograms, a center and three sides.
pub fn links() -> [Link; 6] {
    [
        (12.0, [0.05, 0.0, 0.25], [0.2, 0.2, 0.4]),
        (8.0, [0.1, 0.1, 0.7], [0.12, 0.1, 0.7]),
        (5.0, [0.15, 0.0, 1.0], [0.25, 0.15, 0.15]),
        (2.5, [0.42, 0.0, 1.0], [0.3, 0.1, 0.1]),
        (1.2, [0.6, 0.0, 1.0], [0.1, 0.1, 0.1]),
        (0.4, [0.67, 0.0, 1.0], [0.04, 0.08, 0.08]),
    ]
    .map(|(mass, center, sides)| Link {
        mass,
        inertia: Inertia::of_box(mass, sides),
        frame: Motor::translation(center.into()),
    })
}
// ANCHOR_END: links

// ANCHOR: capsules
/// The parts of the arm that can bump into something: for each one, the joint that carries
/// it, and a capsule around it at home.
pub fn hull() -> [(usize, Capsule); 3] {
    [
        (1, [0.1, 0.0, 0.4], [0.1, 0.0, 1.0], 0.08),
        (2, [0.1, 0.0, 1.0], [0.6, 0.0, 1.0], 0.07),
        (5, [0.6, 0.0, 1.0], [0.7, 0.0, 1.0], 0.04),
    ]
    .map(|(joint, from, to, radius)| {
        let ends = [from, to].map(Vector3::from);
        (joint, Capsule { ends, radius })
    })
}

/// The hull of the arm for these angles.
pub fn hull_at(angles: [f64; 6]) -> [Capsule; 3] {
    let motions = arm().motions(angles);
    hull().map(|(joint, capsule)| Capsule {
        ends: capsule.ends.map(|end| motions[joint].place(end)),
        ..capsule
    })
}
// ANCHOR_END: capsules
