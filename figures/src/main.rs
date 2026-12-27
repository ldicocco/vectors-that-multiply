//! Draws the geometric figures of the book with the library the book builds.
//!
//! Run with `cargo run` in `figures/`, or `python3 tools/build_book.py figures`.

mod action_figures;
mod affine_figures;
mod calculus_figures;
mod canvas;
mod geometry_figures;
mod mechanics_figures;
mod newton_figures;
mod plane_figures;
mod space_figures;

use std::path::Path;
use std::{fs, io};

use canvas::Canvas;

/// The volume, the file name and the function that draws the figure.
type Figure = (u32, &'static str, fn() -> Canvas);

const FIGURES: &[Figure] = &[
    (1, "ch01-sum-and-product", plane_figures::sum_and_product),
    (1, "ch02-ferry", plane_figures::ferry),
    (1, "ch03-orientation", plane_figures::orientation),
    (1, "ch03-kepler", plane_figures::kepler),
    (1, "ch04-along-across", plane_figures::along_and_across),
    (1, "ch05-circular", plane_figures::circular),
    (1, "ch06-two-mirrors", plane_figures::two_mirrors),
    (1, "ch07-basis-planes", space_figures::basis_planes),
    (1, "ch07-wheel-and-mirror", space_figures::wheel_and_mirror),
    (1, "ch08-rotor", space_figures::rotor),
    (1, "ch11-three-circles", plane_figures::three_circles),
    (1, "ch14-meet", geometry_figures::meet),
    (1, "ch14-reciprocal", geometry_figures::reciprocal),
    (
        1,
        "ch15-square-and-circle",
        geometry_figures::square_and_circle,
    ),
    (1, "ch15-normals", geometry_figures::normals),
    (
        1,
        "ch16-parallel-mirrors",
        geometry_figures::parallel_mirrors,
    ),
    (1, "ch16-corner", geometry_figures::corner),
    (1, "ch17-cross-and-join", affine_figures::cross_and_join),
    (1, "ch17-center", affine_figures::center),
    (1, "ch17-bearings", affine_figures::bearings),
    (1, "ch18-screw", affine_figures::screw),
    (1, "ch19-paraboloid", affine_figures::paraboloid),
    (1, "ch19-inversion", affine_figures::inversion),
    (1, "ch20-differences", calculus_figures::differences),
    (1, "ch21-track", calculus_figures::track),
    (1, "ch21-fields", calculus_figures::fields),
    (1, "ch23-orbit", calculus_figures::orbit),
    (1, "ch23-ground-track", calculus_figures::ground_track),
    (2, "ch02-turntable", newton_figures::turntable),
    (2, "ch03-spiral", newton_figures::spiral),
    (2, "ch04-torque", newton_figures::torque),
    (2, "ch05-eccentricity", newton_figures::eccentricity),
    (2, "ch05-rosette", newton_figures::rosette),
    (2, "ch06-square", newton_figures::square),
    (2, "ch07-sphere", newton_figures::momentum_sphere),
    (2, "ch08-force-lines", newton_figures::force_lines),
    (2, "ch08-thruster", newton_figures::thruster),
    (2, "ch09-paths", action_figures::paths),
    (2, "ch11-tennis-racket", mechanics_figures::tennis_racket),
    (2, "ch12-node", action_figures::node),
    (2, "ch13-rod", action_figures::rod),
    (2, "ch14-beats", action_figures::beats),
    (2, "ch14-water", action_figures::water),
    (2, "ch15-phase-portrait", mechanics_figures::phase_portrait),
    (2, "ch15-phase-areas", mechanics_figures::phase_areas),
    (2, "ch17-shadow", action_figures::shadow),
    (2, "ch18-top", newton_figures::precession),
    (2, "ch19-section", action_figures::section),
    (2, "ch19-fronts", action_figures::fronts),
    (2, "ch20-satellite", action_figures::satellite),
    (2, "appc-variation", action_figures::variation),
];

fn main() -> io::Result<()> {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for (volume, name, draw) in FIGURES {
        let folder = repository.join(format!("volume-{volume}/book/images"));
        fs::create_dir_all(&folder)?;
        fs::write(folder.join(name).with_extension("svg"), draw().into_svg())?;
    }
    println!("drew {} figures", FIGURES.len());
    Ok(())
}
