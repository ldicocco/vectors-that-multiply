# Chapter 9 · Robot Arms

An industrial robot with six joints is a chain of six hinges. Each hinge is a line in space.
If a joint turns, everything behind it turns about this line. Textbooks describe the chain
by a frame on every link and four parameters for each joint, and beginners spend their first
week finding out which axis is which.

With motors, the chain is a product. Write down the six lines, as they are when the arm is
in its home position, and multiply six exponentials. This is known in robotics as the
*product of exponentials*. It is usually written with matrices, and it does not need
geometric algebra. What the algebra adds is that the axes, the motions, the velocities and
the forces are elements of the same kind. In this chapter you will see that nearly every
quantity of robotics is a line, or a sum of lines.

**In this chapter you will learn:**

- how to describe an arm by its axes and nothing else;
- why the columns of the Jacobian are lines;
- how to find the angles for a pose, step by step and with a formula;
- what a singular position is, and what it does to a robot;
- how to compute the torques of the motors, at rest and in motion.

## Forward: a product of motors

Our arm stands on a table. Its first axis is vertical. The second one, in the shoulder, and
the third, in the elbow, are horizontal. The last three meet in one point, the wrist. At
home, the upper arm points up and the forearm forward:

![The arm at home, and reaching forward with a weight. The dashed lines are the axes.](../images/ch09-arm.svg)

```rust
/// An arm with six joints, in meters. At home, the upper arm points up and the forearm
/// forward, along `e1`.
pub fn arm() -> Arm<6> {
    let p = Vector3::new;
    let (shoulder, elbow, wrist) =
        (p(0.1, 0.0, 0.4), p(0.1, 0.0, 1.0), p(0.6, 0.0, 1.0));
    // The tool looks along its third axis, which points forward.
    let forward = Rotor3::exp(Bivector3::E31 * FRAC_PI_2);
    Arm {
        axes: [
            Line::through(Vector3::default(), Vector3::E3),
            Line::through(shoulder, Vector3::E2),
            Line::through(elbow, Vector3::E2),
            Line::through(wrist, Vector3::E1),
            Line::through(wrist, Vector3::E2),
            Line::through(wrist, Vector3::E1),
        ],
        tool: Motor::from_parts(forward, p(0.7, 0.0, 1.0)),
    }
}
```

That is the complete description: six lines, and the pose of the tool at home. There is no
frame on any link. If you have a drawing of a real robot, you can fill this in within
minutes.

Which motion does the joint $i$ make when it turns by the angle $\theta_i$? The rotation
about its axis $L_i$. Turn the *last* joint first. All the others are still at home, so its
axis is where the drawing says. Then turn the last but one. It carries the last joint along,
and its own axis is still at home. Go on like this to the base:

$$
M(\theta) = e^{-\theta_1L_1/2}\enspace e^{-\theta_2L_2/2}\cdots e^{-\theta_6L_6/2}\enspace M_0
$$

Every axis enters as it is in the drawing. This works because we have chosen a clever order,
from the tool to the base. The result does not depend on the order in which the joints
*really* turn.

```rust
/// An arm with `N` joints, described in its home position, in which all angles are
/// zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm<const N: usize> {
    /// The axes of the joints, from the base to the tool: unit lines. A joint that
    /// slides has a line at infinity.
    pub axes: [Line; N],
    /// The pose of the tool.
    pub tool: Motor,
}

impl<const N: usize> Arm<N> {
    /// The motion of each link from its home position to where it is now.
    pub fn motions(&self, angles: [f64; N]) -> [Motor; N] {
        let mut motion = Motor::IDENTITY;
        array::from_fn(|i| {
            motion = motion * Motor::exp(self.axes[i] * angles[i]);
            motion
        })
    }

    /// The pose of the tool.
    pub fn pose(&self, angles: [f64; N]) -> Motor {
        let motions = self.motions(angles);
        motions
            .last()
            .map_or(self.tool, |&motion| motion * self.tool)
    }

    /// Where the axes are now. They are the columns of the Jacobian: the velocity of
    /// the tool is their sum, each multiplied by the rate of its joint.
    pub fn axes_now(&self, angles: [f64; N]) -> [Line; N] {
        let motions = self.motions(angles);
        // Its own joint does not move an axis.
        array::from_fn(|i| motions[i].apply(self.axes[i]))
    }
}
```

A joint that slides instead of turning has a line at infinity as its axis, and the
exponential of it is a translation. The formula does not change. This is one of the places
where the elements at infinity save an entire case.

## The Jacobian is a list of lines

If the joints turn with the rates $\dot\theta_i$, how does the tool move? Joint $i$ turns the
tool about the axis $L_i'$, *as it is now*. Velocities are bivectors, and add up:

$$
V = \dot\theta_1L_1' + \dot\theta_2L_2' + \cdots + \dot\theta_6L_6'
$$

The present position of an axis is its home position, moved by all joints before it. The
function `axes_now` above does this, and there is nothing else to it.

In robotics, the matrix that leads from the rates of the joints to the velocity of the tool
is called the *Jacobian*. It has six rows and six columns. The formula says what the columns
are: the six numbers of the axes. You can point at each of them with your finger. The
program `ch09_reach` prints them for one position, together with the velocity that each joint
gives to the tool:

```rust
let angles = [0.5, 0.4, 0.2, 0.6, 0.9, -0.3];
let tool = arm.pose(angles).origin();
println!("tool at {tool:.3}");
println!("joint   axis                     velocity of the tool for 1 rad/s");
for (i, axis) in arm.axes_now(angles).into_iter().enumerate() {
    let row = |v: Vector3| format!("{:6.3} {:6.3} {:6.3}", v.x, v.y, v.z);
    println!(
        "{:5}   {}     {}",
        i + 1,
        row(axis.direction),
        row(axis.velocity_of(tool))
    );
}
```

```text
tool at 0.647 e1 + 0.404 e2 + 0.582 e3
joint   axis                     velocity of the tool for 1 rad/s
    1    0.000  0.000  1.000     -0.404  0.647  0.000
    2   -0.479  0.878  0.000      0.160  0.087 -0.661
    3   -0.479  0.878  0.000     -0.325 -0.178 -0.427
    4    0.724  0.396 -0.565     -0.009  0.069  0.037
    5   -0.116  0.877  0.466     -0.099 -0.014  0.002
    6   -0.082  0.459 -0.885     -0.000  0.000  0.000
```

The sixth axis passes through the tool, so the last velocity is zero. The first joint is the
one with the longest lever. You could find all these numbers with a ruler.

## Backward: from the pose to the angles

A program for a robot has the opposite problem. The tool has to be *there*, and in *this*
direction. Which angles do it?

Start anywhere, for example with the present angles, and look at what is missing. The motion
that would bring the tool from its pose $M$ to the goal $G$ is $G\widetilde{M}$. Its
logarithm $\Theta$ is a screw, and thus a sum of lines. We need small changes of the angles
with

$$
\Delta\theta_1L_1' + \cdots + \Delta\theta_6L_6' = \Theta
$$

These are six linear equations for six unknowns. If the changes were infinitely small, we
would be there. They are not, so repeat this until the rest is zero. It is Newton's method,
with an arm.

For the linear equations, the library gets a small solver. It collects equations one by one,
and finds the solution with the smallest sum of squared errors. If there are as many
equations as unknowns, this error is zero. We need it again in the next three chapters, with
many more equations:

```rust
/// Linear equations `a₀x₀ + a₁x₁ + … = b` for the same unknowns, usually more than can
/// be fulfilled. The solution makes the sum of the squared errors as small as possible.
#[derive(Clone, Debug, PartialEq)]
pub struct LeastSquares {
    /// `AᵀA`, row by row. Only this much of the equations is needed.
    matrix: Vec<Vec<f64>>,
    /// `Aᵀb`.
    right: Vec<f64>,
    /// The sum of the squares of all `b`.
    squares: f64,
}

impl LeastSquares {
    /// No equations yet.
    pub fn new(unknowns: usize) -> Self {
        Self {
            matrix: vec![vec![0.0; unknowns]; unknowns],
            right: vec![0.0; unknowns],
            squares: 0.0,
        }
    }

    /// Adds an equation, given by the factors of the unknowns that occur in it.
    ///
    /// # Panics
    ///
    /// Panics if there is no such unknown.
    pub fn add(&mut self, terms: &[(usize, f64)], value: f64) {
        self.squares += value * value;
        for &(i, a) in terms {
            self.right[i] += a * value;
            for &(j, b) in terms {
                self.matrix[i][j] += a * b;
            }
        }
    }

    /// The best solution, or `None` if the equations leave something open.
    ///
    /// A positive `damping` keeps the solution small, by adding the equations
    /// `√damping · xᵢ = 0`.
    pub fn solve(&self, damping: f64) -> Option<Vec<f64>> {
        let lower = self.lower(damping)?;
        let mut solution = forward(&lower, &self.right);
        // Backward through the rows, with `Lᵀ`.
        for i in (0..solution.len()).rev() {
            solution[i] /= lower[i][i];
            let x = solution[i];
            for (y, l) in solution.iter_mut().zip(&lower[i][..i]) {
                *y -= l * x;
            }
        }
        Some(solution)
    }

    /// Cholesky's method: the matrix as `L Lᵀ`, with zeros above the diagonal of `L`.
    fn lower(&self, damping: f64) -> Option<Vec<Vec<f64>>> {
        let mut lower: Vec<Vec<f64>> = Vec::with_capacity(self.matrix.len());
        for (i, row) in self.matrix.iter().enumerate() {
            let mut new = Vec::with_capacity(i + 1);
            for (above, &a) in lower.iter().zip(row) {
                let known: f64 = dot(&new, above);
                new.push((a - known) / above[new.len()]);
            }
            let square = row[i] + damping - dot(&new, &new);
            // What is left of a dependent unknown is only rounding.
            if square <= 1e-14 * (row[i] + damping) || square.is_nan() {
                return None;
            }
            new.push(square.sqrt());
            lower.push(new);
        }
        Some(lower)
    }
}

/// Solves `L y = b`, row by row.
fn forward(lower: &[Vec<f64>], right: &[f64]) -> Vec<f64> {
    let mut solution = Vec::with_capacity(right.len());
    for (i, (row, value)) in lower.iter().zip(right).enumerate() {
        solution.push((value - dot(row, &solution)) / row[i]);
    }
    solution
}

/// The sum of the products, as far as both lists go.
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}
```

And this is the search:

```rust
impl<const N: usize> Arm<N> {
    /// Angles for which the tool has the pose `goal`, found step by step from `start`.
    ///
    /// Returns the angles and the number of steps, or `None` if the search gets stuck.
    pub fn reach(&self, goal: Motor, start: [f64; N]) -> Option<([f64; N], u32)> {
        let mut angles = start;
        for step in 0..100 {
            let pose = self.pose(angles);
            // Seen from the tool, the moments are the velocities of the tool itself.
            let to_tool = Motor::translation(-pose.origin());
            let rest = to_tool.apply((goal * pose.inverse()).log());
            let error = rest.direction.length().max(rest.moment.length());
            if error < 1e-10 {
                return Some((angles, step));
            }
            // Six equations: the axes, turned by small angles, add up to the rest.
            let axes = self
                .axes_now(angles)
                .map(|axis| numbers(to_tool.apply(axis)));
            let mut equations = LeastSquares::new(N);
            for (row, value) in numbers(rest).into_iter().enumerate() {
                let terms: Vec<_> = (0..N).map(|i| (i, axes[i][row])).collect();
                equations.add(&terms, value);
            }
            // The damping disappears together with the error.
            let change = equations.solve(1e-3 * error.min(1.0).powi(2) + 1e-14)?;
            // Longer steps than half a radian would leave the range of the linear
            // equations.
            let largest = change.iter().fold(0.5_f64, |max, x| max.max(x.abs()));
            for (angle, change) in angles.iter_mut().zip(change) {
                *angle += change * 0.5 / largest;
            }
        }
        None
    }
}

/// The six numbers of a line.
fn numbers(line: Line) -> [f64; 6] {
    let ([a, b, c], [d, e, f]) = (line.direction.into(), line.moment.into());
    [a, b, c, d, e, f]
}
```

Three details are there for a reason. First, all lines are moved so that the tool is at the
origin. The moment of a line is the velocity of the *origin*, and the point that we care
about is the tool, not the foot of the robot. Second, no step is longer than half a radian,
because the linear equations are good only for small angles. Third, there is the *damping*.
We come to this in a moment.

```rust
let mut random = Random::new(14);
let goals: Vec<Motor> = (0..1000)
    .map(|_| arm.pose(array::from_fn(|_| random.between(-2.0, 2.0))))
    .collect();
let found: Vec<u32> = goals
    .iter()
    .filter_map(|&goal| Some(arm.reach(goal, bent)?.1))
    .collect();
let mean = f64::from(found.iter().sum::<u32>()) / found.len() as f64;
// Rounded: at the edge of the reach, the last digits of the computer can decide.
let share = 100.0 * found.len() as f64 / goals.len() as f64;
println!("\nfound {share:.0}% of 1000 poses, in {mean:.0} steps on average");
```

```text
found 98% of 1000 poses, in 11 steps on average
```

The goals come from random angles, so all of them can be reached. In one of fifty cases, the
search does not get there within a hundred steps. A real program then tries again from
another start.

## A formula for this arm

There is a better way for arms like ours, and most industrial robots are of this kind. Three
axes that meet in a point allow a *closed solution*.

The three last joints do not move the point in which their axes meet. So the wrist depends
only on the first three angles, and we know where it has to be. The first angle turns the
arm toward it. After this, everything is in one vertical plane. Shoulder, elbow and wrist
form a triangle with three known sides, and school geometry gives the second and the third
angle. What is still missing is a rotation about the wrist, and it is split into turns about
three axes.

```rust
/// All ways to reach a pose, for the arm of `workshop`, whose last three axes meet.
fn all_ways(arm: &Arm<6>, goal: Motor) -> Vec<[f64; 6]> {
    let (upper, fore) = (0.6, 0.5);
    let motion = goal * arm.tool.inverse();
    // The last three joints do not move the point in which their axes meet.
    let wrist = motion.place(Vector3::new(0.6, 0.0, 1.0));
    let mut ways = Vec::new();
    for (turn, distance) in
        [(0.0, wrist.x.hypot(wrist.y)), (PI, -wrist.x.hypot(wrist.y))]
    {
        let base = wrist.y.atan2(wrist.x) + turn;
        // Now everything is in a vertical plane: a triangle with three known sides.
        let (out, up) = (distance - 0.1, wrist.z - 0.4);
        let sine =
            (upper * upper + fore * fore - out * out - up * up) / (2.0 * upper * fore);
        if sine.abs() > 1.0 {
            continue;
        }
        for elbow in [sine.asin(), PI - sine.asin()] {
            let (sin, cos) = elbow.sin_cos();
            let shoulder = out.atan2(up) - (fore * cos).atan2(upper - fore * sin);
            // What is left to do is a rotation, for three axes along e1, e2 and e1.
            let first = arm.motions([base, shoulder, elbow, 0.0, 0.0, 0.0])[2];
            let rest = (first.inverse() * motion).rotor();
            let forward = rest.rotate(Vector3::E1);
            let roll = forward.y.atan2(-forward.z);
            let bend = forward.y.hypot(forward.z).atan2(forward.x);
            for (roll, bend) in [(roll, bend), (roll + PI, -bend)] {
                let so_far = arm.motions([base, shoulder, elbow, roll, bend, 0.0])[4];
                let last = (so_far.inverse() * motion).log().direction.x;
                let angles = [base, shoulder, elbow, roll, bend, last];
                ways.push(angles.map(|a| a - TAU * (a / TAU).round()));
            }
        }
    }
    ways
}
```

```text
search:     29    23    11    34    52   -17
all ways to the same pose:
            29    23    11    34    52   -17   true
            29    23    11  -146   -52   163   true
            29   112   169    56   148    57   true
            29   112   169  -124  -148  -123   true
          -151  -105   -17  -143   132    32   true
          -151  -105   -17    37  -132  -148   true
          -151   -40  -163  -150    62   -10   true
          -151   -40  -163    30   -62   170   true
```

There are *eight* solutions for the same pose. The arm can face the goal or reach backward
over its shoulder. The elbow can be up or down. And the wrist can bend one way, or turn by
180° and bend the other way. The search finds one of them, and which one depends on the
start. The formula returns all, without any iteration, and one can choose the one that does
not bang the elbow against the wall.

What is the part of geometric algebra here? It is small. The motor `first` and the pose of
the goal give the remaining rotation in one line. The rest is trigonometry, as in every
textbook. Do not look for an elegant solution when a triangle will do.

## Where the lines depend on each other

Look at the arm at home. The axes 4 and 6 are the same line. If both joints turn in opposite
directions, the tool does not move. And there is a movement that no joint can produce any
more. Six lines that are not independent do not reach all velocities. This is a *singular
position*.

Being close to it is bad enough. The program asks for a harmless movement, sideways at 10 cm
per second, and prints the speed of the fastest joint:

```text
bend of the wrist   fastest joint, to move the tool sideways with 0.1 m/s
            45°        9.0° per second
            15°       24.5° per second
             5°       72.7° per second
             1°      363.1° per second
```

With a wrist that is almost straight, the joints 4 and 6 race in opposite directions, at a
full turn per second. Robots that are led through this position stop with an error, or
frighten somebody.

In the language of lines, one can see singular positions in a drawing. Two axes that
coincide are the simplest case. Three axes in a common plane that meet in one point, or are
parallel, are another one: as bivectors, one of them is a sum of the other two. An engineer
with some experience looks for them when the robot is placed in its cell.

For the search, a singular position means that the linear equations have no unique solution,
or one with enormous steps. This is what the damping is for. The equations
$\sqrt{\lambda}\thinspace \Delta\theta_i = 0$ are added to the list. They are not important enough to
do harm in normal cases, but they decide if nothing else does. In `reach`, $\lambda$ gets
smaller together with the error, so that the last steps are as fast as in Newton's method.

## Forces are lines too

A part with a mass of 3 kg hangs at the tool. Which torque does this cause in each joint?

The force of its weight is a line: through the tool, straight down, with a size of 29
newtons. In Volume 2, Chapter 8, it was called $W$. And the number $V \vee W$ was the power
of a force on a body that moves with the velocity $V$. If only the joint $i$ turns, with one
radian per second, the velocity is its axis $L_i'$, and the power is the torque. So the motor
in the joint has to deliver

$$
\tau_i = -L_i' \vee W
$$

The two lines appear with equal rights, the axis of the joint and the line of the force.
Their product is zero if they meet or are parallel. This is why nobody gets tired holding a
heavy bag close to the body: the line of the force passes near the shoulder.

Now each link of the arm has a weight, too, and every joint carries everything that is
behind it. And when the arm moves, the links must be accelerated, which takes forces as
well. The method of Newton and Euler does all of this in two passes. The mass of a link is
described by three things:

```rust
/// The mass of a link, in the home position of the arm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    /// The mass.
    pub mass: f64,
    /// The inertia for turning about the center of mass.
    pub inertia: Inertia,
    /// The frame with the center of mass as its origin and the principal axes as its
    /// axes.
    pub frame: Motor,
}

impl Link {
    /// The momentum, a sum of lines, if the link has been moved by `motion` from its
    /// home and has the velocity `velocity`.
    pub fn momentum(&self, motion: Motor, velocity: Line) -> Line {
        let frame = motion * self.frame;
        // In its own frame, turning and moving do not mix.
        let own = frame.inverse().apply(velocity);
        let spin = self.inertia.momentum(own.direction.plane()).dual();
        frame.apply(Line {
            direction: own.moment * self.mass,
            moment: spin,
        })
    }
}

/// The angles of an arm, with their first and second derivatives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Movement<const N: usize> {
    /// The angles of the joints.
    pub angles: [f64; N],
    /// How fast they grow.
    pub rates: [f64; N],
    /// How fast the rates grow.
    pub accelerations: [f64; N],
}
```

`momentum` is the map from velocity to momentum of Volume 2, Chapter 8. In the frame of the
body it only multiplies six numbers, and the motors lead into this frame and back.

```rust
impl<const N: usize> Arm<N> {
    /// The torques that the motors in the joints need for a movement: the method of
    /// Newton and Euler. `load` is the force on the tool from outside, a line.
    pub fn torques(
        &self,
        links: &[Link; N],
        movement: &Movement<N>,
        gravity: Vector3,
        load: Line,
    ) -> [f64; N] {
        let motions = self.motions(movement.angles);
        let axes = self.axes_now(movement.angles);
        // Outward: the velocity and the acceleration of each link, and the force it
        // needs.
        let (mut velocity, mut acceleration) = (Line::default(), Line::default());
        let needed: [Line; N] = array::from_fn(|i| {
            let (rate, axis) = (movement.rates[i], axes[i]);
            velocity += axis * rate;
            // The axis itself is carried along by the links before it.
            acceleration += axis * movement.accelerations[i];
            acceleration += axis.commutator(velocity) * rate;
            let (link, motion) = (&links[i], motions[i]);
            let momentum = link.momentum(motion, velocity);
            let change =
                link.momentum(motion, acceleration) + momentum.commutator(velocity);
            let center = Point::from((motion * link.frame).origin());
            change - center.join(Point::direction(gravity * link.mass))
        });
        // Inward: each joint carries what is behind it.
        let mut force = -load;
        let mut torques = [0.0; N];
        for i in (0..N).rev() {
            force += needed[i];
            torques[i] = axes[i].vee(force);
        }
        torques
    }

    /// The kinetic energy of all links.
    pub fn energy(&self, links: &[Link; N], angles: [f64; N], rates: [f64; N]) -> f64 {
        let motions = self.motions(angles);
        let axes = self.axes_now(angles);
        let mut velocity = Line::default();
        let parts = links.iter().zip(motions).zip(axes).zip(rates);
        parts
            .map(|(((link, motion), axis), rate)| {
                velocity += axis * rate;
                0.5 * velocity.vee(link.momentum(motion, velocity))
            })
            .sum()
    }
}
```

**Outward.** The velocity of a link is that of the link before, plus its own axis times the
rate. For the acceleration we need the derivative of this. The rates change, and the axes
too, because they are carried along. A line that moves with the velocity $V$ changes by
$\dot{L} = L \times V$, the commutator product. In the same way the momentum of a link
changes for two reasons: the velocity changes, or the momentum is just carried around. This
derivative is the force that the link needs. A part of it is supplied by gravity, and the
joints have to supply the rest.

**Inward.** Begin at the tool. The sum of all forces on the way is what has to go through a
joint. The product with its axis is the share that the motor must deliver. The bearings take
the other five parts.

In a textbook with vectors, the outward pass has six to eight formulas, with cross products
of cross products. Each joint has a vector to its center of mass and another one to the next
joint. Here there are no such vectors. The lines know where they are. That is the promise
from Volume 2, Chapter 8, and it is kept.

Is it correct, with all signs? There is a test that does not repeat the calculation. The
power of all motors must be the change of the energy, kinetic and potential together:

```rust
#[test]
fn the_power_of_the_joints_is_the_change_of_the_energy() {
    let mut random = Random::new(73);
    let (arm, links) = (arm(&mut random), links(&mut random));
    let gravity = Vector3::new(0.0, 0.0, -9.81);
    for _ in 0..20 {
        let mut numbers = || array::from_fn(|_| random.between(-2.0, 2.0));
        let movement: Movement<6> = Movement {
            angles: numbers(),
            rates: numbers(),
            accelerations: numbers(),
        };
        // Kinetic and potential energy a little later or earlier.
        let energy = |t: f64| {
            let rate = |i: usize| movement.rates[i] + movement.accelerations[i] * t;
            let angle = |i: usize| {
                movement.angles[i]
                    + t * (movement.rates[i] + 0.5 * t * movement.accelerations[i])
            };
            let (angles, rates) = (array::from_fn(angle), array::from_fn(rate));
            let motions = arm.motions(angles).into_iter().zip(&links);
            let potential: f64 = motions
                .map(|(motion, link)| {
                    -link.mass * gravity.dot((motion * link.frame).origin())
                })
                .sum();
            arm.energy(&links, angles, rates) + potential
        };
        let torques = arm.torques(&links, &movement, gravity, Line::default());
        let power: f64 =
            torques.iter().zip(movement.rates).map(|(t, w)| t * w).sum();
        let h = 1e-4;
        let change = (energy(h) - energy(-h)) / (2.0 * h);
        assert!((power - change).abs() < 1e-3, "{power} and {change}");
    }
    // A force on the tool of an arm at rest: torque times angle is force times way.
    let angles = [0.3, -0.5, 0.8, 0.1, -0.7, 0.4];
    let still = Movement {
        angles,
        rates: [0.0; 6],
        accelerations: [0.0; 6],
    };
    let push = Vector3::new(3.0, -2.0, 5.0);
    let at = arm.pose(angles).origin();
    let load = Point::from(at).join(Point::direction(push));
    let torques = arm.torques(&links, &still, Vector3::default(), load);
    for i in 0..6 {
        let mut moved = angles;
        moved[i] += 1e-6;
        let way = (arm.pose(moved).origin() - at) / 1e-6;
        assert!((torques[i] + push.dot(way)).abs() < 1e-4);
    }
    assert_close!(arm.energy(&links, angles, [0.0; 6]), 0.0);
}
```

The test takes an arm with random axes and links, and 20 random movements. The second part
does the same for a force on the tool.

A good way to judge a test is to break the program on purpose. Change the sign of the first
commutator product, the one with the axes, and the test fails. Now change the sign of the second
one, `momentum.commutator(velocity)`. The test passes, although the torques are wrong! The
reason is physics. This term is the force that turns the momentum around, as with a spinning
top. It is always perpendicular to the motion, $V \vee (P \times V) = 0$, and does no work. An
energy balance cannot see it.

So a second test is necessary, and it must look at each joint on its own. The equations of
Lagrange from Volume 2, Chapter 9 do that. They need only the energy, and give the torque of
each joint as the change of its momentum, minus the slope of the energy with its angle:

$$
\tau_i = \frac{d}{dt} \frac{\partial T}{\partial \dot\theta_i} - \frac{\partial T}{\partial \theta_i}
$$

The library calculates both derivatives from small differences and compares. This test fails
for both signs.

## At work: reach and payload

`ch09_payload` lets the arm reach forward, and prints the torques that hold it:

```rust
let still = |angles: [f64; 6]| Movement {
    angles,
    rates: [0.0; 6],
    accelerations: [0.0; 6],
};
let reaching = [0.0, 1.2, -0.6, 0.0, 0.5, 0.0];
// The weight of a part of 3 kg pulls at the tool.
let part = |angles: [f64; 6]| {
    let tool = Point::from(arm.pose(angles).origin());
    tool.join(Point::direction(GRAVITY * 3.0))
};
let empty = arm.torques(&links, &still(reaching), GRAVITY, Line::default());
let loaded = arm.torques(&links, &still(reaching), GRAVITY, part(reaching));
println!("empty          {}", row(empty));
println!("with 3 kg      {}", row(loaded));
```

```text
torques in N m         1       2       3       4       5       6
empty              0.00  -86.97  -15.10    0.00   -0.12    0.00
with 3 kg          0.00 -116.91  -28.58    0.00   -1.46    0.00
from energy        0.00 -116.91  -28.58    0.00   -1.46    0.00
```

Joint 2, the shoulder, has the hardest work, and most of it is for the arm itself. The first
joint has nothing to do. Its axis is vertical, all the weights are parallel to it, and the
product of parallel lines is zero.

The third row comes from a calculation without any force. If a joint turns by a small angle,
the potential energy of all weights changes, and the quotient is the torque. Both agree.

Then the arm swings to another pose in 0.8 seconds, without the part:

```rust
// From one pose to another in 0.8 s, starting and ending at rest.
let (from, to) = (reaching, [1.5, 0.1, -0.2, 0.5, 0.9, -1.0]);
let duration = 0.8;
let movement = |time: f64| {
    let t = time / duration;
    let way = t * t * t * (10.0 - t * (15.0 - 6.0 * t));
    let rate = 30.0 * (t * (1.0 - t)).powi(2) / duration;
    let acceleration =
        60.0 * t * (1.0 - t) * (1.0 - 2.0 * t) / (duration * duration);
    let times = |x: f64| array::from_fn(|i| (to[i] - from[i]) * x);
    Movement {
        angles: array::from_fn(|i| from[i] + (to[i] - from[i]) * way),
        rates: times(rate),
        accelerations: times(acceleration),
    }
};
let (mut work, mut largest) = (0.0, [0.0_f64; 6]);
let steps = 1000;
for k in 0..steps {
    let now = movement(duration * (f64::from(k) + 0.5) / f64::from(steps));
    let torques = arm.torques(&links, &now, GRAVITY, Line::default());
    let power: f64 = torques.iter().zip(now.rates).map(|(t, w)| t * w).sum();
    work += power * duration / f64::from(steps);
    for (max, torque) in largest.iter_mut().zip(torques) {
        *max = max.max(torque.abs());
    }
}
println!("fast, largest  {}", row(largest));
```

```text
fast, largest    103.63  147.02   24.07    0.26    0.30    0.01

work of the joints: 60.914 J, change of the potential energy: 60.914 J
```

At rest, the first joint needed nothing, and now it needs 104 N m, to start the arm and to
stop it. The shoulder needs 1.7 times as much as for holding. A designer chooses motors
by these numbers, not by the weight. The last line is the check once more: the work of all
joints during the movement is what the arm has gained in height, since it stands still
before and after.

A controller for a real robot runs this calculation a thousand times per second and gives
the result to the motors. A slower loop corrects only what the model got wrong. For such
purposes there are good libraries. Pinocchio, for example, is written in C++ and uses
*spatial vectors*, columns of six numbers. If you compare its formulas with ours, you will
recognize every line. The library gafro (Appendix A) does the same with geometric algebra.

## Common confusions

**"The Jacobian maps to the velocity of the tool."** To the velocity as a bivector, whose
moment is the velocity of the point at the origin. Many books use the velocity of the tool
point instead. Both are correct, and mixing them is a popular mistake.

**"The axes in the product have to be updated while the arm moves."** In the product of
exponentials they are the axes at home, always. The present axes are needed for velocities
and forces.

**"A singular position is a flaw of the calculation."** It belongs to the arm. Different
coordinates do not help. A seventh joint does.

**"With more joints than six there is no solution any more."** There are more solutions, a
whole curve of them. `reach` works for them without a change, and the damping chooses a
small step.

## Summary

- An arm is described by its axes at home and the pose of its tool. Its motion is a product
  of exponentials.
- The velocity of the tool is the sum of the present axes, times the rates. These lines are
  the columns of the Jacobian.
- The angles for a pose come from an iteration with linear equations, or for a wrist with
  three axes through a point, from a formula with eight solutions.
- If the lines depend on each other, the arm is in a singular position, and close to it the
  joints have to race.
- A force is a line. Its torque on a joint is the product $\vee$ with the axis.
- The method of Newton and Euler passes velocities outward and forces inward. The energy
  balance tests it, except for forces that do no work. The equations of Lagrange test the rest.

## Exercises

1. Describe an arm with two joints in a plane, with links of 1 m, as an `Arm<2>`. Compute the
   position of the tool with `pose` and compare it with sine and cosine. *Hint:* two parallel
   axes along $\mathbf{e}_3$.

2. For which angles is the arm of Exercise 1 singular? *Hint:* in the plane, the velocity of
   the tool has two components. When do both joints move it in the same direction?

3. Give the robot a rail: a joint that slides along $\mathbf{e}_2$, before the first axis.
   *Hint:* its axis is a `Line` with the direction zero and the moment $\mathbf{e}_2$. With
   seven joints, what does `reach` do?

4. Which of the eight solutions is the closest to the present angles? Write the function that
   finds it. *Hint:* the largest difference of an angle decides about the time. Think of
   angles that differ by a full turn.

5. Compute the torques for holding the empty arm from the product of lines alone, without
   `torques`. *Hint:* for each joint, sum up $-L_i' \vee W_j$ over all links $j \ge i$.

6. Let the arm fall: at rest in the pose `reaching`, with motors switched off, what are the
   accelerations of the joints? *Hint:* the torques depend linearly on the accelerations.
   Call `torques` once with zero, and six times with one acceleration equal to 1. Then
   solve six equations.
