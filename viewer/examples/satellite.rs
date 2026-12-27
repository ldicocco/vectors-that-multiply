//! A satellite passes over a river delta, and its camera follows.
//!
//! Run with: `cargo run --example satellite`
//!
//! Volume 1, Chapter 23. Left/right: the time. Up/down: the height. Space: pause.

use std::f64::consts::{PI, TAU};

use bevy::prelude::*;
use bladeworks::orbit::{Orbit, State, aim};
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use viewer::{Caption, Draw, ViewerPlugin, colors};

/// In km³/s², km and s, as in the example `ch23_satellite`.
const GRAVITY: f64 = 398_600.4;
const EARTH: f64 = 6371.0;
const EARTH_TURN: f64 = 86_164.1;
/// Units of the view per kilometer.
const SCALE: f64 = 1.3 / EARTH;

#[derive(Resource)]
struct Flight {
    time: f64,
    height: f64,
    running: bool,
}

impl Flight {
    fn orbit(&self) -> Option<Orbit> {
        let tilt = Rotor3::exp(Bivector3::E23 * 51.6_f64.to_radians());
        let turn = Rotor3::exp(Bivector3::E12 * 7_f64.to_radians());
        Orbit::new(turn * tilt, EARTH + self.height, 0.0, GRAVITY)
    }

    /// A place on the turning Earth, in degrees north and east.
    fn site(&self, north: f64, east: f64) -> Vector3 {
        let turned = east.to_radians() + TAU * self.time / EARTH_TURN;
        let north = north.to_radians();
        let turn = Rotor3::exp(Bivector3::E12 * turned);
        let lift = Rotor3::exp(Bivector3::E31 * -north);
        (turn * lift).rotate(EARTH * Vector3::E1)
    }

    fn delta(&self) -> Vector3 {
        self.site(31.0, 31.0)
    }
}

/// Does a satellite stand above the horizon of a place?
fn sees(satellite: Vector3, place: Vector3) -> bool {
    (satellite - place).dot(place) > 0.0
}

fn main() {
    App::new()
        .add_plugins(ViewerPlugin {
            title: "A satellite",
            keys: "left/right: time   up/down: height   space: pause",
        })
        .insert_resource(Flight {
            time: 380.0,
            height: 400.0,
            running: true,
        })
        .add_systems(Update, (control, draw, describe).chain())
        .run();
}

fn control(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut flight: ResMut<Flight>,
) {
    let step = time.delta_secs_f64();
    let axis = |plus, minus| {
        f64::from(i8::from(keys.pressed(plus)) - i8::from(keys.pressed(minus)))
    };
    if keys.just_pressed(KeyCode::Space) {
        flight.running = !flight.running;
    }
    // One second of the view is a minute of the flight.
    let steady = if flight.running { 60.0 } else { 0.0 };
    flight.time +=
        step * (steady + 300.0 * axis(KeyCode::ArrowRight, KeyCode::ArrowLeft));
    let height =
        flight.height + 1500.0 * step * axis(KeyCode::ArrowUp, KeyCode::ArrowDown);
    flight.height = height.clamp(200.0, 8000.0);
}

fn draw(flight: Res<Flight>, mut gizmos: Gizmos) {
    // The Earth: circles of latitude, and of longitude that turn with it.
    for north in (-75..=75).step_by(15).map(f64::from) {
        let (height, radius) = north.to_radians().sin_cos();
        let center = Vector3::E3 * (EARTH * SCALE * height);
        let radius = EARTH * SCALE * radius;
        gizmos.circle_in(center, Bivector3::E12, radius, colors::FAINT);
    }
    for east in (0..180).step_by(30).map(f64::from) {
        let on_equator = flight.site(0.0, east);
        let plane = on_equator.wedge(Vector3::E3);
        gizmos.circle_in(Vector3::default(), plane, EARTH * SCALE, colors::FAINT);
    }
    gizmos.vector(Vector3::E3 * 1.8, colors::INK);

    let Some(orbit) = flight.orbit() else {
        return;
    };
    let radius = (EARTH + flight.height) * SCALE;
    gizmos.bivector(orbit.plane() * (PI * radius * radius), colors::BIVECTOR);

    let Some(State { position, velocity }) = orbit.at(flight.time) else {
        return;
    };
    let satellite = position * SCALE;
    let forward = velocity.normalized().unwrap_or_default() * 0.35;
    gizmos.path([satellite, satellite + forward], colors::VECTOR);

    // The frame of the camera: along the line of sight, and the edge of the picture.
    let delta = flight.delta();
    if let Some(attitude) = aim(delta - position, velocity) {
        let half = 0.04;
        let corners = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
        ];
        let picture = corners.map(|(up, side)| {
            let corner = Vector3::new(0.12, half * up, half * side);
            satellite + attitude.rotate(corner)
        });
        gizmos.path(picture, colors::VECTOR);
        for corner in &picture[1..] {
            gizmos.path([satellite, *corner], colors::VECTOR);
        }
    }
    for (place, color) in [
        (delta, colors::MOTION),
        (flight.site(40.6, 16.7), colors::BIVECTOR),
    ] {
        let mark = place * SCALE;
        gizmos.circle_in(mark, place.plane(), 0.03, color);
        if sees(position, place) {
            gizmos.path([satellite, mark], color);
        }
    }
}

fn describe(flight: Res<Flight>, mut captions: Query<&mut Text, With<Caption>>) {
    let position = flight.orbit().and_then(|orbit| orbit.at(flight.time));
    let Some(State { position, .. }) = position else {
        return;
    };
    let delta = flight.delta();
    let contact = |place| {
        if sees(position, place) {
            "in sight"
        } else {
            "below the horizon"
        }
    };
    for mut caption in &mut captions {
        caption.0 = format!(
            "time     {:.0} s, height {:.0} km\ndelta    {:.0} km away, {}\nstation  {}",
            flight.time,
            flight.height,
            (delta - position).length(),
            contact(delta),
            contact(flight.site(40.6, 16.7))
        );
    }
}
