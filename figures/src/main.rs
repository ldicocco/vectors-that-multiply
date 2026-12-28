//! Draws the geometric figures of the book with the library the book builds.
//!
//! Run with `cargo run` in `figures/`, or `python3 tools/build_book.py figures`.

mod action_field_figures;
mod action_figures;
mod affine_figures;
mod calculus_figures;
mod canvas;
mod computing_figures;
mod field_figures;
mod fitting_figures;
mod geometry_figures;
mod mechanics_figures;
mod newton_figures;
mod plane_figures;
mod quantum_figures;
mod shape_figures;
mod space_figures;
mod spacetime_figures;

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
    (3, "ch01-cylinder", field_figures::cylinder),
    (3, "ch01-cyclone", field_figures::cyclone),
    (3, "ch02-cells", field_figures::cells),
    (3, "ch02-cut", field_figures::cut),
    (3, "ch03-places", field_figures::places),
    (3, "ch03-cable", field_figures::cable),
    (3, "ch04-dipoles", field_figures::dipoles),
    (3, "ch04-winding", field_figures::winding),
    (3, "ch05-capacitor", field_figures::capacitor),
    (3, "ch06-waves", field_figures::waves),
    (3, "ch06-surface", field_figures::surface),
    (3, "ch07-channel", field_figures::channel),
    (3, "ch07-slits", field_figures::slits),
    (3, "ch08-light-clock", spacetime_figures::light_clock),
    (3, "ch08-separations", spacetime_figures::separations),
    (3, "ch08-twins", spacetime_figures::twins),
    (3, "ch08-split", spacetime_figures::split),
    (3, "ch09-classics", spacetime_figures::classics),
    (3, "ch09-stretch", spacetime_figures::stretch),
    (3, "ch09-sky", spacetime_figures::sky),
    (3, "ch10-decay", spacetime_figures::decay),
    (3, "ch10-rocket", spacetime_figures::rocket),
    (3, "ch10-gyroscope", spacetime_figures::gyroscope),
    (3, "ch11-pancake", spacetime_figures::pancake),
    (3, "ch11-invariants", spacetime_figures::invariants),
    (3, "ch12-drift", spacetime_figures::drift),
    (3, "ch12-belt", spacetime_figures::belt),
    (3, "ch13-magnets", quantum_figures::magnets),
    (3, "ch13-arrow", quantum_figures::arrow),
    (3, "ch13-neutrons", quantum_figures::neutrons),
    (3, "ch14-flip", quantum_figures::flip),
    (3, "ch14-echo", quantum_figures::echo),
    (3, "ch15-phases", quantum_figures::phases),
    (3, "ch15-packet", quantum_figures::packet),
    (3, "ch15-energies", quantum_figures::energies),
    (3, "ch16-chain", action_field_figures::chain),
    (3, "ch16-sheet", action_field_figures::sheet),
    (3, "ch17-box", action_field_figures::spacetime_box),
    (3, "ch17-tension", action_field_figures::tension),
    (3, "ch18-pendulums", action_field_figures::pendulums),
    (3, "ch18-meeting", action_field_figures::meeting),
    (3, "ch19-edges", action_field_figures::edges),
    (3, "ch19-two-ways", action_field_figures::two_ways),
    (3, "ch19-sphere", action_field_figures::sphere),
    (3, "ch20-trap", spacetime_figures::trap),
    (3, "ch20-beat", spacetime_figures::beat),
    (4, "ch01-pairs", computing_figures::pairs),
    (4, "ch04-layouts", computing_figures::layouts),
    (4, "ch05-orientation", computing_figures::orientation),
    (4, "ch06-pinhole", computing_figures::pinhole),
    (4, "ch07-gap", shape_figures::gap),
    (4, "ch08-paths", shape_figures::paths),
    (4, "ch08-tracks", shape_figures::tracks),
    (4, "ch09-arm", shape_figures::arm),
    (4, "ch10-stars", fitting_figures::stars),
    (4, "ch10-scans", fitting_figures::scans),
    (4, "ch11-beacons", fitting_figures::beacons),
    (4, "ch11-capsules", fitting_figures::capsules),
    (4, "ch12-steps", fitting_figures::steps),
    (4, "ch12-pattern", fitting_figures::pattern),
    (4, "ch14-walk", fitting_figures::walk),
    (4, "ch14-teleport", fitting_figures::teleport),
    (4, "ch15-answers", fitting_figures::answers),
    (4, "ch15-chain", fitting_figures::chain),
    (4, "ch16-cell", fitting_figures::cell),
    (4, "ch16-verdicts", fitting_figures::verdicts),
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
