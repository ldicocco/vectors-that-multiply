//! A long satellite in the gradient of gravity: it swings, or it tumbles.
//!
//! Run with: `cargo run --example tumble`
//!
//! Volume 2, Chapter 20. Left/right: the rate of pitch. Up/down: the rate of tilt.
//! Space: release again.

use std::f64::consts::TAU;

use bevy::prelude::*;
use bladeworks::mechanics::Inertia;
use bladeworks::satellite::Satellite;
use bladeworks::space::{Bivector3, Vector3};
use viewer::{Caption, Draw, ViewerPlugin, colors};

const INERTIA: Inertia = Inertia {
    yz: 0.2,
    zx: 1.0,
    xy: 1.1,
};
/// The budget that the long axis needs to become horizontal.
const THRESHOLD: f64 = 1.5 * INERTIA.zx - 0.5 * INERTIA.xy;
const STEP: f64 = TAU / 400.0;
const RADIUS: f64 = 2.0;
const LENGTH: f64 = 0.45;

#[derive(Resource)]
struct Flight {
    /// Pitch and tilt at the release, in units of the rate of the orbit.
    pitch: f64,
    tilt: f64,
    satellite: Satellite,
    /// Has the long axis been horizontal since the release?
    tumbled: bool,
    /// Time that has passed but is not simulated yet.
    debt: f64,
}

impl Flight {
    fn new(pitch: f64, tilt: f64) -> Self {
        let rate = Bivector3::new(0.0, -tilt, pitch);
        Self {
            pitch,
            tilt,
            satellite: Satellite::released(INERTIA, 1.0, rate),
            tumbled: false,
            debt: 0.0,
        }
    }
}

fn main() {
    App::new()
        .add_plugins(ViewerPlugin {
            title: "Does it tumble?",
            keys: "left/right: pitch   up/down: tilt   space: release again",
        })
        .insert_resource(Flight::new(1.2, 0.6))
        .add_systems(Update, (control, simulate, draw, describe).chain())
        .run();
}

fn control(keys: Res<ButtonInput<KeyCode>>, mut flight: ResMut<Flight>) {
    let (pitch, tilt) = (flight.pitch, flight.tilt);
    let releases = [
        (KeyCode::ArrowRight, pitch + 0.1, tilt),
        (KeyCode::ArrowLeft, pitch - 0.1, tilt),
        (KeyCode::ArrowUp, pitch, tilt + 0.1),
        (KeyCode::ArrowDown, pitch, tilt - 0.1),
        (KeyCode::Space, pitch, tilt),
    ];
    for (key, pitch, tilt) in releases {
        if keys.just_pressed(key) {
            *flight = Flight::new(pitch, tilt);
        }
    }
}

fn simulate(time: Res<Time>, mut flight: ResMut<Flight>) {
    // One orbit in about eight seconds, in steps of a fixed size.
    flight.debt += 0.8 * time.delta_secs_f64().min(0.1);
    while flight.debt >= STEP {
        flight.debt -= STEP;
        flight.satellite = flight.satellite.step(STEP);
        flight.tumbled |= flight.satellite.uprightness() < 0.0;
    }
}

fn draw(flight: Res<Flight>, mut gizmos: Gizmos) {
    let satellite = flight.satellite;
    let center = Vector3::default();
    gizmos.circle_in(center, Bivector3::E12, RADIUS, colors::FAINT);
    for plane in [Bivector3::E12, Bivector3::E23, Bivector3::E31] {
        gizmos.circle_in(center, plane, 0.7, colors::FAINT);
    }

    // The vertical is the axis of the horizon.
    let place = satellite.horizon().dual() * RADIUS;
    gizmos.path([center, place], colors::FAINT);
    let corner = |x: f64, y: f64, z: f64| {
        let corner = Vector3::new(x * LENGTH, y * 0.07, z * 0.04);
        place + satellite.body.attitude.rotate(corner)
    };
    let sides = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for x in [-1.0, 1.0] {
        let around = sides.iter().chain(&sides[..1]);
        gizmos.path(around.map(|&(y, z)| corner(x, y, z)), colors::INK);
    }
    for (y, z) in sides {
        gizmos.path([corner(-1.0, y, z), corner(1.0, y, z)], colors::INK);
    }
    // The end that pointed away from the Earth at the release.
    let end = corner(1.0, 0.0, 0.0);
    gizmos.circle_in(end, satellite.horizon(), 0.06, colors::VECTOR);
    gizmos.circle_in(place, satellite.horizon(), 0.3, colors::BIVECTOR);
}

fn describe(flight: Res<Flight>, mut captions: Query<&mut Text, With<Caption>>) {
    let budget = flight.satellite.budget();
    let promise = if budget < THRESHOLD {
        "cannot tumble"
    } else {
        "may tumble"
    };
    let history = if flight.tumbled {
        "has tumbled"
    } else {
        "has not tumbled"
    };
    for mut caption in &mut captions {
        caption.0 = format!(
            "released with pitch {:.1}, tilt {:.1}\nbudget   {:.3} of {:.3}: {}\norbits   {:.1}: {}",
            flight.pitch,
            flight.tilt,
            budget,
            THRESHOLD,
            promise,
            flight.satellite.time / TAU,
            history
        );
    }
}
