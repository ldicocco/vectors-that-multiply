//! Drawing vectors and bivectors as lines.

use std::f64::consts::{PI, TAU};

use bevy::math::DVec3;
use bevy::prelude::*;
use bladeworks::space::{Bivector3, Vector3};

/// The colors of the book's figures.
pub mod colors {
    use bevy::prelude::Color;

    /// Vectors.
    pub const VECTOR: Color = Color::srgb_u8(0x1d, 0x4e, 0xd8);
    /// Bivectors.
    pub const BIVECTOR: Color = Color::srgb_u8(0x15, 0x80, 0x3d);
    /// Rotors and motions.
    pub const MOTION: Color = Color::srgb_u8(0xc2, 0x41, 0x0c);
    /// Everything else.
    pub const INK: Color = Color::srgb_u8(0x47, 0x55, 0x69);
    /// Axes and construction lines.
    pub const FAINT: Color = Color::srgb_u8(0xcb, 0xd5, 0xe1);
    /// The background.
    pub const PAPER: Color = Color::srgb_u8(0xfa, 0xfa, 0xf9);
}

/// The position in Bevy's world, where the second axis points up instead of the third.
///
/// Both frames are right-handed, so planes keep their sense of turning.
pub fn to_bevy(v: Vector3) -> Vec3 {
    DVec3::new(v.x, v.z, -v.y).as_vec3()
}

/// Two perpendicular unit vectors in a plane, the second a quarter turn ahead.
///
/// `None` if the bivector is zero.
fn frame(plane: Bivector3) -> Option<[Vector3; 2]> {
    let unit = plane.normalized()?;
    let first = [Vector3::E1, Vector3::E2, Vector3::E3]
        .into_iter()
        .filter_map(|e| e.along(unit))
        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))?
        .normalized()?;
    Some([first, first.contract(unit)])
}

/// Draws the objects of the algebra of space with Bevy's gizmos.
pub trait Draw {
    /// An arrow from the origin.
    fn vector(&mut self, vector: Vector3, color: Color);

    /// A disc with the bivector's plane and size; arrowheads show its sense of turning.
    fn bivector(&mut self, bivector: Bivector3, color: Color);

    /// A circle around any center, in a plane whose size does not matter.
    fn circle_in(
        &mut self,
        center: Vector3,
        plane: Bivector3,
        radius: f64,
        color: Color,
    );

    /// A line through all the points.
    fn path(&mut self, points: impl IntoIterator<Item = Vector3>, color: Color);

    /// The three axes.
    fn frame_of_space(&mut self, length: f64);
}

impl Draw for Gizmos<'_, '_> {
    fn vector(&mut self, vector: Vector3, color: Color) {
        self.arrow(Vec3::ZERO, to_bevy(vector), color)
            .with_tip_length(0.12);
    }

    fn bivector(&mut self, bivector: Bivector3, color: Color) {
        let Some([u, v]) = frame(bivector) else {
            return;
        };
        let radius = (bivector.area() / PI).sqrt();
        let at = |angle: f64, radius: f64| (u * angle.cos() + v * angle.sin()) * radius;

        let corners = 96;
        let turn = |i: i32| TAU * f64::from(i) / f64::from(corners);
        self.path((0..=corners).map(|i| at(turn(i), radius)), color);
        for i in (0..corners).step_by(4) {
            // Thin rays instead of a filled disc: what lies behind stays visible.
            let faint = color.with_alpha(0.25);
            self.path([at(turn(i), 0.0), at(turn(i), radius)], faint);
        }
        for i in (0..corners).step_by(32) {
            let tip = at(turn(i + 2), radius);
            self.path([at(turn(i), radius * 0.93), tip], color);
            self.path([at(turn(i), radius * 1.07), tip], color);
        }
    }

    fn circle_in(
        &mut self,
        center: Vector3,
        plane: Bivector3,
        radius: f64,
        color: Color,
    ) {
        let Some([u, v]) = frame(plane) else {
            return;
        };
        let angles = (0..=96).map(|i| TAU * f64::from(i) / 96.0);
        let point = |angle: f64| center + (u * angle.cos() + v * angle.sin()) * radius;
        self.path(angles.map(point), color);
    }

    fn path(&mut self, points: impl IntoIterator<Item = Vector3>, color: Color) {
        self.linestrip(points.into_iter().map(to_bevy), color);
    }

    fn frame_of_space(&mut self, length: f64) {
        for axis in [Vector3::E1, Vector3::E2, Vector3::E3] {
            self.vector(axis * length, colors::FAINT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bladeworks::assert_close;
    use bladeworks::random::Random;

    #[test]
    fn both_worlds_are_right_handed() {
        let [x, y, z] = [Vector3::E1, Vector3::E2, Vector3::E3].map(to_bevy);
        assert_eq!(x.cross(y), z);
    }

    #[test]
    fn the_frame_of_a_plane_spans_that_plane() {
        let mut random = Random::new(31);
        for _ in 0..100 {
            let plane = random.vector3().plane();
            let [u, v] = frame(plane).expect("not zero");
            assert_close!(u.dot(v), 0.0);
            assert_close!(u.wedge(v) * plane.area(), plane);
        }
        assert!(frame(Bivector3::default()).is_none());
    }
}
