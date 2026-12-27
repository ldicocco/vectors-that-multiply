//! Two spheres, the circle in which they meet, and the sign that says whether they do.
//!
//! Run with: `cargo run --example spheres`
//!
//! Volume 1, Chapter 19. Left/right: the distance. Up/down: the second radius.
//! Space: pause.

use bevy::prelude::*;
use bladeworks::Multivector;
use bladeworks::algebra::Cga3;
use bladeworks::space::{Bivector3, Vector3};
use viewer::{Caption, Draw, ViewerPlugin, colors};

const RADIUS: f64 = 1.0;

/// The second sphere. The first one stands still.
#[derive(Resource)]
struct Second {
    distance: f64,
    radius: f64,
    time: f64,
    running: bool,
}

impl Second {
    fn center(&self) -> Vector3 {
        let direction = Vector3::new(0.9, 0.4, 0.2);
        direction * ((self.distance + 0.6 * self.time.sin()) / direction.length())
    }

    /// The circle in which the two spheres meet, as the outer product of both.
    fn circle(&self) -> Multivector<Cga3> {
        let first = Multivector::sphere([0.0; 3], RADIUS);
        first.wedge(Multivector::sphere(self.center(), self.radius))
    }
}

fn main() {
    App::new()
        .add_plugins(ViewerPlugin {
            title: "Two spheres",
            keys: "left/right: distance   up/down: radius   space: pause",
        })
        .insert_resource(Second {
            distance: 1.5,
            radius: 0.8,
            time: 0.0,
            running: true,
        })
        .add_systems(Update, (control, draw, describe).chain())
        .run();
}

fn control(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut second: ResMut<Second>,
) {
    let step = time.delta_secs_f64();
    let axis = |plus, minus| {
        f64::from(i8::from(keys.pressed(plus)) - i8::from(keys.pressed(minus)))
    };
    if keys.just_pressed(KeyCode::Space) {
        second.running = !second.running;
    }
    if second.running {
        second.time += step * 0.7;
    }
    let distance =
        second.distance + step * axis(KeyCode::ArrowRight, KeyCode::ArrowLeft);
    second.distance = distance.clamp(0.7, 3.0);
    let radius = second.radius + step * axis(KeyCode::ArrowUp, KeyCode::ArrowDown);
    second.radius = radius.clamp(0.1, 2.0);
}

fn draw(second: Res<Second>, mut gizmos: Gizmos) {
    let center = second.center();
    let mut sphere = |center: Vector3, radius: f64, color: Color| {
        for plane in [Bivector3::E12, Bivector3::E23, Bivector3::E31] {
            gizmos.circle_in(center, plane, radius, color);
        }
        // Some circles of latitude.
        for north in [-0.9, -0.45, 0.45, 0.9_f64] {
            let shift = Vector3::E3 * (radius * north.sin());
            let ring = radius * north.cos();
            let color = color.with_alpha(0.4);
            gizmos.circle_in(center + shift, Bivector3::E12, ring, color);
        }
    };
    sphere(Vector3::default(), RADIUS, colors::VECTOR.with_alpha(0.6));
    sphere(center, second.radius, colors::BIVECTOR.with_alpha(0.6));

    let circle = second.circle();
    if let (Some(middle), Some(square)) = (circle.center(), circle.radius_squared())
        && square > 0.0
    {
        // The circle lies across the line of the two centers.
        gizmos.circle_in(middle.into(), center.plane(), square.sqrt(), colors::MOTION);
    }
}

fn describe(second: Res<Second>, mut captions: Query<&mut Text, With<Caption>>) {
    let square = second.circle().radius_squared().unwrap_or_default();
    let verdict = if square > 0.0 {
        "a circle"
    } else {
        "they do not meet"
    };
    for mut caption in &mut captions {
        caption.0 = format!(
            "distance  {:.2}\nradii     {RADIUS:.2} and {:.2}\nradius squared of S1 ^ S2: {square:.2}, {verdict}",
            second.center().length(),
            second.radius
        );
    }
}
