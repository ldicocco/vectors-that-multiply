//! A free body that turns about its middle axis flips over, again and again.
//!
//! Run with: `cargo run --example racket`
//!
//! Volume 2, Chapter 11. Keys 1, 2, 3: start in the plane of the smallest, the middle
//! or the largest moment of inertia. Space: pause.

use std::collections::VecDeque;

use bevy::prelude::*;
use bladeworks::mechanics::{Inertia, RigidBody};
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use viewer::{Caption, Draw, ViewerPlugin, colors};

const INERTIA: Inertia = Inertia {
    yz: 1.0,
    zx: 2.0,
    xy: 3.0,
};
/// Half the edges of a box with these moments, up to a common factor.
const HALF: Vector3 = Vector3::new(1.2, 0.85, 0.12);
const STEP: f64 = 0.005;
const TRAIL: usize = 600;

#[derive(Resource)]
struct Racket {
    body: RigidBody,
    /// Where the tip of the middle axis has been.
    trail: VecDeque<Vector3>,
    /// Time that has passed but is not simulated yet.
    debt: f64,
    running: bool,
}

impl Racket {
    fn new(rate: Bivector3) -> Self {
        Self {
            body: RigidBody {
                inertia: INERTIA,
                attitude: Rotor3::IDENTITY,
                momentum: INERTIA.momentum(rate),
            },
            trail: VecDeque::with_capacity(TRAIL),
            debt: 0.0,
            running: true,
        }
    }

    fn tip(&self) -> Vector3 {
        self.body.attitude.rotate(Vector3::E2 * 1.5)
    }
}

fn main() {
    App::new()
        .add_plugins(ViewerPlugin {
            title: "The racket that flips",
            keys: "1, 2, 3: smallest, middle, largest moment   space: pause",
        })
        .insert_resource(Racket::new(Bivector3::new(0.02, 1.0, 0.0)))
        .add_systems(Update, (control, simulate, draw, describe).chain())
        .run();
}

fn control(keys: Res<ButtonInput<KeyCode>>, mut racket: ResMut<Racket>) {
    let starts = [
        (KeyCode::Digit1, Bivector3::new(1.0, 0.02, 0.0)),
        (KeyCode::Digit2, Bivector3::new(0.02, 1.0, 0.0)),
        (KeyCode::Digit3, Bivector3::new(0.02, 0.0, 1.0)),
    ];
    for (key, rate) in starts {
        if keys.just_pressed(key) {
            *racket = Racket::new(rate);
        }
    }
    if keys.just_pressed(KeyCode::Space) {
        racket.running = !racket.running;
    }
}

fn simulate(time: Res<Time>, mut racket: ResMut<Racket>) {
    if !racket.running {
        return;
    }
    // Three units of time per second, in steps of a fixed size.
    racket.debt += 3.0 * time.delta_secs_f64().min(0.1);
    while racket.debt >= STEP {
        racket.debt -= STEP;
        racket.body = racket.body.free_step(STEP);
    }
    let tip = racket.tip();
    racket.trail.push_back(tip);
    if racket.trail.len() > TRAIL {
        racket.trail.pop_front();
    }
}

fn draw(racket: Res<Racket>, mut gizmos: Gizmos) {
    let corner = |x: f64, y: f64, z: f64| {
        let corner = Vector3::new(x * HALF.x, y * HALF.y, z * HALF.z);
        racket.body.attitude.rotate(corner)
    };
    let sides = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for z in [-1.0, 1.0] {
        let around = sides.iter().chain(&sides[..1]);
        gizmos.path(around.map(|&(x, y)| corner(x, y, z)), colors::INK);
    }
    for (x, y) in sides {
        gizmos.path([corner(x, y, -1.0), corner(x, y, 1.0)], colors::INK);
    }
    gizmos.vector(racket.tip(), colors::VECTOR);
    gizmos.path(racket.trail.iter().copied(), colors::MOTION);
    // The angular momentum: the only thing that stands still.
    gizmos.bivector(racket.body.space_momentum() * 2.5, colors::BIVECTOR);
}

fn describe(racket: Res<Racket>, mut captions: Query<&mut Text, With<Caption>>) {
    for mut caption in &mut captions {
        caption.0 = format!(
            "rate in the body    {:.2}\nmomentum in space   {:.2}\nenergy              {:.4}",
            racket.body.rate(),
            racket.body.space_momentum(),
            racket.body.energy()
        );
    }
}
