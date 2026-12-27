//! Two poses of a plate, and the screw that leads from one to the other.
//!
//! Run with: `cargo run --example screw`
//!
//! Volume 1, Chapter 18. Left/right: the angle. Up/down: the slide. Space: pause.

use bevy::prelude::*;
use bladeworks::algebra::Pga3;
use bladeworks::pga3::Screw;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use bladeworks::{Multivector, Versor};
use viewer::{Caption, Draw, ViewerPlugin, colors};

type Point = Multivector<Pga3>;
type Motor = Versor<Pga3>;

/// The corners of the plate in its first pose, as a closed path.
const PLATE: [Vector3; 5] = [
    Vector3::new(-0.4, -0.3, 0.0),
    Vector3::new(0.4, -0.3, 0.0),
    Vector3::new(0.4, 0.3, 0.0),
    Vector3::new(-0.4, 0.3, 0.0),
    Vector3::new(-0.4, -0.3, 0.0),
];

/// The place of the second pose, without its height.
const PLACE: Vector3 = Vector3::new(1.7, 0.6, 0.0);

/// The second pose, which the keys change, and how far the plate has come.
#[derive(Resource)]
struct Journey {
    angle: f64,
    height: f64,
    time: f64,
    running: bool,
}

impl Journey {
    fn turn(&self, part: f64) -> Rotor3 {
        Rotor3::exp((Bivector3::E12 + Bivector3::E23 * 0.3) * (self.angle * part))
    }

    fn shift(&self, part: f64) -> Vector3 {
        (PLACE + Vector3::E3 * self.height) * part
    }

    fn target(&self) -> Motor {
        Motor::translation(self.shift(1.0)) * Motor::from(self.turn(1.0))
    }

    /// Forward and back again, from 0 to 1.
    fn part(&self) -> f64 {
        0.5 - 0.5 * (self.time * 0.8).cos()
    }

    /// A corner of the plate, moved along the screw.
    fn along_the_screw(&self, part: f64, corner: Vector3) -> Option<Vector3> {
        let motor = Motor::identity().interpolate(self.target(), part)?;
        let place = motor.apply(Point::point(corner)).position()?;
        Some(place.into())
    }
}

fn main() {
    App::new()
        .add_plugins(ViewerPlugin {
            title: "A screw",
            keys: "left/right: angle   up/down: height   space: pause",
        })
        .insert_resource(Journey {
            angle: 2.4,
            height: 1.0,
            time: 0.0,
            running: true,
        })
        .add_systems(Update, (control, draw, describe).chain())
        .run();
}

fn control(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut journey: ResMut<Journey>,
) {
    let step = time.delta_secs_f64();
    let axis = |plus, minus| {
        f64::from(i8::from(keys.pressed(plus)) - i8::from(keys.pressed(minus)))
    };
    if keys.just_pressed(KeyCode::Space) {
        journey.running = !journey.running;
    }
    if journey.running {
        journey.time += step;
    }
    // Beyond half a turn, the way in the other direction is shorter.
    let angle = journey.angle + step * axis(KeyCode::ArrowRight, KeyCode::ArrowLeft);
    journey.angle = angle.clamp(-2.9, 2.9);
    journey.height += step * axis(KeyCode::ArrowUp, KeyCode::ArrowDown);
}

fn draw(journey: Res<Journey>, mut gizmos: Gizmos) {
    gizmos.frame_of_space(1.0);
    let place = |part, corner| journey.along_the_screw(part, corner);
    let mut plate = |part, color| {
        gizmos.path(
            PLATE.iter().filter_map(|&corner| place(part, corner)),
            color,
        );
    };
    plate(0.0, colors::VECTOR.with_alpha(0.4));
    plate(1.0, colors::VECTOR.with_alpha(0.4));
    plate(journey.part(), colors::VECTOR);

    let parts = || (0..=64).map(|i| f64::from(i) / 64.0);
    // The way of the middle: along the screw, and with a separate shift.
    let screw = parts().filter_map(|part| place(part, Vector3::default()));
    gizmos.path(screw, colors::MOTION);
    gizmos.path(parts().map(|part| journey.shift(part)), colors::INK);

    if let Some((foot, direction)) = axis(&journey) {
        let [below, above] = [-1.5, 2.5].map(|s| foot + direction * s);
        gizmos.path([below, above], colors::BIVECTOR);
    }
}

/// A point of the screw's axis near the origin, and the direction of the axis.
fn axis(journey: &Journey) -> Option<(Vector3, Vector3)> {
    let axis = Screw::of(journey.target())?.axis;
    let foot = Point::point([0.0; 3]).onto(axis)?.position()?;
    // Where the axis crosses the plane at infinity lies its direction.
    let far = Point::plane(0.0, 0.0, 0.0, 1.0).wedge(axis);
    let [x, y, z] = (Point::point([0.0; 3]) + far).position()?;
    let direction = Vector3::new(x, y, z).normalized()?;
    // The right one of the two directions is the one along which the slide counts.
    let line = Point::point([0.0; 3]).vee(Point::direction(direction));
    let same = -line.scalar_product(axis);
    Some((foot.into(), direction * same.signum()))
}

fn describe(journey: Res<Journey>, mut captions: Query<&mut Text, With<Caption>>) {
    for mut caption in &mut captions {
        caption.0 = match Screw::of(journey.target()) {
            Some(Screw { angle, slide, .. }) => format!(
                "turn   {:.0} degrees\nslide  {slide:.2}\n\
                 red: along the screw   gray: turn and shift separately",
                angle.to_degrees()
            ),
            None => "a pure translation: no axis".to_owned(),
        };
    }
}
