// harness: run
//! An inspection camera looks into a drilled hole: a small path tracer.
//!
//! Run with: `cargo run --example ch06_borescope`. With the name of a file as an argument,
//! it writes the image in a higher quality, as shown in the book.

use std::error::Error;
use std::path::Path;
use std::thread;

use bladeworks::camera::{Camera, Ray};
use bladeworks::plane::Vector2;
use bladeworks::random::Random;
use bladeworks::rigid::{Join, Line, Motor, Plane, Point};
use bladeworks::space::Vector3;
use volume_4::png::write_gray;

// ANCHOR: scene
/// The hole: 10 mm wide and 30 mm deep, along the third axis. All lengths are in mm.
const RADIUS: f64 = 5.0;
const DEPTH: f64 = 30.0;

/// What a ray can hit.
#[derive(Clone, Copy, PartialEq)]
enum Surface {
    Wall,
    Channel,
    Floor,
    Chip,
    Oil,
}

impl Surface {
    /// How much of the light comes back.
    fn brightness(self) -> f64 {
        match self {
            Surface::Wall => 0.8,
            // Nothing comes back from the depth of the channel.
            Surface::Channel => 0.0,
            Surface::Floor => 0.7,
            Surface::Chip => 0.95,
            Surface::Oil => 0.15,
        }
    }
}

/// The place where a ray hits something.
struct Hit {
    distance: f64,
    /// The vector of length 1 that points out of the surface, to the side of the ray.
    normal: Vector3,
    surface: Surface,
}

/// What is in the hole.
struct Hole {
    /// The axis of a narrow channel that crosses the hole, and its radius.
    channel: (Line, f64),
    /// A chip of metal that was left behind: two triangles.
    chip: [[Vector3; 3]; 2],
    /// A drop of oil on the bottom.
    drop: (Vector3, f64),
}

impl Hole {
    /// The first thing that the ray hits.
    fn first_hit(&self, ray: Ray) -> Option<Hit> {
        let wall = self.wall(ray);
        let floor = Plane::through(Vector3::E3 * DEPTH, -Vector3::E3);
        let floor = ray.to_plane(floor).map(|distance| Hit {
            distance,
            normal: -Vector3::E3,
            surface: Surface::Floor,
        });
        let chip = self.chip.iter().filter_map(move |&[a, b, c]| {
            let distance = ray.to_triangle([a, b, c])?;
            let normal = (b - a).cross(c - a).normalized()?;
            let toward_ray = -normal.dot(ray.direction).signum();
            Some(Hit {
                distance,
                normal: normal * toward_ray,
                surface: Surface::Chip,
            })
        });
        let (center, radius) = self.drop;
        let drop = ray.to_sphere(center, radius).map(|[distance, _]| Hit {
            distance,
            normal: (ray.at(distance) - center) / radius,
            surface: Surface::Oil,
        });
        let all = wall.into_iter().chain(floor).chain(chip).chain(drop);
        all.filter(|hit| hit.distance > 1e-6)
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }

    /// The wall. Seen from inside, only the far end of the chord counts.
    fn wall(&self, ray: Ray) -> Option<Hit> {
        // Seen along the axis, the wall is a circle and the ray a line of the plane.
        let flat = |v: Vector3| Vector3::new(v.x, v.y, 0.0);
        let seen = Ray {
            origin: flat(ray.origin),
            direction: flat(ray.direction),
        };
        let [_, distance] = seen.to_sphere(Vector3::default(), RADIUS)?;
        let place = ray.at(distance);
        let (axis, radius) = self.channel;
        // The size of the plane through a unit line and a point is their distance.
        let to_channel = axis.join(Point::from(place)).normal.length();
        Some(Hit {
            distance,
            normal: flat(place) / -RADIUS,
            surface: if to_channel < radius {
                Surface::Channel
            } else {
                Surface::Wall
            },
        })
    }
}
// ANCHOR_END: scene

// ANCHOR: light
/// The light that arrives along a ray, against its direction.
fn light(hole: &Hole, mut ray: Ray, random: &mut Random) -> f64 {
    let mut share = 1.0;
    for bounce in 0..12 {
        let Some(hit) = hole.first_hit(ray) else {
            return 0.0;
        };
        let place = ray.at(hit.distance);
        if place.z < 0.0 {
            // Out of the opening. A ring of lamps surrounds the camera.
            let exit = ray.at(-ray.origin.z / ray.direction.z);
            let is_lamp = (1.0..3.5).contains(&exit.length());
            return if bounce > 0 && is_lamp { share } else { 0.0 };
        }
        share *= hit.surface.brightness();
        if share == 0.0 {
            return 0.0;
        }
        // Drilled metal: partly a mirror, partly dull.
        let mirrored = ray.direction.reflect(hit.normal);
        ray = Ray {
            origin: place,
            direction: match mirrored {
                Some(mirrored) if random.between(0.0, 1.0) < 0.4 => {
                    mirrored + inside_ball(random) * 0.08
                }
                _ => hit.normal + on_sphere(random),
            },
        };
    }
    0.0
}

/// A random point in the ball of radius 1.
fn inside_ball(random: &mut Random) -> Vector3 {
    loop {
        let mut number = || random.between(-1.0, 1.0);
        let point = Vector3::new(number(), number(), number());
        if point.length_squared() < 1.0 {
            return point;
        }
    }
}

/// A random direction. Added to a normal, it favors directions close to the normal, as a
/// dull surface does.
fn on_sphere(random: &mut Random) -> Vector3 {
    let point = inside_ball(random);
    point.normalized().unwrap_or(Vector3::E3)
}
// ANCHOR_END: light

// ANCHOR: render
/// Every pixel is the mean of many paths, as a number between 0 and 1.
fn render(hole: &Hole, camera: Camera, width: u32, paths: u32) -> Vec<f64> {
    let row = |v: u32| {
        // Each row has random numbers of its own. So the image does not depend on the
        // order in which the rows are computed.
        let mut random = Random::new(u64::from(v));
        (0..width).map(move |u| {
            let path = |_| {
                let mut near = |x: u32| f64::from(x) + random.between(0.0, 1.0);
                let ray = camera.ray(Vector2::new(near(u), near(v)));
                light(hole, ray, &mut random)
            };
            (0..paths).map(path).sum::<f64>() / f64::from(paths)
        })
    };
    let rows: Vec<u32> = (0..width).collect();
    let row = &row;
    thread::scope(|scope| {
        let strips = rows.chunks(rows.len().div_ceil(8));
        let workers: Vec<_> = strips
            .map(|strip| {
                let render = || strip.iter().copied().flat_map(row).collect::<Vec<_>>();
                scope.spawn(render)
            })
            .collect();
        let strips = workers.into_iter().map(|worker| worker.join());
        strips
            .flat_map(|strip| strip.expect("no worker panics"))
            .collect()
    })
}
// ANCHOR_END: render

fn main() -> Result<(), Box<dyn Error>> {
    let p = Vector3::new;
    let axis = Line::through(p(0.0, 0.0, 12.0), Vector3::E1);
    let hole = Hole {
        channel: (axis, 1.5),
        chip: [
            [p(-1.0, 4.9, 9.0), p(1.4, 4.8, 9.6), p(0.3, 2.9, 8.2)],
            [p(1.4, 4.8, 9.6), p(1.9, 3.6, 8.4), p(0.3, 2.9, 8.2)],
        ],
        drop: (p(-1.2, -1.0, DEPTH), 1.3),
    };
    let width = if std::env::args().len() > 1 { 300 } else { 48 };
    let camera = Camera {
        pose: Motor::translation(p(0.0, 0.0, 0.5)),
        focal: 0.55 * f64::from(width),
        middle: Vector2::new(0.5, 0.5) * f64::from(width),
    };

    if let Some(file) = std::env::args().nth(1) {
        let image = render(&hole, camera, width, 1600);
        // A screen expects the square root of the light, more or less.
        let brightest = image.iter().copied().fold(0.0, f64::max);
        let shade = |x: &f64| ((x / brightest * 1.6).min(1.0).sqrt() * 255.0) as u8;
        let pixels: Vec<u8> = image.iter().map(shade).collect();
        write_gray(Path::new(&file), usize::try_from(width)?, &pixels)?;
        println!("wrote {file}");
        return Ok(());
    }

    // ANCHOR: map
    // What does the ray through the middle of each pixel hit first?
    let seen: Vec<Option<Surface>> = (0..width)
        .flat_map(|v| (0..width).map(move |u| [u, v].map(|x| f64::from(x) + 0.5)))
        .map(|middle| hole.first_hit(camera.ray(middle.into())))
        .map(|hit| hit.map(|hit| hit.surface))
        .collect();
    let letter = |surface: &Option<Surface>| match surface {
        Some(Surface::Wall) => '.',
        Some(Surface::Channel) => '#',
        Some(Surface::Floor) => '-',
        Some(Surface::Chip) => 'c',
        Some(Surface::Oil) => 'o',
        None => ' ',
    };
    // Letters are twice as high as wide, so half of the rows are enough.
    for row in seen.chunks(48).skip(8).step_by(2) {
        println!("{}", row.iter().map(letter).collect::<String>());
    }
    // ANCHOR_END: map

    // ANCHOR: mean
    let image = render(&hole, camera, width, 60);
    println!("\nmean brightness, as a share of the brightness of the lamps:");
    for (name, surface) in [
        ("wall", Surface::Wall),
        ("floor", Surface::Floor),
        ("chip", Surface::Chip),
        ("oil", Surface::Oil),
    ] {
        let pixels = seen
            .iter()
            .zip(&image)
            .filter(|(s, _)| **s == Some(surface));
        let (count, sum) = pixels.fold((0, 0.0), |(n, sum), (_, x)| (n + 1, sum + x));
        println!("{name:6} {:.3}  ({count} pixels)", sum / f64::from(count));
    }
    // ANCHOR_END: mean
    Ok(())
}
