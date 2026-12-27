//! A camera that orbits the origin, turned by a rotor of the library itself.

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

use crate::to_bevy;

/// The camera's place: turned by a rotor, at a distance from the origin.
#[derive(Component)]
pub struct Orbit {
    /// Turns the camera from its place in front of the scene, on `-e2`.
    pub attitude: Rotor3,
    /// The distance from the origin.
    pub distance: f64,
}

impl Default for Orbit {
    fn default() -> Self {
        let around = Rotor3::exp(Bivector3::E12 * 0.55);
        let above = Rotor3::exp(Bivector3::E23 * -0.35);
        Self {
            attitude: around * above,
            distance: 5.0,
        }
    }
}

impl Orbit {
    /// Turns the camera around the vertical axis, and up or down.
    fn drag(&mut self, around: f64, above: f64) {
        // The first turn is given in the directions of space, so it stands on the
        // left; the second in the camera's own directions, on the right.
        self.attitude = Rotor3::exp(Bivector3::E12 * around)
            * self.attitude
            * Rotor3::exp(Bivector3::E23 * above);
    }

    fn transform(&self) -> Transform {
        let place = self.attitude.rotate(-Vector3::E2 * self.distance);
        let up = self.attitude.rotate(Vector3::E3);
        Transform::from_translation(to_bevy(place)).looking_at(Vec3::ZERO, to_bevy(up))
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands| {
        let orbit = Orbit::default();
        commands.spawn((Camera3d::default(), orbit.transform(), orbit));
    })
    .add_systems(Update, orbit_with_the_mouse);
}

fn orbit_with_the_mouse(
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    for (mut orbit, mut transform) in &mut cameras {
        if buttons.pressed(MouseButton::Left) {
            let drag = motion.delta.as_dvec2() * 0.005;
            orbit.drag(-drag.x, -drag.y);
        }
        let zoom = f64::from(scroll.delta.y) * -0.05;
        orbit.distance = (orbit.distance * zoom.exp()).clamp(2.0, 30.0);
        *transform = orbit.transform();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_never_tilts_the_horizon() {
        let mut orbit = Orbit::default();
        for i in 0..200 {
            orbit.drag(0.03, 0.01 * f64::from(i % 3 - 1));
        }
        // The camera's own first direction stays level.
        assert!(orbit.attitude.rotate(Vector3::E1).z.abs() < 1e-9);
    }
}
