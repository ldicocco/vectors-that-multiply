// harness: run
//! Two networks learn the force of the air on a turning ball.
//!
//! Run with: `cargo run --example ch13_wind_tunnel`

use bladeworks::random::Random;
use bladeworks::space::{Bivector3, Vector3};
use volume_4::net::{
    Geometric, Invariant, Network, Plain, Sample, any_rotor, error, operations, train,
};

// ANCHOR: truth
/// The force on a ball in the wind: some drag, and a push to the side if the ball
/// turns.
fn force(wind: Vector3, spin: Bivector3) -> Vector3 {
    let (speed, rate) = (wind.length(), spin.area());
    let drag = (0.4 + 0.2 * rate / (speed + rate)) * speed;
    let lift = 0.5 * speed / (speed + rate);
    wind * drag - wind.contract(spin) * lift
}

/// Measurements in a tunnel, where the wind always blows along `e1`, with errors of 1%.
fn measure(random: &mut Random, count: usize) -> Vec<Sample> {
    let mut sample = || {
        let wind = Vector3::E1 * random.between(0.5, 1.5);
        let spin = random.normal3().plane() * 0.6;
        let force = force(wind, spin) + random.normal3() * 0.005;
        Sample { wind, spin, force }
    };
    (0..count).map(|_| sample()).collect()
}
// ANCHOR_END: truth

/// The measurements for training, and two sets of new ones.
struct Data {
    training: Vec<Sample>,
    tunnel: Vec<Sample>,
    anywhere: Vec<Sample>,
}

// ANCHOR: row
/// Trains a network and shows the errors for measurements that it has never seen.
fn row(
    name: &str,
    network: &impl Network,
    data: &Data,
    turning: bool,
    random: &mut Random,
) {
    let weights = train(network, &data.training, turning, 600, random);
    let [here, there] = [&data.tunnel, &data.anywhere]
        .map(|samples| 100.0 * error(network, &weights, samples));
    let (count, work) = (weights.len(), operations(network));
    println!("{name:28} {count:7} {work:10} {here:9.1}% {there:9.1}%");
}
// ANCHOR_END: row

fn main() {
    // ANCHOR: runs
    let mut random = Random::new(13);
    let tunnel = measure(&mut random, 1000);
    let turned = tunnel.iter().map(|s| s.turned(any_rotor(&mut random)));
    let anywhere = turned.collect();
    let data = Data {
        training: measure(&mut random, 100),
        tunnel,
        anywhere,
    };
    println!("error of the force           weights operations    tunnel  anywhere");
    let plain = Plain { width: 16 };
    row("coordinates", &plain, &data, false, &mut random);
    row(
        "coordinates, turned samples",
        &plain,
        &data,
        true,
        &mut random,
    );
    row(
        "numbers that do not turn",
        &Invariant { width: 10 },
        &data,
        false,
        &mut random,
    );
    row(
        "multivectors",
        &Geometric { width: 4 },
        &data,
        false,
        &mut random,
    );
    // ANCHOR_END: runs
}
