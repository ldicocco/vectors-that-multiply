// harness: run
//! Where is the receiver? Distances as dot products, spheres as vectors.
//!
//! Run with: `cargo run --example ch19_trilateration`

use bladeworks::Multivector;
use bladeworks::algebra::Cga3;
use bladeworks::space::Vector3;

type M = Multivector<Cga3>;

fn main() -> Result<(), &'static str> {
    // ANCHOR: distance
    let (x, y) = (M::point([1.0, 0.0, 0.0]), M::point([1.0, 3.0, 4.0]));
    println!(
        "X·X = {}, X·Y = {}",
        x.scalar_product(x),
        x.scalar_product(y)
    );
    println!("distance {}", (-2.0 * x.scalar_product(y)).sqrt());

    let ball = M::sphere([1.0, 2.0, 0.0], 3.0);
    for place in [[1.0, 2.0, 0.0], [1.0, 5.0, 0.0], [1.0, 7.0, 0.0]] {
        let power = M::point(place).scalar_product(ball);
        println!("X·S at y = {}: {power}", place[1]);
    }
    // ANCHOR_END: distance

    // ANCHOR: circle
    let left = M::sphere([0.0, 0.0, 0.0], 5.0);
    println!("\nsecond ball   radius²   center");
    for radius in [5.0, 3.0, 2.0] {
        let circle = left.wedge(M::sphere([8.0, 0.0, 0.0], radius));
        let center = circle.center().ok_or("no center")?;
        let square = circle.radius_squared().ok_or("no radius")?;
        println!(
            "radius {radius}      {square:7.2}   {:.2}",
            Vector3::from(center)
        );
    }
    // ANCHOR_END: circle

    // ANCHOR: receiver
    // Three transmitters, and the distances that the receiver measured, in meters.
    let transmitters = [[0.0, 0.0, 1.0], [18.0, 3.0, 1.0], [6.0, 11.0, 5.0]];
    let meet = |distances: [f64; 3]| {
        let spheres = transmitters.iter().zip(distances);
        let spheres = spheres.map(|(&center, radius)| M::sphere(center, radius));
        spheres.fold(M::from(1.0), M::wedge)
    };
    let pair = meet([10.0, 13.0, 5.0]);
    let [one, other] = pair.points().ok_or("no such place")?;
    println!("\neither {:.3}", Vector3::from(one));
    println!("or     {:.3}", Vector3::from(other));
    // ANCHOR_END: receiver

    // ANCHOR: disturbed
    println!("\nthird distance   radius²   place");
    for distance in [5.0, 4.9, 4.0, 3.5] {
        let pair = meet([10.0, 13.0, distance]);
        let square = pair.radius_squared().ok_or("no radius")?;
        let place = match pair.points() {
            Some([_, low]) => format!("{:.2}", Vector3::from(low)),
            None => "the spheres do not meet".to_string(),
        };
        println!("{distance:.1}              {square:7.3}   {place}");
    }
    // ANCHOR_END: disturbed

    // ANCHOR: four
    // A measuring machine touched a ball at four places.
    let touched = [
        [2.0, 4.0, 5.0],
        [4.0, 2.0, 3.0],
        [1.0, 5.0, 3.0],
        [-1.0, 1.0, 5.0],
    ];
    let through = touched
        .map(M::point)
        .into_iter()
        .fold(M::from(1.0), M::wedge);
    let ball = through.dual();
    let center = ball.center().ok_or("four points in one plane")?;
    let square = ball.radius_squared().ok_or("four points in one plane")?;
    println!(
        "\nball at {:.3}, radius {:.3}",
        Vector3::from(center),
        square.sqrt()
    );
    // ANCHOR_END: four

    // ANCHOR: precision
    // Ten pairs of points, 5 units apart, at the same distance from the origin.
    println!("\nfrom origin   largest error of d²");
    for far in [1.0, 1e1, 1e2, 1e3, 1e4] {
        let error = (1..=10).map(|i| {
            let step = 0.1 * f64::from(i);
            let (x, y) = ([far, step, 0.0], [far, step + 3.0, 4.0]);
            let square = -2.0 * M::point(x).scalar_product(M::point(y));
            (square - 25.0).abs()
        });
        println!("{far:9.0e}     {:.0e}", error.fold(0.0, f64::max));
    }
    // ANCHOR_END: precision
    Ok(())
}
