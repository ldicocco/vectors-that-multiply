// harness: run
//! One pass of a satellite over a river delta: where, how fast, and how to look down.
//!
//! Lengths are in kilometers and times in seconds.
//!
//! Run with: `cargo run --example ch23_satellite`

use std::f64::consts::TAU;

use bladeworks::Multivector;
use bladeworks::algebra::Cga3;
use bladeworks::orbit::{Orbit, State, aim};
use bladeworks::space::{Bivector3, Rotor3, Vector3};

// ANCHOR: constants
/// The strength of the Earth's gravity, in km³/s².
const GRAVITY: f64 = 398_600.4;
/// The mean radius of the Earth, in km.
const EARTH: f64 = 6371.0;
/// The time for one turn of the Earth against the stars, in seconds.
const EARTH_TURN: f64 = 86_164.1;
// ANCHOR_END: constants

// ANCHOR: site
/// A place on the turning Earth, in degrees north and east.
#[derive(Clone, Copy)]
struct Site {
    north: f64,
    east: f64,
}

impl Site {
    /// Where the place is at a time. Greenwich lies toward `e1` at the time 0.
    fn at(self, time: f64) -> Vector3 {
        let east = self.east.to_radians() + TAU * time / EARTH_TURN;
        let north = self.north.to_radians();
        let turn = Rotor3::exp(Bivector3::E12 * east);
        // From `e1` toward the north pole `e3`: against the plane `e31`.
        let lift = Rotor3::exp(Bivector3::E31 * -north);
        (turn * lift).rotate(EARTH * Vector3::E1)
    }

    /// The place below a point of space.
    fn below(point: Vector3, time: f64) -> Self {
        let east = point.y.atan2(point.x) - TAU * time / EARTH_TURN;
        Self {
            north: (point.z / point.length()).asin().to_degrees(),
            east: (east.to_degrees() + 180.0).rem_euclid(360.0) - 180.0,
        }
    }

    /// How high a satellite stands above the horizon here, in degrees.
    fn elevation(self, satellite: Vector3, time: f64) -> f64 {
        let place = self.at(time);
        let sight = satellite - place;
        let sine = sight.dot(place) / (sight.length() * place.length());
        sine.asin().to_degrees()
    }
}
// ANCHOR_END: site

// ANCHOR: camera
/// The attitude in which the camera, along `e1`, looks at a target, with the upper edge
/// of the picture, along `e2`, in the direction of the flight.
fn attitude(state: State, target: Vector3) -> Option<Rotor3> {
    aim(target - state.position, state.velocity)
}
// ANCHOR_END: camera

// ANCHOR: quadratic
/// Where a line of sight first meets the ground: a quadratic equation.
fn ground_by_hand(from: Vector3, direction: Vector3) -> Option<Vector3> {
    let direction = direction.normalized()?;
    // |from + s direction|² = EARTH², solved for the smaller s.
    let half = from.dot(direction);
    let square = half * half - from.length_squared() + EARTH * EARTH;
    let s = -half - (square >= 0.0).then(|| square.sqrt())?;
    (s > 0.0).then(|| from + direction * s)
}
// ANCHOR_END: quadratic

// ANCHOR: conformal
/// The same in conformal space, in which the ground is a vector.
fn ground_by_algebra(from: Vector3, direction: Vector3) -> Option<Vector3> {
    type M = Multivector<Cga3>;
    // In units of the Earth's radius, all coefficients are near 1.
    let start = from / EARTH;
    let line = M::point(start)
        .wedge(M::point(start + direction.normalized()?))
        .wedge(M::infinity())
        .dual();
    let ground = M::sphere([0.0; 3], 1.0);
    let points = line.wedge(ground).points()?.map(Vector3::from);
    let ahead = points
        .into_iter()
        .filter(|p| (*p - start).dot(direction) > 0.0);
    let distance = |p: &Vector3| (*p - start).length();
    ahead
        .min_by(|p, q| distance(p).total_cmp(&distance(q)))
        .map(|p| p * EARTH)
}
// ANCHOR_END: conformal

// ANCHOR: crossing
/// The time at which `f` changes its sign between two times, by halving the interval.
fn crossing(f: impl Fn(f64) -> Option<f64>, mut from: f64, mut to: f64) -> Option<f64> {
    let sign = f(from)?.signum();
    while to - from > 0.01 {
        let middle = 0.5 * (from + to);
        if f(middle)?.signum() == sign {
            from = middle;
        } else {
            to = middle;
        }
    }
    Some(from)
}
// ANCHOR_END: crossing

fn main() -> Result<(), &'static str> {
    // ANCHOR: setup
    // A circle 400 km above the ground. Its plane is the equator's, tilted by 51.6° and
    // then turned by 7° to the east. The satellite starts above the equator.
    let tilt = Rotor3::exp(Bivector3::E23 * 51.6_f64.to_radians());
    let turn = Rotor3::exp(Bivector3::E12 * 7.0_f64.to_radians());
    let orbit = Orbit::new(turn * tilt, EARTH + 400.0, 0.0, GRAVITY);
    let orbit = orbit.ok_or("not an ellipse")?;
    let lost = "Kepler's equation";

    let start = orbit.at(0.0).ok_or(lost)?;
    println!("plane   {:.3}", orbit.plane());
    println!("period  {:.1} min", orbit.period() / 60.0);
    println!("speed   {:.3} km/s", start.velocity.length());
    // ANCHOR_END: setup

    // ANCHOR: track
    println!("\ncrossing the equator northward");
    for round in 0..4 {
        let time = f64::from(round) * orbit.period();
        let site = Site::below(orbit.at(time).ok_or(lost)?.position, time);
        println!("round {round}: {:6.1}° east", site.east);
    }
    // ANCHOR_END: track

    // ANCHOR: pass
    let delta = Site {
        north: 31.0,
        east: 31.0,
    };
    println!("\n time   distance  elevation  camera   turning");
    println!("  (s)      (km)        (°)     (°)     (°/s)");
    for time in (420..=900).step_by(60).map(f64::from) {
        let state = orbit.at(time).ok_or(lost)?;
        let sight = delta.at(time) - state.position;
        let down = -state.position;
        let camera = sight.dot(down) / (sight.length() * down.length());

        // The rate of turning: compare the attitudes half a second before and after.
        let pose = |t: f64| attitude(orbit.at(t)?, delta.at(t));
        let before = pose(time - 0.5).ok_or("no attitude")?;
        let after = pose(time + 0.5).ok_or("no attitude")?;
        let rate = (after * before.inverse()).log().area();
        println!(
            "{time:5.0}   {:7.1}     {:6.1}  {:6.1}    {:6.3}",
            sight.length(),
            delta.elevation(state.position, time),
            camera.acos().to_degrees(),
            rate.to_degrees()
        );
    }
    // ANCHOR_END: pass

    // ANCHOR: station
    let antenna = Site {
        north: 40.6,
        east: 16.7,
    };
    let height = |t: f64| Some(antenna.elevation(orbit.at(t)?.position, t));
    let rise = crossing(height, 0.0, 700.0).ok_or(lost)?;
    let set = crossing(height, 700.0, 1400.0).ok_or(lost)?;
    println!("\nstation: rises at {rise:.0} s, sets at {set:.0} s");
    // ANCHOR_END: station

    // ANCHOR: ground
    // At 600 s the camera looks at the delta, and then a little beside it.
    let time = 600.0;
    let state = orbit.at(time).ok_or(lost)?;
    let exact = attitude(state, delta.at(time)).ok_or("no attitude")?;
    println!("\ncamera off by   sees             both ways agree to");
    for error in [0.0_f64, 0.1, 1.0, 60.0] {
        // Turn the camera in its own frame, before the attitude acts.
        let slip = Rotor3::exp(Bivector3::E12 * error.to_radians());
        let direction = (exact * slip).rotate(Vector3::E1);
        let by_hand = ground_by_hand(state.position, direction);
        let by_algebra = ground_by_algebra(state.position, direction);
        match (by_hand, by_algebra) {
            (Some(one), Some(other)) => {
                let Site { north, east } = Site::below(one, time);
                let agree = (one - other).length() < 1e-6;
                let verdict = if agree { "1 mm" } else { "nothing" };
                println!("{error:5.1}°     {north:6.2}° N {east:6.2}° E   {verdict}");
            }
            (None, None) => println!("{error:5.1}°     only stars"),
            _ => return Err("the two methods disagree"),
        }
    }
    // ANCHOR_END: ground

    // ANCHOR: checks
    // The tests of the chapter, on an ellipse that is far from a circle.
    let ellipse = Orbit::new(turn * tilt, 12_000.0, 0.4, GRAVITY);
    let ellipse = ellipse.ok_or("not an ellipse")?;
    println!("\n  t/T    height    x ∧ v / 2      error of v");
    println!("           (km)     (km²/s)          (m/s)");
    for part in [0.0, 0.1, 0.3, 0.5] {
        let time = part * ellipse.period();
        let place = |t: f64| ellipse.at(t).map(|state| state.position);
        let State { position, velocity } = ellipse.at(time).ok_or(lost)?;
        let area = 0.5 * position.wedge(velocity).inner(ellipse.plane());
        let (before, after) = (place(time - 0.1), place(time + 0.1));
        let by_difference = (after.ok_or(lost)? - before.ok_or(lost)?) / 0.2;
        println!(
            "{part:5.1}   {:7.1}   {area:9.2}         {:.3}",
            position.length() - EARTH,
            1000.0 * (velocity - by_difference).length()
        );
    }
    // ANCHOR_END: checks
    Ok(())
}
