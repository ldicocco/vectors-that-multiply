// harness: run
//! Is the camera's mounting known well enough? Photos that were held back can tell.
//!
//! Run with: `cargo run --example ch16_calibration`

use bladeworks::adjust::minimize;
use bladeworks::random::Random;
use bladeworks::rigid::Motor;
use volume_4::cell::world::World;
use volume_4::cell::{Cell, Photo, camera};
use volume_4::workshop::arm;

// ANCHOR: miss
/// How far the marks in the photos are from where they are expected, in pixels.
fn miss(photos: &[Photo], angles: &[[f64; 6]], mounting: Motor, board: Motor) -> f64 {
    let (mut sum, mut count) = (0.0, 0.0);
    for (photo, &angles) in photos.iter().zip(angles) {
        let camera = camera(arm().pose(angles) * mounting);
        for &(mark, pixel) in &photo.marks {
            if let Some(expected) = camera.project(board.place(mark).into()) {
                sum += (pixel - expected).length_squared() / 2.0;
                count += 1.0;
            }
        }
    }
    f64::sqrt(sum / count)
}
// ANCHOR_END: miss

fn main() -> Result<(), &'static str> {
    // ANCHOR: calibrate
    println!("typical errors in pixels:");
    println!("largest tilt   own photos   held back   held back, with the truth");
    for tilt in [2.0, 5.0, 15.0, 35.0] {
        let mut random = Random::new(17);
        let world = World::new(&mut random);
        let photos = world.of_board(f64::to_radians(tilt), 0.0, &mut random);
        let (found, _) = minimize(Cell::expected(&photos, None)).ok_or("no start")?;
        // Photos from other directions, which the calibration does not know.
        let others = world.of_board(0.6, 0.26, &mut random);
        let reported: Vec<[f64; 6]> = others.iter().map(|p| p.reported).collect();
        let [mounting, board] = [found.hand_from_camera, found.table_from_board];
        let own = miss(&photos, &found.angles, mounting, board);
        let held_back = miss(&others, &reported, mounting, board);
        let [mounting, board] = [world.hand_from_camera, world.table_from_board];
        let best = miss(&others, &reported, mounting, board);
        println!("{tilt:11.0}°   {own:10.2}   {held_back:9.2}   {best:25.2}");
    }
    // ANCHOR_END: calibrate
    Ok(())
}
