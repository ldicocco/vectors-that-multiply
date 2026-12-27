//! A rotor at work: it turns the part of a vector along its plane and leaves the rest.
//!
//! Run with: `cargo run --example rotor`
//!
//! Volume 1, Chapter 8. Left/right: the angle. Up/down: tilt the plane. Space: pause.

use std::f64::consts::TAU;

use bevy::prelude::*;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use viewer::{Caption, Draw, ViewerPlugin, colors};

const X: Vector3 = Vector3::new(1.3, -0.5, 1.0);

/// What the keys change.
#[derive(Resource)]
struct Turn {
    tilt: f64,
    angle: f64,
    running: bool,
}

impl Turn {
    /// The plane `e12`, tilted: a disc of radius 1.4.
    fn plane(&self) -> Bivector3 {
        Rotor3::exp(Bivector3::E23 * self.tilt).rotate_plane(Bivector3::E12 * 6.2)
    }

    /// The rotor for a part of the angle.
    fn rotor(&self, part: f64) -> Rotor3 {
        Rotor3::new(self.plane(), self.angle * part).unwrap_or(Rotor3::IDENTITY)
    }
}

fn main() {
    App::new()
        .add_plugins(ViewerPlugin {
            title: "A rotor",
            keys: "left/right: angle   up/down: tilt   space: pause",
        })
        .insert_resource(Turn {
            tilt: 0.3,
            angle: 0.0,
            running: true,
        })
        .add_systems(Update, (control, draw, describe).chain())
        .run();
}

fn control(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut turn: ResMut<Turn>) {
    let step = time.delta_secs_f64();
    let axis = |plus, minus| {
        f64::from(i8::from(keys.pressed(plus)) - i8::from(keys.pressed(minus)))
    };
    if keys.just_pressed(KeyCode::Space) {
        turn.running = !turn.running;
    }
    let steady = if turn.running { 0.6 } else { 0.0 };
    turn.angle += step * (steady + 1.5 * axis(KeyCode::ArrowRight, KeyCode::ArrowLeft));
    // Two full turns bring the rotor back, not one.
    turn.angle = turn.angle.rem_euclid(2.0 * TAU);
    turn.tilt += step * axis(KeyCode::ArrowUp, KeyCode::ArrowDown);
}

fn draw(turn: Res<Turn>, mut gizmos: Gizmos) {
    let plane = turn.plane();
    let image = turn.rotor(1.0).rotate(X);
    gizmos.frame_of_space(1.8);
    gizmos.bivector(plane, colors::BIVECTOR);
    gizmos.vector(X, colors::VECTOR.with_alpha(0.4));
    gizmos.vector(image, colors::VECTOR);
    let way = (0..=64).map(|i| turn.rotor(f64::from(i) / 64.0));
    gizmos.path(way.clone().map(|r| r.rotate(X)), colors::MOTION);
    if let Some(shadow) = X.along(plane) {
        gizmos.path(way.map(|r| r.rotate(shadow)), colors::MOTION);
        gizmos.path([Vector3::default(), shadow, X], colors::INK);
        let turned = turn.rotor(1.0).rotate(shadow);
        gizmos.path([Vector3::default(), turned, image], colors::INK);
    }
}

fn describe(turn: Res<Turn>, mut captions: Query<&mut Text, With<Caption>>) {
    for mut caption in &mut captions {
        caption.0 = format!(
            "angle  {:.0} degrees\nR      = {:.2}\nx      = {X:.2}  (pale)\nR x R~ = {:.2}",
            turn.angle.to_degrees(),
            turn.rotor(1.0),
            turn.rotor(1.0).rotate(X)
        );
    }
}
