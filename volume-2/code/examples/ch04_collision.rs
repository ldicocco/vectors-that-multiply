// harness: run
//! Two disks collide off center on a frictionless table.
//!
//! Run with: `cargo run --example ch04_collision`

use bladeworks::plane::{Bivector2, Vector2};

// ANCHOR: disk
/// A flat disk that slides and spins.
#[derive(Clone, Copy)]
struct Disk {
    mass: f64,
    radius: f64,
    center: Vector2,
    velocity: Vector2,
    /// The rate of turning around its own center.
    rate: Bivector2,
}

impl Disk {
    /// The moment of inertia about the center.
    fn inertia(self) -> f64 {
        self.mass * self.radius * self.radius / 2.0
    }

    /// The angular momentum of the center's motion, `X ∧ P`.
    fn orbital(self) -> Bivector2 {
        self.center.wedge(self.velocity * self.mass)
    }

    /// The angular momentum of turning around the center.
    fn spin(self) -> Bivector2 {
        self.rate * self.inertia()
    }

    fn energy(self) -> f64 {
        let turning = self.inertia() * self.rate.xy * self.rate.xy;
        (self.mass * self.velocity.length_squared() + turning) / 2.0
    }

    /// The velocity of the point of the disk that lies at `arm` from its center.
    fn velocity_at(self, arm: Vector2) -> Vector2 {
        self.velocity + arm * self.rate
    }

    /// The disk after a short, strong push at `arm`.
    fn push(self, arm: Vector2, push: Vector2) -> Self {
        Self {
            velocity: self.velocity + push / self.mass,
            rate: self.rate + arm.wedge(push) / self.inertia(),
            ..self
        }
    }
}
// ANCHOR_END: disk

// ANCHOR: collide
/// The disks after touching. Along the line of centers they bounce with the factor
/// `bounce`; across it they grip each other, and the slipping stops.
fn collide(a: Disk, b: Disk, bounce: f64) -> Option<[Disk; 2]> {
    let normal = (b.center - a.center).normalized()?;
    let (arm_a, arm_b) = (normal * a.radius, normal * -b.radius);
    let slip = b.velocity_at(arm_b) - a.velocity_at(arm_a);
    let approach = slip.along(normal)?;
    let sliding = slip - approach;

    // How much the relative velocity changes for each unit of the push.
    let ease = 1.0 / a.mass + 1.0 / b.mass;
    let turning = |d: Disk| d.radius * d.radius / d.inertia();
    let ease_across = ease + turning(a) + turning(b);

    let push = approach * (-(1.0 + bounce) / ease) - sliding / ease_across;
    // The same push for both, in opposite directions.
    Some([a.push(arm_a, -push), b.push(arm_b, push)])
}
// ANCHOR_END: collide

fn main() -> Result<(), &'static str> {
    // ANCHOR: report
    let resting = Disk {
        mass: 2.0,
        radius: 0.10,
        center: Vector2::new(0.0, 0.0),
        velocity: Vector2::default(),
        rate: Bivector2::default(),
    };
    // The second disk comes from the left and touches the first one 30° off center.
    let moving = Disk {
        mass: 1.0,
        radius: 0.05,
        center: Vector2::new(-0.15 * 0.75_f64.sqrt(), 0.075),
        velocity: Vector2::new(2.0, 0.0),
        rate: Bivector2::default(),
    };
    let after = collide(moving, resting, 0.8).ok_or("the centers coincide")?;

    println!("                    before     after");
    let line = |name: &str, value: &dyn Fn(Disk) -> f64| {
        let [before, after] = [[moving, resting], after]
            .map(|disks| disks.map(value).iter().sum::<f64>());
        // Rounding before adding 0.0 removes the sign of a tiny negative number.
        let round = |x: f64| (x * 1e4).round() / 1e4 + 0.0;
        println!("{name:<16} {:9.4} {:9.4}", round(before), round(after));
    };
    line("momentum along e1", &|d| d.mass * d.velocity.x);
    line("momentum along e2", &|d| d.mass * d.velocity.y);
    line("X ∧ P           ", &|d| d.orbital().xy);
    line("spin            ", &|d| d.spin().xy);
    line("sum of both     ", &|d| (d.orbital() + d.spin()).xy);
    line("energy          ", &|d| d.energy());
    // ANCHOR_END: report
    Ok(())
}
