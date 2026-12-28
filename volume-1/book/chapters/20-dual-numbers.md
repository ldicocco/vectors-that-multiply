# Chapter 20 · Dual Numbers and Derivatives

How do you get the derivative of a function in a program? You can work it out on paper and
type it in, and make a mistake. You can compare two nearby values, and then either the step
is too large and the answer is inaccurate, or it is too small and rounding errors take over.
There is a third way, which is exact, needs no paper, and is hiding in the smallest algebra
of Chapter 11: the one with a single basis vector that squares to zero.

Write $\varepsilon$ for that vector, and add a little of it to $x$. Then
$(x + \varepsilon)^2 = x^2 + 2x\thinspace \varepsilon$, with nothing left over, because
$\varepsilon^2 = 0$. The coefficient of $\varepsilon$ is the derivative of $x^2$. It is no
coincidence, and it works for every function you can program.

**In this chapter you will learn:**

- how $\varepsilon^2 = 0$ turns the product rule and the chain rule into arithmetic;
- why this beats the comparison of nearby values, with a plot of the errors;
- how the trait `Real` lets one formula run on numbers and on dual numbers;
- how to find roots, second derivatives and gradients in the same way;
- what a multivector with dual coefficients is good for.

## The smallest algebra

The algebra $\mathcal{G}(0,0,1)$ has two blades, 1 and $\varepsilon$. Its elements
$a + b\thinspace \varepsilon$ are called **dual numbers**. Their product is

$$
(a + a'\varepsilon)(b + b'\varepsilon) = ab + (a'b + ab')\thinspace \varepsilon
$$

The term $a'b'\varepsilon^2$ has vanished. Now read $a$ and $b$ as the values of two
functions, and $a'$ and $b'$ as their derivatives. Then the coefficient of $\varepsilon$ is
the derivative of the product, by the product rule that you learned in school. Nobody has
put it in. It is what remains of the ordinary rules of multiplication when second-order
terms are zero.

Take powers. By the same argument $(x + \varepsilon)^n = x^n + n x^{n-1}\varepsilon$, and
for any function that is given by a power series,

$$
f(x + \varepsilon) = f(x) + f'(x)\thinspace \varepsilon
$$

It is tempting to think of $\varepsilon$ as a "very small number". That is a good way to
remember the formulas, and Leibniz calculated in this way more than three hundred years ago.
But nothing here is small or approximate. $\varepsilon$ is a basis vector, and the square of
this basis vector is zero.

## The type `Dual`

We could use the general engine with this algebra. A type with two named fields is easier to
read and faster, for the same reasons as `Even2` in Part I:

```rust
/// A number `value + slope ε` with `ε² = 0`.
///
/// A function computed with dual numbers carries its derivative along:
///
/// ```
/// use bladeworks::Dual;
///
/// let x = Dual::variable(3.0);
/// let y = x * x;
/// assert_eq!((y.value, y.slope), (9.0, 6.0));
/// ```
///
/// Dual numbers are ordered by value first. If the values are equal, the slopes decide,
/// as if `ε` were a positive number smaller than all others.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Dual<T = f64> {
    /// The value of the function.
    pub value: T,
    /// The value of its derivative.
    pub slope: T,
}

impl<T: Real> Dual<T> {
    /// The variable itself: its derivative is 1.
    pub const fn variable(value: T) -> Self {
        Self {
            value,
            slope: T::ONE,
        }
    }

    /// A constant: its derivative is 0.
    pub const fn constant(value: T) -> Self {
        Self {
            value,
            slope: T::ZERO,
        }
    }
}
```

The product is the formula from above:

```rust
impl<T: Real> Mul for Dual<T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            value: self.value * rhs.value,
            slope: self.slope * rhs.value + self.value * rhs.slope,
        }
    }
}
```

Is this really the geometric algebra with one null vector? A claim like this should be a
test. It defines the algebra with the macro of Chapter 11 and compares:

```rust
algebra! {
    /// One basis vector, with the square 0.
    Tiny: [eps = 0]
}

#[test]
fn dual_numbers_are_a_geometric_algebra() {
    let pair = |x: Dual| {
        let terms = [(Blade::SCALAR, x.value), (Blade::vector(0), x.slope)];
        terms.into_iter().collect::<Multivector<Tiny>>()
    };
    let mut random = Random::new(61);
    for _ in 0..100 {
        let [a, b] = std::array::from_fn(|_| Dual {
            value: random.between(-1.0, 1.0),
            slope: random.between(-1.0, 1.0),
        });
        assert_eq!(pair(a + b), pair(a) + pair(b));
        assert_close!(pair(a * b), pair(a) * pair(b));
    }
}
```

For the other functions we need the **chain rule**. If a function $g$ is applied to a dual
number, then

$$
g(a + a'\varepsilon) = g(a) + g'(a)\thinspace a'\thinspace \varepsilon
$$

Each function of the pocket calculator therefore needs one line that knows its derivative.
For all of this volume, these are the only derivatives that anybody has worked out on paper:

```rust
impl<T: Real> Dual<T> {
    /// The chain rule: the outer function's value here, and its derivative here.
    fn chain(self, value: T, derivative: T) -> Self {
        Self {
            value,
            slope: derivative * self.slope,
        }
    }
}

impl<T: Real> Div for Dual<T> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        let inverse = T::ONE / rhs.value;
        self * rhs.chain(inverse, -inverse * inverse)
    }
}

impl<T: Real> Real for Dual<T> {
    fn sqrt(self) -> Self {
        let root = self.value.sqrt();
        self.chain(root, T::from(0.5) / root)
    }

    fn exp(self) -> Self {
        let power = self.value.exp();
        self.chain(power, power)
    }

    fn ln(self) -> Self {
        self.chain(self.value.ln(), T::ONE / self.value)
    }

    fn sin(self) -> Self {
        self.chain(self.value.sin(), self.value.cos())
    }

    fn cos(self) -> Self {
        self.chain(self.value.cos(), -self.value.sin())
    }
}
```

Everything else is composed of them. If your formula uses products, quotients, roots and
sines, each operation passes on its value and its slope to the next one, and at the end you
have both for the whole formula.

## One formula, two kinds of numbers

Chapter 12 introduced the trait `Real` for numbers with division, roots and sines. `f64`
implements it, and `Dual` does too. So a function that is written for any `Real` accepts
both:

```rust
/// One formula for every kind of number: `f(2) = 0.2`, and the slope there is `-0.16`.
fn f<T: Real>(x: T) -> T {
    T::ONE / (T::ONE + x * x)
}
```

```rust
println!("f(2)     = {}", f(2.0));
println!("f(2 + ε) = {:.2}", f(Dual::variable(2.0)));
```

```text
f(2)     = 0.2
f(2 + ε) = (0.20 - 0.16 ε)
```

With `2.0` you get a number. With $2 + \varepsilon$ you get the number and the slope. By
hand, the derivative of $1/(1 + x^2)$ is $-2x/(1 + x^2)^2$, and this is $-4/25 = -0.16$ at
$x = 2$.

The price is a small loss of comfort. A plain `1.0` in the formula would be an `f64`, so
constants have to be written `T::ONE` or `T::from(0.5)`. In return, the function works for
types that did not exist when you wrote it.

If you only want the slope, there is a short function for it:

```rust
/// The derivative of a function at `x`.
///
/// The number type of `x` is free, so the derivative of a derivative works as well:
///
/// ```
/// use bladeworks::dual::derivative;
///
/// // The second derivative of x³ is 6x.
/// assert_eq!(derivative(|x| derivative(|y| y * y * y, x), 2.0), 12.0);
/// ```
pub fn derivative<T: Real>(f: impl Fn(Dual<T>) -> Dual<T>, x: T) -> T {
    f(Dual::variable(x)).slope
}
```

### How good are the alternatives?

The usual way to a derivative without paper is a difference. Take a small step $h$ and
compute $\big(f(x + h) - f(x)\big)/h$, or better, step to both sides and compute
$\big(f(x + h) - f(x - h)\big)/(2h)$. How small should $h$ be?

```rust
let exact = derivative(f, 2.0);
println!("\nstep     one-sided   two-sided");
for exponent in (1..=13).step_by(2) {
    let h = 10_f64.powi(-exponent);
    let one_sided = (f(2.0 + h) - f(2.0)) / h;
    let two_sided = (f(2.0 + h) - f(2.0 - h)) / (2.0 * h);
    let error = |slope: f64| (slope - exact).abs();
    println!(
        "{h:<8.0e} {:<11.0e} {:.0e}",
        error(one_sided),
        error(two_sided)
    );
}
```

```text
step     one-sided   two-sided
1e-1     8e-3        4e-4
1e-3     9e-5        4e-8
1e-5     9e-7        5e-12
1e-7     9e-9        8e-11
1e-9     1e-8        1e-8
1e-11    2e-7        2e-7
1e-13    1e-4        1e-4
```

![The error of a difference first falls with the step and then rises again. The slope from dual numbers has no step.](../images/ch20-differences.svg)

Two errors work against each other. For a large step, the graph is curved between the two
points. This error falls with $h$ for the one-sided difference, and with $h^2$ for the
two-sided one. For a small step, the two values agree in most of their digits, and the
subtraction leaves only the last ones, which are rounding errors. Divided by a tiny $h$,
they become large. The best possible result has about eight correct digits with the
one-sided formula and eleven with the other, and you only reach it if you know the right
step.

Dual numbers have no step. The result is as accurate as the formula itself, about 16 digits.
They also need only one evaluation of the function, although each operation costs about
three times as much.

## Finding roots

A ball of wood floats in water. Its density is 0.6 times that of water. How deep does it
sink? By the principle of Archimedes, the part below the surface has 0.6 times the volume of
the ball. For a depth $h$, in units of the radius, this leads to the equation

$$
h^2\thinspace (3 - h) = 2.4
$$

There is a formula for equations of the third degree, but nobody wants to use it. **Newton's
method** finds the solution numerically. Start with a guess, follow the tangent to the point
where it crosses zero, and repeat from there. For the tangent you need the slope, and that
is usually the annoying part, because the user of such a function has to supply a second
function with the derivative. Not here:

```rust
/// A root of `f` near `start`, by Newton's method.
///
/// `None` if the steps do not settle within 50 rounds, or if a tangent is level and
/// never comes down to zero.
pub fn find_root(f: impl Fn(Dual) -> Dual, start: f64) -> Option<f64> {
    let mut x = start;
    for _ in 0..50 {
        let y = f(Dual::variable(x));
        if y.value == 0.0 {
            return Some(x);
        }
        // Follow the tangent down to zero.
        let step = y.value / y.slope;
        x -= step;
        if !x.is_finite() {
            return None;
        }
        // Each step squares the error, so after a tiny one there is nothing left to do.
        if step.abs() <= 1e-9 * x.abs().max(1.0) {
            return Some(x);
        }
    }
    None
}
```

```rust
// A ball of wood, 0.6 times as dense as water, floats in it. How deep does it sink,
// in units of its radius?
let depth = find_root(|h| h * h * (Dual::from(3.0) - h) - Dual::from(2.4), 1.0);
println!("\ndepth {:.6}", depth.ok_or("no root")?);
```

```text
depth 1.134138
```

The ball sinks to a little more than its middle. Close to a root, Newton's method doubles
the number of correct digits with each step, so a handful of steps is enough. It has no such
guarantee far away from the root. The tangent may lead anywhere, or nowhere if it is level.
Therefore the function gives up after 50 steps and returns an `Option`. We will need it in
Chapter 23, where it tells us the position of a satellite.

## Derivatives of derivatives

`Dual<T>` has a type parameter, and `Dual<f64>` implements `Real`. So `Dual<Dual<f64>>` is a
type, and it implements `Real` as well. It has four numbers in it, and one of them is the
second derivative. You do not have to think about which one. The function `derivative`
accepts any `Real`, so you can call it inside itself.

Two argon atoms attract each other at large distances and repel each other when they touch.
A common model for the energy at the distance $r$ is

$$
U(r) = 4u\left(\left(\frac{s}{r}\right)^{12} - \left(\frac{s}{r}\right)^{6}\right)
$$

with $u = 1.654 \cdot 10^{-21}$ J and $s = 0.3405$ nm for argon. In code:

```rust
/// The energy of two argon atoms at a distance in nanometers, in units of 10⁻²¹ J.
fn energy<T: Real>(distance: T) -> T {
    let (depth, size) = (T::from(1.654), T::from(0.3405));
    let ratio = size / distance;
    let cube = ratio * ratio * ratio;
    let sixth = cube * cube;
    T::from(4.0) * depth * (sixth * sixth - sixth)
}
```

At which distance do the atoms rest, and how fast do they vibrate? At rest the slope of the
energy is zero. The curvature of the energy there is the stiffness $k$ of a spring that
would do the same, and a spring with the stiffness $k$ and the mass $m$ oscillates with the
frequency $\sqrt{k/m}/2\pi$. (For two equal atoms that move against each other, $m$ is half
the mass of one.) So we need the root of a first derivative, for which Newton's method needs
the second, and then the second derivative itself:

```rust
// At rest, the slope of the energy is zero. The second derivative is the stiffness
// of the bond, and the stiffness gives the frequency.
let rest = find_root(|r| derivative(energy, r), 0.35).ok_or("no rest position")?;
let stiffness = 1e-3 * derivative(|r| derivative(energy, r), rest);
let reduced_mass = 0.5 * 39.948 * 1.660_54e-27;
let frequency = (stiffness / reduced_mass).sqrt() / TAU;
println!(
    "\nargon: {rest:.4} nm apart, energy {:.3}e-21 J",
    energy(rest)
);
println!(
    "stiffness {stiffness:.3} N/m, frequency {:.2} THz",
    1e-12 * frequency
);
```

```text
argon: 0.3822 nm apart, energy -1.654e-21 J
stiffness 0.815 N/m, frequency 0.79 THz
```

The distance is $\sqrt[6]{2}\thinspace s$, as you can check on paper, and the energy there is $-u$.
The atoms vibrate almost a million million times per second. In the whole calculation, the
formula for the energy appears once.

## Several variables

The slope of a function of two variables is different in every direction. Appendix D
introduces the **gradient**, the vector whose components are the slopes along the axes. To
get it, run the function twice. In the first run $x$ is the variable and $y$ a constant, in
the second run it is the other way around:

```rust
/// The gradient of a function of the plane: the vector of its slopes along `e1`, `e2`.
pub fn gradient(f: impl Fn(Dual, Dual) -> Dual, at: Vector2) -> Vector2 {
    let (x, y) = (Dual::constant(at.x), Dual::constant(at.y));
    Vector2::new(
        f(Dual::variable(at.x), y).slope,
        f(x, Dual::variable(at.y)).slope,
    )
}
```

Volume 2, Chapter 15 will pass the energy of a pendulum to this function, and get the
pendulum's motion back.

For a function of $n$ variables you need $n$ runs. That is fine for two or for ten. A neural
network has millions of variables, and there one uses the chain rule in the opposite
direction. The program first computes the value and keeps a record of all steps, and then
goes through the record from the end to the beginning, asking each step how strongly it
influences the result. One such pass gives all the slopes at once, at the price of the
memory for the record. This is called *reverse mode*, or backpropagation, and dual numbers
are the *forward mode* of the same idea, **automatic differentiation**.

## Multivectors with slopes

The engine of Chapter 12 accepts any `Scalar` as a coefficient. `Dual` is one, so
`Multivector<G3, Dual>` exists without a single new line. What does it mean? Every
coefficient is a value with its rate of change. If the variable is the time, then a vector
with dual coefficients is a position *and* a velocity.

Take a rotor whose angle depends on time, and let the time be $2 + \varepsilon$:

```rust
// A wheel that makes 0.5 radians per second, at the time 2 s + ε.
let time = Dual::variable(2.0);
let half = Dual::from(0.5 * 0.5) * time;
let [e1, e2] = [0, 1].map(Multivector::<G3, Dual>::basis);
let rotor = Multivector::from(half.cos()) - e1 * e2 * half.sin();
let point = e1 * Dual::from(3.0);
println!("\nx = {:.4}", (rotor * point * rotor.reverse()).grade(1));
```

```text
x = (1.6209 - 1.2622 ε) e1 + (2.5244 + 0.8105 ε) e2
```

The wheel turns at $\omega = 0.5$ radians per second, so after 2 seconds the angle is 1. The
values are $3\cos 1$ and $3\sin 1$. The slopes should be the velocity, and by Chapter 5 this
is $\mathbf{x}\thinspace \omega I$, the position turned by a quarter turn and multiplied by 0.5:
$(-0.5 \cdot 2.5244,\enspace  0.5 \cdot 1.6209)$. They are.

Nobody has told the sandwich product about derivatives. It multiplies coefficients, and
these know what to do. The next chapter differentiates curves and fields in this way.

## At work: how far can the result be off?

**Physics.** You measure the length and the period of a pendulum and calculate the
acceleration of free fall, $g = 4\pi^2 l/T^2$. The length is $0.994 \pm 0.001$ m, the period
$2.000 \pm 0.005$ s. How reliable is $g$? For small errors, the function is as good as its
tangent. An error in one input changes the result by the *slope* in this input times the
error. If the errors are independent of each other, they combine like the sides of a right
triangle, since they will rarely push in the same direction with full strength. So the total
error is the length of a vector, and its components are slopes times errors:

```rust
/// A measured quantity: its value, and how far it may be off.
type Measured = (f64, f64);

/// Prints a result with the error that comes from each input, and from both together.
fn report(name: &str, f: impl Fn(Dual, Dual) -> Dual, a: Measured, b: Measured) {
    let value = f(a.0.into(), b.0.into()).value;
    let slopes = gradient(f, Vector2::new(a.0, b.0));
    let errors = Vector2::new(slopes.x * a.1, slopes.y * b.1);
    println!("{name} = {value:.3} ± {:.3}", errors.length());
    println!("    from the first input  {:+.3}", errors.x);
    println!("    from the second input {:+.3}", errors.y);
}
```

```rust
// The acceleration of free fall, from the length and the period of a pendulum.
let gravity = |length: Dual, period: Dual| {
    Dual::from(4.0 * PI * PI) * length / (period * period)
};
report("g", gravity, (0.994, 0.001), (2.000, 0.005));

// The focal length of a lens in mm, from the distances of object and image.
let focal = |object: Dual, image: Dual| object * image / (object + image);
report("f", focal, (300.0, 2.0), (150.0, 1.0));
```

```text
g = 9.810 ± 0.050
    from the first input  +0.010
    from the second input -0.049
f = 100.000 ± 0.497
    from the first input  +0.222
    from the second input +0.444
```

The result is $9.81 \pm 0.05$. More useful than this number are the lines below it. The
error comes almost completely from the period. Buying a better ruler would be a waste of
money. Measure 20 periods instead of one, and the clock error is divided by 20.

For the lens, the image distance matters twice as much as the object distance, although it
is known twice as precisely.

**Computer science.** The same works for programs that are not a formula in one line.
Chapter 19 found a receiver from three distances, with spheres, outer products and a square
root. We make the function generic, and change nothing else:

```rust
/// The receiver of Chapter 19, from its distances to three transmitters.
fn locate<T: Real>(distances: [T; 3]) -> Option<[T; 3]> {
    let transmitters = [[0.0, 0.0, 1.0], [18.0, 3.0, 1.0], [6.0, 11.0, 5.0]];
    let meet = transmitters
        .iter()
        .zip(distances)
        .map(|(center, radius)| {
            Multivector::<Cga3, T>::sphere(center.map(T::from), radius)
        })
        .fold(Multivector::from(T::ONE), Multivector::wedge);
    meet.points().map(|[_, low]| low)
}
```

```rust
println!("\none millimeter more in       moves the receiver by (mm)");
let distances = [10.0, 13.0, 5.0];
for (i, name) in ["first", "second", "third"].into_iter().enumerate() {
    let mut inputs = distances.map(Dual::constant);
    inputs[i] = Dual::variable(distances[i]);
    let place = locate(inputs).ok_or("the spheres do not meet")?;
    let slope = Vector3::from(place.map(|x| x.slope));
    println!("the {name:<6} distance    {slope:.3}");
}
```

```text
one millimeter more in       moves the receiver by (mm)
the first  distance    0.397 e1 + 0.952 e2 - 0.714 e3
the second distance    -0.825 e1 + 0.619 e2 - 0.464 e3
the third  distance    -1.250 e3
```

If the third distance is too long by 1 mm, the receiver seems to be 1.25 mm lower. In
Chapter 19 we saw this by trying: 10 cm made a difference of 13 cm. You can check the table
by hand. If the first distance grows by 1 mm and the other two stay, then the movement must
take the receiver away from the first transmitter by 1 mm. The unit vector from the
transmitter to the receiver is $(0.6, 0.8, 0)$, and indeed
$0.6 \cdot 0.397 + 0.8 \cdot 0.952 = 1$.

Tables like this tell an engineer where to put the transmitters. A robot arm uses them to
find out how its hand moves if one joint turns, and in Volume 4 a program improves its own
parameters with them.

## What can go wrong

Dual numbers differentiate the *program*, not the mathematical function that you had in
mind. Usually the two agree. Some cases deserve attention:

- **Corners.** The function $|x|$ has no derivative at 0. A program with an `if` takes one
  of its branches there, and you get the slope of this branch without a warning. The library
  orders dual numbers by value first and then by slope, as if $\varepsilon$ were a tiny
  positive number. So at a corner you get the slope to the right.
- **Infinite slopes.** The square root is vertical at 0. The slope of `sqrt` at
  $0 + \varepsilon$ is infinite, and later operations may turn it into `NaN`. This happens
  in practice when you take the length of a vector that is zero.
- **Loops that stop early.** An iteration that stops when the *value* is accurate enough may
  have a slope that is not. It is better to differentiate the equation that the loop has
  solved. Chapter 23 does so for a satellite's orbit.

## Common confusions

**"Is $\varepsilon$ a small number, like $10^{-10}$?"** No. No `f64` other than zero squares
to zero without rounding. $\varepsilon$ is a separate direction, and its coefficient is
never added to the value.

**"Are these the dual of Chapter 7?"** No, and they are not the dual quaternions of Chapter
18 either, although these *contain* them. The word "dual" has too many jobs. Here it only
means "in two parts".

**"Why do I get an error for `2.0 * x`?"** Because `2.0` is an `f64` and `x` is a `T`. Write
`T::from(2.0) * x`, or `x + x`.

**"The slope is zero. Is that a bug?"** Perhaps. Look for a variable that was made with
`Dual::constant`, or by `Dual::from`, where you meant `Dual::variable`.

## Summary

- A dual number $a + a'\varepsilon$ with $\varepsilon^2 = 0$ carries a value and a slope.
  Its product is the product rule, and $f(x + \varepsilon) = f(x) + f'(x)\thinspace \varepsilon$.
- Write a formula once for any `Real`. With `f64` it gives values, with `Dual` also exact
  derivatives.
- Differences of nearby values lose at least five of the 16 digits, and need a well-chosen
  step.
- Newton's method needs only the function. Second derivatives come from dual numbers of dual
  numbers. A gradient takes one run per variable.
- A multivector with dual coefficients is an element with its rate of change.
- The slope times the error of an input is the error it causes in the result.

## Exercises

1. By hand: compute $1/(2 + \varepsilon)$ by multiplying the numerator and the denominator
   by $2 - \varepsilon$. Compare it with the derivative of $1/x$ at 2.
   *Hint:* what is $(2 + \varepsilon)(2 - \varepsilon)$?

2. Add the tangent function to your copy of `Real`, once with a derivative of its own and
   once as sine over cosine. Do both give the same slopes?
   *Hint:* the derivative of $\tan x$ is $1 + \tan^2 x$.

3. Where does the curve $x^3 - 2x^2 - x + 1$ have horizontal tangents? Use `find_root` on
   the derivative, and find out with the second derivative which point is a maximum.
   *Hint:* sketch the curve first, to have good starting values.

4. An object at the distance $a$ from a lens of focal length $f$ has its image at
   $b = fa/(a - f)$. Plot, or tabulate, $b$ and its slope for $f = 50$ mm and $a$ from 60 mm
   to 1 m. Why is it difficult to focus on near objects?
   *Hint:* what does a slope of $-25$ mean if the object moves by a millimeter?

5. Pass the function $\sqrt{x^2}$ to `derivative` at $x = -1$, $x = 1$ and $x = 0$. Explain
   all three results.
   *Hint:* the chain rule multiplies $0.5/0$ by something.

6. Use `Multivector<Pga2, Dual>` for a rotation around the point $(4, 4)$ whose angle is
   $t = 0 + \varepsilon$, and move the origin with it. Which velocity do you get? Which
   point has the velocity zero?
   *Hint:* the rotor is $1 - \frac12\varepsilon P$.
