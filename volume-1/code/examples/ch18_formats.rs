// harness: run
//! Motors and matrices: two ways to write a motion, and two ways between two poses.
//!
//! Run with: `cargo run --example ch18_formats`

use bladeworks::algebra::Pga3;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use bladeworks::{Multivector, Versor};

type M = Multivector<Pga3>;
type Motor = Versor<Pga3>;

fn place(motion: Motor, point: Vector3) -> Option<Vector3> {
    motion.apply(M::point(point)).position().map(Vector3::from)
}

// ANCHOR: separate
/// A pose as most programs store it: turn first, then shift.
#[derive(Clone, Copy)]
struct Pose {
    turn: Rotor3,
    shift: Vector3,
}

impl Pose {
    fn apply(self, point: Vector3) -> Vector3 {
        self.turn.rotate(point) + self.shift
    }

    /// Turns evenly while the origin moves along a straight line.
    fn interpolate(self, target: Self, t: f64) -> Self {
        Self {
            turn: self.turn.interpolate(target.turn, t),
            shift: self.shift + (target.shift - self.shift) * t,
        }
    }
}

impl From<Pose> for Motor {
    fn from(pose: Pose) -> Self {
        Self::translation(pose.shift) * Self::from(pose.turn)
    }
}
// ANCHOR_END: separate

fn main() -> Result<(), &'static str> {
    // ANCHOR: matrix
    // A pose from the file of a robot: millimeters, one row per coordinate.
    let rows = [
        [0.0, -0.6, 0.8, 350.0],
        [1.0, 0.0, 0.0, -120.0],
        [0.0, 0.8, 0.6, 500.0],
    ];
    let motor = Motor::from_matrix(rows).ok_or("not a rigid motion")?;
    println!("motor          {motor:.3}");
    let point = Vector3::new(10.0, 20.0, 30.0);
    println!(
        "by motor       {:.3}",
        place(motor, point).ok_or("no point")?
    );
    let [x, y, z] = rows.map(|[a, b, c, d]| Vector3::new(a, b, c).dot(point) + d);
    println!("by matrix      {:.3}", Vector3::new(x, y, z));
    // ANCHOR_END: matrix

    // ANCHOR: drift
    // A hundred thousand small steps, each with rounding errors.
    let axis = M::point([30.0, 0.0, 0.0]).vee(M::direction([1.0, 2.0, 2.0]));
    let step = Motor::rotation(axis, 0.01).ok_or("no axis")?;
    let many = (0..100_000).fold(Motor::identity(), |all, _| step * all);
    let error = |motor: Motor| {
        let motor = M::from(motor);
        (motor * motor.reverse() - M::from(1.0))
            .terms()
            .fold(0.0, |max: f64, (_, x)| max.max(x.abs()))
    };
    println!("\ndrift          {:.0e}", error(many));
    let repaired = Motor::normalize(many.into()).ok_or("size zero")?;
    println!("repaired       {:.0e}", error(repaired));
    // ANCHOR_END: drift

    // ANCHOR: two_paths
    // Two poses of a scanner, in millimeters: 400 mm apart, turned by 120°.
    let start = Pose {
        turn: Rotor3::IDENTITY,
        shift: Vector3::default(),
    };
    let end = Pose {
        turn: Rotor3::exp(Bivector3::E12 * 120_f64.to_radians()),
        shift: Vector3::new(400.0, 0.0, 0.0),
    };
    println!("\nt     separate      motor");
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let straight = start.interpolate(end, t).apply(Vector3::default());
        let motor = Motor::from(start).interpolate(end.into(), t);
        let screw = motor.and_then(|m| place(m, Vector3::default()));
        let screw = screw.ok_or("no point")?;
        // `{:<14}` would reach the numbers, not the whole text: format it first.
        println!("{t:.2}  {:<14}{screw:.1}", format!("{straight:.1}"));
    }
    // ANCHOR_END: two_paths

    // ANCHOR: other_origin
    // Describe the same two poses with the origin at another place of the scanner.
    let lens = Vector3::new(0.0, 150.0, 0.0);
    let moved = |pose: Pose| Pose {
        shift: pose.apply(lens),
        ..pose
    };
    let half = |a: Pose, b: Pose| a.interpolate(b, 0.5);
    let by_body = half(start, end).apply(lens);
    let by_lens = half(moved(start), moved(end)).apply(Vector3::default());
    println!("\nlens halfway, separate  {by_body:.1} or {by_lens:.1}");
    let half = |a: Pose, b: Pose| Motor::from(a).interpolate(b.into(), 0.5);
    let by_body = half(start, end).and_then(|m| place(m, lens));
    let by_lens = half(moved(start), moved(end));
    let by_lens = by_lens.and_then(|m| place(m, Vector3::default()));
    let (Some(by_body), Some(by_lens)) = (by_body, by_lens) else {
        return Err("no point");
    };
    println!("lens halfway, motor     {by_body:.1} or {by_lens:.1}");
    // ANCHOR_END: other_origin
    Ok(())
}
