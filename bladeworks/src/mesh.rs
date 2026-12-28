//! Surfaces made of triangles (Volume 4, Chapter 7).

use std::collections::{BTreeMap, HashMap};
use std::f64::consts::TAU;

use crate::round::on_triangle;
use crate::space::{Bivector3, Vector3};

// ANCHOR: mesh
/// A surface made of triangles. Seen from outside, the corners of each triangle are
/// listed counterclockwise.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    corners: Vec<Vector3>,
    /// Three places in the list of corners for each triangle.
    triangles: Vec<[usize; 3]>,
}

impl Mesh {
    /// A mesh, or `None` if a triangle refers to a corner that does not exist.
    pub fn new(corners: Vec<Vector3>, triangles: Vec<[usize; 3]>) -> Option<Self> {
        let known = |&place: &usize| place < corners.len();
        let complete = triangles.iter().flatten().all(known);
        complete.then_some(Self { corners, triangles })
    }

    /// The corners.
    pub fn corners(&self) -> &[Vector3] {
        &self.corners
    }

    /// The places of the corners of each triangle.
    pub fn triangles(&self) -> &[[usize; 3]] {
        &self.triangles
    }

    /// The triangles with the positions of their corners.
    pub fn faces(&self) -> impl Iterator<Item = [Vector3; 3]> {
        self.triangles
            .iter()
            .map(|places| places.map(|place| self.corners[place]))
    }
}

/// The oriented area `½ (b - a) ∧ (c - a)` of a triangle.
pub fn area([a, b, c]: [Vector3; 3]) -> Bivector3 {
    (b - a).wedge(c - a) * 0.5
}
// ANCHOR_END: mesh

// ANCHOR: sums
impl Mesh {
    /// The area of the surface.
    pub fn surface(&self) -> f64 {
        self.faces().map(|face| area(face).area()).sum()
    }

    /// The sum of all oriented areas. It is zero for a surface without a border.
    pub fn total_area(&self) -> Bivector3 {
        self.faces().map(area).sum()
    }

    /// The volume inside a closed surface.
    pub fn volume(&self) -> f64 {
        let pieces = self.faces().map(|[a, b, c]| a.wedge(b).wedge(c).xyz / 6.0);
        pieces.sum()
    }

    /// Points with masses that have the same mass, center and inertia as the body
    /// inside, if it has the density 1. Some of the masses are negative.
    pub fn mass_points(&self) -> impl Iterator<Item = (f64, Vector3)> {
        self.faces().flat_map(|[a, b, c]| {
            let mass = a.wedge(b).wedge(c).xyz / 6.0;
            let center = (a + b + c) / 4.0;
            let corners = [Vector3::default(), a, b, c];
            let corners = corners.map(|corner| (mass / 20.0, corner));
            corners.into_iter().chain([(mass * 0.8, center)])
        })
    }

    /// The center of mass of the body inside, or `None` if it has no volume.
    pub fn center(&self) -> Option<Vector3> {
        let (mass, sum) = self
            .mass_points()
            .fold((0.0, Vector3::default()), |(mass, sum), (m, x)| {
                (mass + m, sum + x * m)
            });
        (mass != 0.0).then(|| sum / mass)
    }
}
// ANCHOR_END: sums

// ANCHOR: borders
impl Mesh {
    /// The edges that have a triangle on one side only, in the direction of that
    /// triangle.
    ///
    /// The list is empty for a closed surface whose triangles all face the same way.
    pub fn borders(&self) -> Vec<[usize; 2]> {
        let mut edges = BTreeMap::new();
        for &[a, b, c] in &self.triangles {
            for [from, to] in [[a, b], [b, c], [c, a]] {
                // Two neighbors pass their common edge in opposite directions.
                *edges.entry([from.min(to), from.max(to)]).or_insert(0) +=
                    if from < to { 1 } else { -1 };
            }
        }
        let open = edges.into_iter().filter(|(_, sum)| *sum != 0);
        open.map(|([a, b], sum)| if sum > 0 { [a, b] } else { [b, a] })
            .collect()
    }
}
// ANCHOR_END: borders

// ANCHOR: curvature
/// The angle between two vectors.
fn angle(u: Vector3, v: Vector3) -> f64 {
    u.wedge(v).area().atan2(u.dot(v))
}

impl Mesh {
    /// The curvature that is gathered in each corner of a closed mesh: how much the
    /// angles around it fall short of a full turn.
    pub fn missing_angles(&self) -> Vec<f64> {
        let mut missing = vec![TAU; self.corners.len()];
        for (places, [a, b, c]) in self.triangles.iter().zip(self.faces()) {
            let angles = [
                angle(b - a, c - a),
                angle(c - b, a - b),
                angle(a - c, b - c),
            ];
            for (&place, angle) in places.iter().zip(angles) {
                missing[place] -= angle;
            }
        }
        missing
    }
}
// ANCHOR_END: curvature

// ANCHOR: laplacian
impl Mesh {
    /// The Laplacian of a field that is given by its values in the corners.
    ///
    /// Works for numbers as well as for vectors. In a corner that belongs to no
    /// triangle, or to one without area, the result is not a number.
    ///
    /// # Panics
    ///
    /// If there are fewer values than corners.
    pub fn laplacian<V>(&self, values: &[V]) -> Vec<V>
    where
        V: Copy + Default,
        V: std::ops::Add<Output = V> + std::ops::Sub<Output = V>,
        V: std::ops::Mul<f64, Output = V>,
    {
        let mut flows = vec![(V::default(), 0.0); self.corners.len()];
        for (&[i, j, k], face) in self.triangles.iter().zip(self.faces()) {
            let share = area(face).area() / 3.0;
            let [a, b, c] = face;
            for ([p, q, r], [near, far, tip]) in [
                ([i, j, k], [a, b, c]),
                ([j, k, i], [b, c, a]),
                ([k, i, j], [c, a, b]),
            ] {
                // The scalar part over the area part of the product of two sides.
                let (u, v) = (near - tip, far - tip);
                let cotangent = u.dot(v) / u.wedge(v).area();
                let flow = (values[q] - values[p]) * (0.5 * cotangent);
                flows[p].0 = flows[p].0 + flow;
                flows[q].0 = flows[q].0 - flow;
                flows[r].1 += share;
            }
        }
        flows
            .into_iter()
            .map(|(flow, area)| flow * (1.0 / area))
            .collect()
    }
}
// ANCHOR_END: laplacian

// ANCHOR: winding
/// The solid angle under which a triangle is seen from the origin, with a sign.
pub fn solid_angle([a, b, c]: [Vector3; 3]) -> f64 {
    let (x, y, z) = (a.length(), b.length(), c.length());
    let volume = a.wedge(b).wedge(c).xyz;
    let rest = x * y * z + a.dot(b) * z + b.dot(c) * x + c.dot(a) * y;
    2.0 * volume.atan2(rest)
}

impl Mesh {
    /// How often the surface surrounds a point: 1 inside of a closed surface, 0
    /// outside.
    pub fn winding(&self, at: Vector3) -> f64 {
        let seen = self.faces().map(|face| face.map(|corner| corner - at));
        seen.map(solid_angle).sum::<f64>() / (2.0 * TAU)
    }
}
// ANCHOR_END: winding

// ANCHOR: tree
/// The triangles of a mesh in groups of neighbors, to find winding numbers quickly.
#[derive(Clone, Debug)]
pub struct Cluster {
    /// The sum of the oriented areas.
    area: Bivector3,
    /// The middle of the group, and the largest distance of a corner from it.
    center: Vector3,
    radius: f64,
    content: Content,
}

#[derive(Clone, Debug)]
enum Content {
    Faces(Vec<[Vector3; 3]>),
    Halves(Box<[Cluster; 2]>),
}

impl From<&Mesh> for Cluster {
    fn from(mesh: &Mesh) -> Self {
        Self::of(mesh.faces().collect())
    }
}

impl Cluster {
    fn of(mut faces: Vec<[Vector3; 3]>) -> Self {
        let zero = Bivector3::default();
        let sum = faces.iter().copied().map(area).fold(zero, |s, a| s + a);
        // The middle, where large triangles count more.
        let (total, middle) = faces.iter().fold(
            (f64::MIN_POSITIVE, Vector3::default()),
            |(total, middle), &face| {
                let ([a, b, c], size) = (face, area(face).area());
                (total + size, middle + (a + b + c) * (size / 3.0))
            },
        );
        let center = middle / total;
        let from_center = faces.iter().flatten().map(|&p| p - center);
        let radius = from_center.clone().map(Vector3::length).fold(0.0, f64::max);
        let content = if faces.len() <= 8 {
            Content::Faces(faces)
        } else {
            // Cut the group in half across its longest direction.
            let extent = from_center.fold(Vector3::default(), |e, d| {
                Vector3::new(e.x.max(d.x.abs()), e.y.max(d.y.abs()), e.z.max(d.z.abs()))
            });
            let axis = [Vector3::E1, Vector3::E2, Vector3::E3]
                .into_iter()
                .max_by(|a, b| a.dot(extent).total_cmp(&b.dot(extent)))
                .unwrap_or(Vector3::E1);
            let place = |[a, b, c]: &[Vector3; 3]| (*a + *b + *c).dot(axis);
            faces.sort_by(|a, b| place(a).total_cmp(&place(b)));
            let far = faces.split_off(faces.len() / 2);
            Content::Halves(Box::new([Self::of(faces), Self::of(far)]))
        };
        Self {
            area: sum,
            center,
            radius,
            content,
        }
    }

    /// The winding number, and how many groups and triangles were asked for it.
    pub fn winding(&self, at: Vector3) -> (f64, usize) {
        let to_center = self.center - at;
        let distance = to_center.length();
        if distance > 3.0 * self.radius {
            // From far away, only the total area counts.
            let flow = to_center.dot(self.area.dual()) / distance.powi(3);
            return (flow / (2.0 * TAU), 1);
        }
        match &self.content {
            Content::Faces(faces) => {
                let seen = faces.iter().map(|face| face.map(|corner| corner - at));
                let angle: f64 = seen.map(solid_angle).sum();
                (angle / (2.0 * TAU), faces.len())
            }
            Content::Halves(halves) => {
                let [(a, m), (b, n)] = halves.each_ref().map(|half| half.winding(at));
                (a + b, m + n)
            }
        }
    }
}
// ANCHOR_END: tree

// ANCHOR: distance
impl Cluster {
    /// The distance to the closest triangle, and how many groups and triangles were
    /// asked.
    pub fn distance(&self, at: Vector3) -> (f64, usize) {
        self.closer_than(at, f64::INFINITY)
    }

    /// The same, if the distance is smaller than `best`, and `best` otherwise.
    fn closer_than(&self, at: Vector3, best: f64) -> (f64, usize) {
        // Nothing in the ball around this group can be closer than the ball itself.
        if (self.center - at).length() - self.radius >= best {
            return (best, 1);
        }
        match &self.content {
            Content::Faces(faces) => {
                let distances =
                    faces.iter().map(|&f| (on_triangle(at, f) - at).length());
                (distances.fold(best, f64::min), faces.len())
            }
            Content::Halves(halves) => {
                // First the half that is nearer. Often it spares us the other one.
                let mut order = halves.each_ref();
                order.sort_by(|a, b| {
                    let [a, b] = [a, b].map(|half| (half.center - at).length());
                    a.total_cmp(&b)
                });
                order.into_iter().fold((best, 0), |(best, count), half| {
                    let (distance, asked) = half.closer_than(at, best);
                    (distance, count + asked)
                })
            }
        }
    }
}
// ANCHOR_END: distance

// ANCHOR: solid
impl Mesh {
    /// The surface of a solid: `depth` is negative inside and positive outside.
    ///
    /// The space from `low` to `high` is divided into cubes, `cells` along each axis,
    /// and each cube into six tetrahedra. The solid must not touch the border of this
    /// box.
    pub fn of_solid(
        depth: impl Fn(Vector3) -> f64,
        [low, high]: [Vector3; 2],
        cells: [usize; 3],
    ) -> Self {
        let [nx, ny, nz] = cells.map(|n| n + 1);
        let step = |low: f64, high: f64, i: usize, n: usize| {
            low + (high - low) * i as f64 / (n - 1) as f64
        };
        let place = |[i, j, k]: [usize; 3]| {
            Vector3::new(
                step(low.x, high.x, i, nx),
                step(low.y, high.y, j, ny),
                step(low.z, high.z, k, nz),
            )
        };
        let index = |[i, j, k]: [usize; 3]| (i * ny + j) * nz + k;
        let grid = |[nx, ny, nz]: [usize; 3]| {
            let rows = (0..nx).flat_map(move |i| (0..ny).map(move |j| [i, j]));
            rows.flat_map(move |[i, j]| (0..nz).map(move |k| [i, j, k]))
        };
        let points: Vec<_> = grid([nx, ny, nz])
            .map(place)
            .map(|point| (point, depth(point)))
            .collect();

        let (mut corners, mut triangles) = (Vec::new(), Vec::new());
        let mut known = HashMap::new();
        // The corner in which the surface crosses the line between two points of the
        // grid.
        let mut crossing = |[a, b]: [usize; 2]| {
            *known.entry([a.min(b), a.max(b)]).or_insert_with(|| {
                let [(p, x), (q, y)] = [points[a], points[b]];
                corners.push(p + (q - p) * (x / (x - y)));
                corners.len() - 1
            })
        };
        let mut face = |edges: [[usize; 2]; 3]| {
            triangles.push(edges.map(&mut crossing));
        };
        for tetrahedron in grid(cells).flat_map(tetrahedra) {
            let is_inside = |&place: &usize| points[place].1 < 0.0;
            let (inside, outside) = split(tetrahedron.map(index), is_inside);
            match (&inside[..], &outside[..]) {
                (&[a], &[b, c, d]) => face([[a, b], [a, c], [a, d]]),
                (&[a, b, c], &[d]) => face([[a, d], [b, d], [c, d]]),
                (&[a, b], &[c, d]) => {
                    face([[a, c], [a, d], [b, d]]);
                    face([[a, c], [b, d], [b, c]]);
                }
                _ => {}
            }
        }
        Self { corners, triangles }
    }
}
// ANCHOR_END: solid

/// The six tetrahedra of a cube, all with a positive volume. Neighboring cubes are cut
/// in the same way along their common side.
fn tetrahedra(cube: [usize; 3]) -> [[[usize; 3]; 4]; 6] {
    // From one corner to the opposite one, along the axes in any order. Three of the
    // six orders give a mirror image.
    let orders = [
        ([0, 1, 2], false),
        ([1, 2, 0], false),
        ([2, 0, 1], false),
        ([0, 2, 1], true),
        ([1, 0, 2], true),
        ([2, 1, 0], true),
    ];
    orders.map(|(order, is_mirrored)| {
        let mut corners = [cube; 4];
        for (step, axis) in (1..).zip(order) {
            corners[step..].iter_mut().for_each(|c| c[axis] += 1);
        }
        if is_mirrored {
            corners.swap(2, 3);
        }
        corners
    })
}

/// The corners of a tetrahedron, sorted into inside and outside. One after the other,
/// they still have a positive volume.
fn split(
    corners: [usize; 4],
    is_inside: impl Fn(&usize) -> bool,
) -> (Vec<usize>, Vec<usize>) {
    let mut swaps = 0;
    let (mut inside, mut outside) = (Vec::new(), Vec::new());
    for corner in corners {
        if is_inside(&corner) {
            // It has to pass everything that lies outside so far.
            swaps += outside.len();
            inside.push(corner);
        } else {
            outside.push(corner);
        }
    }
    if swaps % 2 == 1 {
        let longer = if inside.len() > 1 {
            &mut inside
        } else {
            &mut outside
        };
        longer.swap(0, 1);
    }
    (inside, outside)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_close;
    use crate::mechanics::Inertia;
    use crate::random::Random;
    use crate::space::Rotor3;
    use std::f64::consts::PI;

    /// A box with edges along the axes, as twelve triangles.
    fn cuboid(low: Vector3, high: Vector3) -> Mesh {
        let corners = (0..8).map(|bits| {
            let pick = |bit: usize, a, b| if bits >> bit & 1 == 0 { a } else { b };
            Vector3::new(
                pick(0, low.x, high.x),
                pick(1, low.y, high.y),
                pick(2, low.z, high.z),
            )
        });
        let sides = [
            [0, 2, 3, 1],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 4, 6, 2],
            [1, 3, 7, 5],
        ];
        let triangles = sides
            .iter()
            .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]]);
        Mesh::new(corners.collect(), triangles.collect()).expect("eight corners")
    }

    fn ring(cells: usize) -> Mesh {
        let depth = |p: Vector3| (p.x.hypot(p.y) - 2.0).hypot(p.z) - 0.7;
        let size = Vector3::new(3.03, 3.01, 1.02);
        Mesh::of_solid(depth, [-size, size], [cells, cells, cells / 2])
    }

    // ANCHOR: test_box
    #[test]
    fn a_box_has_the_mass_and_inertia_of_a_box() {
        let sides = [2.0, 3.0, 5.0];
        let corner = Vector3::new(7.0, -4.0, 1.0);
        let mesh = cuboid(corner, corner + Vector3::from(sides));
        assert_close!(mesh.volume(), 30.0);
        assert_close!(mesh.surface(), 62.0);
        assert_close!(mesh.total_area(), Bivector3::default());
        let center = mesh.center().expect("the box has a volume");
        assert_close!(center, corner + Vector3::from(sides) / 2.0);

        let around = mesh.mass_points().map(|(mass, x)| (mass, x - center));
        let points: Vec<_> = around.collect();
        let (found, _) = Inertia::of_points(&points).expect("finite numbers");
        let exact = Inertia::of_box(30.0, sides);
        // The axes are found in any order.
        let sorted = |i: Inertia| {
            let mut moments = [i.yz, i.zx, i.xy];
            moments.sort_by(f64::total_cmp);
            Vector3::from(moments)
        };
        assert_close!(sorted(found), sorted(exact));
    }
    // ANCHOR_END: test_box

    #[test]
    fn a_ring_is_closed_and_has_a_hole() {
        let mesh = ring(40);
        assert_eq!(mesh.borders(), Vec::<[usize; 2]>::new());
        assert!(mesh.total_area().area() < 1e-12);
        let exact = 2.0 * PI * PI * 2.0 * 0.49;
        assert!((mesh.volume() / exact - 1.0).abs() < 0.01);
        // Corners - edges + triangles = 0, and so the missing angles cancel.
        assert_eq!(mesh.corners().len() * 2, mesh.triangles().len());
        assert!(mesh.missing_angles().iter().sum::<f64>().abs() < 1e-9);

        let mut broken = mesh.clone();
        let [a, b, c] = broken.triangles.remove(5);
        let mut border = broken.borders();
        border.sort_unstable();
        // The neighbors pass the edges of the missing triangle backward.
        let mut expected = vec![[b, a], [c, b], [a, c]];
        expected.sort_unstable();
        assert_eq!(border, expected);
    }

    #[test]
    fn the_tree_finds_the_closest_triangle() {
        let mut random = Random::new(62);
        let mesh = ring(20);
        let cluster = Cluster::from(&mesh);
        for _ in 0..50 {
            let at = random.vector3() * 0.5;
            let to_face = |face| (on_triangle(at, face) - at).length();
            let slow = mesh.faces().map(to_face).fold(f64::INFINITY, f64::min);
            let (fast, asked) = cluster.distance(at);
            assert_eq!(fast, slow);
            assert!(asked < mesh.triangles().len() / 2);
        }
    }

    #[test]
    fn the_winding_number_tells_inside_from_outside() {
        let mesh = ring(24);
        let cluster = Cluster::from(&mesh);
        let mut random = Random::new(57);
        for _ in 0..200 {
            let at = random.vector3() * 0.35;
            let depth = (at.x.hypot(at.y) - 2.0).hypot(at.z) - 0.7;
            if depth.abs() < 0.1 {
                continue;
            }
            let winding = mesh.winding(at);
            let expected = if depth < 0.0 { 1.0 } else { 0.0 };
            assert!((winding - expected).abs() < 1e-9);
            let (quick, asked) = cluster.winding(at);
            assert!((quick - winding).abs() < 0.06, "{quick} and {winding}");
            assert!(asked < mesh.triangles().len());
        }
    }

    // ANCHOR: test_turn
    #[test]
    fn an_arrow_carried_around_a_triangle_turns_by_the_solid_angle() {
        let mut random = Random::new(58);
        for _ in 0..100 {
            let [a, b, c] = [(); 3].map(|()| {
                let direction = random.vector3().normalized();
                direction.unwrap_or(Vector3::E1)
            });
            let turn = |from, to| Rotor3::between(from, to).expect("not opposite");
            let around = turn(c, a) * turn(b, c) * turn(a, b);
            let expected = Rotor3::exp(a.plane() * solid_angle([a, b, c]));
            // A rotor and its negative are the same rotation.
            let (x, y) = (random.vector3(), random.vector3());
            assert_close!(around.rotate(x), expected.rotate(x));
            assert_close!(around.rotate(y), expected.rotate(y));
        }
    }
    // ANCHOR_END: test_turn

    #[test]
    fn the_laplacian_of_the_positions_makes_the_surface_smaller() {
        let mesh = ring(12);
        let pull = mesh.laplacian(mesh.corners());
        let mut shares = vec![0.0; mesh.corners.len()];
        for (places, face) in mesh.triangles.iter().zip(mesh.faces()) {
            places
                .iter()
                .for_each(|&p| shares[p] += area(face).area() / 3.0);
        }
        // The derivative of the area with respect to the position of one corner.
        for corner in [3, 50, 101] {
            let moved = |by: Vector3| {
                let mut mesh = mesh.clone();
                mesh.corners[corner] += by;
                mesh.surface()
            };
            let slope = |e: Vector3| (moved(e * 1e-5) - moved(e * -1e-5)) / 2e-5;
            let slope = Vector3::new(
                slope(Vector3::E1),
                slope(Vector3::E2),
                slope(Vector3::E3),
            );
            let expected = -(pull[corner] * shares[corner]);
            assert!((slope - expected).length() < 1e-6, "{slope} {expected}");
        }
        assert_eq!(Mesh::new(vec![Vector3::E1], vec![[0, 0, 1]]), None);
    }

    #[test]
    fn the_winding_number_counts_from_the_point() {
        let center = Vector3::new(3.0, 1.0, -2.0);
        let half = Vector3::new(1.5, 1.6, 1.4);
        let depth = |p: Vector3| (p - center).length() - 1.0;
        let ball = Mesh::of_solid(depth, [center - half, center + half], [12; 3]);
        assert_close!(ball.winding(center), 1.0);
        assert_close!(ball.winding(-center), 0.0);
    }
}
