// harness: run
//! A calibration board in front of a camera: points, lines and a vanishing point.
//!
//! Run with: `cargo run --example ch06_projection`

use bladeworks::camera::Camera;
use bladeworks::plane::Vector2;
use bladeworks::rigid::{Join, Meet, Motor, Point};
use bladeworks::space::{Bivector3, Rotor3, Vector3};

fn main() -> Result<(), &'static str> {
    let behind = "the board is in front of the camera";
    // ANCHOR: scene
    let camera = Camera {
        pose: Motor::IDENTITY,
        focal: 1000.0,
        middle: Vector2::new(640.0, 480.0),
    };
    // A board with squares of 30 mm, 0.5 m away and turned by 50° about its vertical
    // edge.
    let turn = Rotor3::exp(Bivector3::E31 * -50_f64.to_radians());
    let board = Motor::from_parts(turn, Vector3::new(-0.06, -0.06, 0.5));
    let corner = |column: i32, row: i32| {
        let place = Vector3::new(f64::from(column), f64::from(row), 0.0) * 0.03;
        board.apply(Point::from(place))
    };
    // ANCHOR_END: scene

    // ANCHOR: compare
    let matrix = camera.matrix();
    println!("corner    join and meet       matrix");
    for (column, row) in [(0, 0), (4, 0), (4, 3), (0, 3)] {
        let point = corner(column, row);
        let seen = camera.project(point).ok_or(behind)?;
        let p = point.position().ok_or("a corner is not at infinity")?;
        let [u, v, w] = matrix.map(|[a, b, c, d]| a * p.x + b * p.y + c * p.z + d);
        println!(
            "({column}, {row})   {:7.2} {:7.2}   {:7.2} {:7.2}",
            seen.x,
            seen.y,
            u / w,
            v / w
        );
    }
    // ANCHOR_END: compare

    // ANCHOR: vanishing
    // The direction of the rows is a point at infinity. It has an image like any other.
    let rows = board.apply(Point::direction(Vector3::E1));
    let vanishing = camera.project(rows).ok_or(behind)?;
    println!("\nthe rows vanish at {vanishing:.2}");
    // The images of two rows are lines in the image plane, and they meet in this point.
    let image_of_row = |row: i32| {
        let row = corner(0, row).join(corner(4, row));
        camera.image_plane().meet(row.join(camera.center()))
    };
    let [first, last] = [image_of_row(0), image_of_row(3)];
    println!("the two images meet: {}", first.vee(last).abs() < 1e-15);
    let on_both = |line: bladeworks::rigid::Line| {
        line.join(camera.shadow(rows)).normal.length() < 1e-12
    };
    println!("in this point:       {}", on_both(first) && on_both(last));
    // ANCHOR_END: vanishing

    // ANCHOR: behind
    let behind = Point::new(0.1, 0.0, -0.5);
    let shadow = camera.shadow(behind).position();
    println!("\na point behind the camera: {:?}", camera.project(behind));
    println!("join and meet alone:       {shadow:?}");
    // ANCHOR_END: behind
    Ok(())
}
