//! The figures of Volume 1, Part II: space, seen by a fixed camera.

use std::f64::consts::{FRAC_PI_2, TAU};

use bladeworks::plane::Vector2;
use bladeworks::space::{Bivector3, Rotor3, Vector3};

use crate::canvas::{Anchor, Canvas, Color};
use crate::plane_figures::v;

/// A camera that looks at the origin from the front, the right and above.
pub struct Camera(Rotor3);

impl Camera {
    pub fn new() -> Self {
        let turn = |plane, degrees: f64| {
            Rotor3::new(plane, degrees.to_radians()).expect("the plane is not zero")
        };
        // Turn the scene about the vertical e3, then tip it toward the viewer.
        Self(turn(Bivector3::E23, -68.0) * turn(Bivector3::E12, -115.0))
    }

    pub fn see(&self, point: Vector3) -> Vector2 {
        let Vector3 { x, y, .. } = self.0.rotate(point);
        Vector2::new(x, y)
    }

    /// Does the point lie in front of the origin, or behind it?
    pub fn is_in_front(&self, point: Vector3) -> bool {
        self.0.rotate(point).z > 0.0
    }
}

pub fn s(x: f64, y: f64, z: f64) -> Vector3 {
    Vector3::new(x, y, z)
}

/// A circle in a plane, as points around the origin.
pub fn circle(
    plane: Bivector3,
    start: Vector3,
    turn: f64,
) -> impl Iterator<Item = Vector3> {
    (0..=64).filter_map(move |i| {
        let angle = turn * f64::from(i) / 64.0;
        Some(Rotor3::new(plane, angle)?.rotate(start))
    })
}

/// A disk with a circulating arrow: the picture of a bivector.
pub fn disk(
    c: &mut Canvas,
    camera: &Camera,
    center: Vector3,
    plane: Bivector3,
    radius: f64,
) {
    let normal = plane.dual();
    let seed = if normal.cross(Vector3::E3).length() > 1e-6 {
        normal.cross(Vector3::E3)
    } else {
        Vector3::E1
    };
    let start = seed.normalized().unwrap_or(Vector3::E1) * radius;
    c.area(
        circle(plane, start, TAU).map(|p| camera.see(center + p)),
        Color::Bivector,
    );
    let path: Vec<_> = circle(plane, start * 0.62, 1.55 * FRAC_PI_2 * 2.0)
        .map(|p| camera.see(center + p))
        .collect();
    c.curve(path.iter().copied(), Color::Bivector);
    if let [.., before, last] = path[..] {
        let step = (last - before).normalized().unwrap_or(Vector2::E1);
        c.arrow(last, last + step * 0.16, Color::Bivector);
    }
}

pub fn basis_planes() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -1.5), v(5.6, 4.1), 64.0);
    let camera = Camera::new();
    let quarter = 0.95;
    let planes = [
        (Vector3::E1, Vector3::E2, "𝐞₁₂"),
        (Vector3::E2, Vector3::E3, "𝐞₂₃"),
        (Vector3::E3, Vector3::E1, "𝐞₃₁"),
    ];
    for (a, b, name) in planes {
        let (a, b) = (a * quarter, b * quarter);
        let corners = [Vector3::default(), a, a + b, b].map(|p| camera.see(p));
        c.area(corners, Color::Bivector);
        c.label(
            camera.see((a + b) * 0.55),
            name,
            Anchor::Center,
            Color::Bivector,
        );
    }
    for (e, name) in [
        (Vector3::E1, "𝐞₁"),
        (Vector3::E2, "𝐞₂"),
        (Vector3::E3, "𝐞₃"),
    ] {
        c.arrow(
            camera.see(Vector3::default()),
            camera.see(e * 2.0),
            Color::Vector,
        );
        c.label(camera.see(e * 2.2), name, Anchor::Center, Color::Vector);
    }
    c
}

pub fn wheel_and_mirror() -> Canvas {
    let mut c = Canvas::new(v(-3.4, -1.75), v(6.8, 4.1), 60.0);
    let camera = Camera::new();
    let center = s(0.0, 1.9, 0.0);
    let mirror = Vector3::E2;
    let glass = [
        s(-1.0, 0.0, -0.9),
        s(1.0, 0.0, -0.9),
        s(1.0, 0.0, 1.3),
        s(-1.0, 0.0, 1.3),
    ];
    let image = |x: Vector3| x.reflect(mirror).expect("a unit normal");
    let plane = Bivector3::E12;
    let seen = plane.reflect(mirror).expect("a unit normal");

    disk(&mut c, &camera, image(center), seen, 0.8);
    c.area(glass.map(|p| camera.see(p)), Color::Neutral);
    disk(&mut c, &camera, center, plane, 0.8);
    for (at, plane, title) in [(center, plane, "wheel"), (image(center), seen, "image")]
    {
        let tip = at + plane.dual() * 1.2;
        c.arrow(camera.see(at), camera.see(tip), Color::Motion);
        c.label(
            camera.see(at + s(0.0, 0.0, -1.35)),
            title,
            Anchor::Center,
            Color::Neutral,
        );
    }
    c.label(
        camera.see(s(0.0, 0.0, 1.65)),
        "mirror",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(
        camera.see(center + s(0.0, 0.2, 1.1)),
        "𝐚 × 𝐛",
        Anchor::Left,
        Color::Motion,
    );
    c
}

pub fn rotor() -> Canvas {
    let mut c = Canvas::new(v(-2.5, -1.2), v(5.2, 4.0), 72.0);
    let camera = Camera::new();
    let origin = Vector3::default();
    let plane = Bivector3::E12;
    let x = s(1.55, -0.35, 1.35);
    let angle = 1.9;
    let rotor = Rotor3::new(plane, angle).expect("not zero");
    let (along, across) = (
        x.along(plane).expect("not zero"),
        x.across(plane).expect("not zero"),
    );
    let turned = rotor.rotate(x);
    let see = |p: Vector3| camera.see(p);

    c.area(
        circle(plane, Vector3::E1 * 1.9, TAU).map(see),
        Color::Bivector,
    );
    c.curve(circle(plane, along, angle).map(see), Color::Motion);
    c.curve(
        circle(plane, along, angle).map(|p| see(p + across)),
        Color::Motion,
    );
    for (vector, foot) in [(x, along), (turned, rotor.rotate(along))] {
        c.dashed(see(vector), see(foot), Color::Neutral);
        c.arrow(see(origin), see(foot), Color::Faint);
        c.arrow(see(origin), see(vector), Color::Vector);
    }
    c.arrow(see(origin), see(across), Color::Neutral);
    c.label(see(x) + v(-0.1, 0.15), "𝐱", Anchor::Right, Color::Vector);
    c.label(
        see(turned) + v(0.1, 0.15),
        "R𝐱R̃",
        Anchor::Left,
        Color::Vector,
    );
    c.label(
        see(across) + v(0.0, 0.18),
        "across",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(
        see(along) + v(-0.12, -0.05),
        "along",
        Anchor::Right,
        Color::Neutral,
    );
    c.label(
        see(s(-1.2, 0.75, 0.0)),
        "B",
        Anchor::Center,
        Color::Bivector,
    );
    c.label(see(s(0.85, 0.85, 0.0)), "θ", Anchor::Center, Color::Motion);
    c
}
