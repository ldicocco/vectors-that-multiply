# Dual Numbers and Derivatives

How do you get the derivative of a function in a program? You can work it out on paper and
type it in, and make a mistake. You can compare two nearby values, and then either the step
is too large and the answer is inaccurate, or it is too small and rounding errors take over.
There is a third way, which is exact, needs no paper, and is hiding in the smallest algebra
of Chapter 11: the one with a single basis vector that squares to zero.

Write $\varepsilon$ for that vector, and add a little of it to $x$. Then
$(x + \varepsilon)^2 = x^2 + 2x\,\varepsilon$, with nothing left over, because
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
$a + b\,\varepsilon$ are called **dual numbers**. Their product is

$$
(a + a'\varepsilon)(b + b'\varepsilon) = ab + (a'b + ab')\,\varepsilon
$$

The term $a'b'\varepsilon^2$ has vanished. Now read $a$ and $b$ as the values of two
functions, and $a'$ and $b'$ as their derivatives. Then the coefficient of $\varepsilon$ is
the derivative of the product, by the product rule that you learned in school. Nobody has
put it in. It is what remains of the ordinary rules of multiplication when second-order
terms are zero.

Take powers. By the same argument $(x + \varepsilon)^n = x^n + n x^{n-1}\varepsilon$, and
for any function that is given by a power series,

$$
f(x + \varepsilon) = f(x) + f'(x)\,\varepsilon
$$

It is tempting to think of $\varepsilon$ as a "very small number". That is a good way to
remember the formulas, and Leibniz calculated in this way more than three hundred years ago.
But nothing here is small or approximate. $\varepsilon$ is a basis vector, and the square of
this basis vector is zero.

## The type `Dual`

We could use the general engine with this algebra. A type with two named fields is easier to
read and faster, for the same reasons as `Even2` in Part I:

```rust
{{#include ../../../bladeworks/src/dual.rs:dual}}
```

The product is the formula from above:

```rust
{{#include ../../../bladeworks/src/dual.rs:product}}
```

Is this really the geometric algebra with one null vector? A claim like this should be a
test. It defines the algebra with the macro of Chapter 11 and compares:

```rust
{{#include ../../../bladeworks/src/dual.rs:same_algebra}}
```

For the other functions we need the **chain rule**. If a function $g$ is applied to a dual
number, then

$$
g(a + a'\varepsilon) = g(a) + g'(a)\,a'\,\varepsilon
$$

Each function of the pocket calculator therefore needs one line that knows its derivative.
For all of this volume, these are the only derivatives that anybody has worked out on paper:

```rust
{{#include ../../../bladeworks/src/dual.rs:chain}}
```

Everything else is composed of them. If your formula uses products, quotients, roots and
sines, each operation passes on its value and its slope to the next one, and at the end you
have both for the whole formula.

## One formula, two kinds of numbers

Chapter 12 introduced the trait `Real` for numbers with division, roots and sines. `f64`
implements it, and `Dual` does too. So a function that is written for any `Real` accepts
both:

```rust
{{#include ../../code/examples/ch20_derivatives.rs:formula}}
```

```rust
{{#include ../../code/examples/ch20_derivatives.rs:first}}
```

```text
{{#include ../../code/output/ch20_derivatives.txt:1:2}}
```

With `2.0` you get a number. With $2 + \varepsilon$ you get the number and the slope. By
hand, the derivative of $1/(1 + x^2)$ is $-2x/(1 + x^2)^2$, and this is $-4/25 = -0.16$ at
$x = 2$.

The price is a small loss of comfort. A plain `1.0` in the formula would be an `f64`, so
constants have to be written `T::ONE` or `T::from(0.5)`. In return, the function works for
types that did not exist when you wrote it.

If you only want the slope, there is a short function for it:

```rust
{{#include ../../../bladeworks/src/dual.rs:derivative}}
```

### How good are the alternatives?

The usual way to a derivative without paper is a difference. Take a small step $h$ and
compute $\big(f(x + h) - f(x)\big)/h$, or better, step to both sides and compute
$\big(f(x + h) - f(x - h)\big)/(2h)$. How small should $h$ be?

```rust
{{#include ../../code/examples/ch20_derivatives.rs:differences}}
```

```text
{{#include ../../code/output/ch20_derivatives.txt:4:11}}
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
h^2\,(3 - h) = 2.4
$$

There is a formula for equations of the third degree, but nobody wants to use it. **Newton's
method** finds the solution numerically. Start with a guess, follow the tangent to the point
where it crosses zero, and repeat from there. For the tangent you need the slope, and that
is usually the annoying part, because the user of such a function has to supply a second
function with the derivative. Not here:

```rust
{{#include ../../../bladeworks/src/dual.rs:newton}}
```

```rust
{{#include ../../code/examples/ch20_derivatives.rs:root}}
```

```text
{{#include ../../code/output/ch20_derivatives.txt:13}}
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
{{#include ../../code/examples/ch20_derivatives.rs:energy}}
```

At which distance do the atoms rest, and how fast do they vibrate? At rest the slope of the
energy is zero. The curvature of the energy there is the stiffness $k$ of a spring that
would do the same, and a spring with the stiffness $k$ and the mass $m$ oscillates with the
frequency $\sqrt{k/m}/2\pi$. (For two equal atoms that move against each other, $m$ is half
the mass of one.) So we need the root of a first derivative, for which Newton's method needs
the second, and then the second derivative itself:

```rust
{{#include ../../code/examples/ch20_derivatives.rs:second}}
```

```text
{{#include ../../code/output/ch20_derivatives.txt:15:16}}
```

The distance is $\sqrt[6]{2}\,s$, as you can check on paper, and the energy there is $-u$.
The atoms vibrate almost a million million times per second. In the whole calculation, the
formula for the energy appears once.

## Several variables

The slope of a function of two variables is different in every direction. Appendix D
introduces the **gradient**, the vector whose components are the slopes along the axes. To
get it, run the function twice. In the first run $x$ is the variable and $y$ a constant, in
the second run it is the other way around:

```rust
{{#include ../../../bladeworks/src/dual.rs:gradient}}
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
{{#include ../../code/examples/ch20_derivatives.rs:rotor}}
```

```text
{{#include ../../code/output/ch20_derivatives.txt:18}}
```

The wheel turns at $\omega = 0.5$ radians per second, so after 2 seconds the angle is 1. The
values are $3\cos 1$ and $3\sin 1$. The slopes should be the velocity, and by Chapter 5 this
is $\mathbf{x}\,\omega I$, the position turned by a quarter turn and multiplied by 0.5:
$(-0.5 \cdot 2.5244,\; 0.5 \cdot 1.6209)$. They are.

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
{{#include ../../code/examples/ch20_error_bars.rs:report}}
```

```rust
{{#include ../../code/examples/ch20_error_bars.rs:simple}}
```

```text
{{#include ../../code/output/ch20_error_bars.txt:1:6}}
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
{{#include ../../code/examples/ch20_error_bars.rs:locate}}
```

```rust
{{#include ../../code/examples/ch20_error_bars.rs:receiver}}
```

```text
{{#include ../../code/output/ch20_error_bars.txt:8:11}}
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
  Its product is the product rule, and $f(x + \varepsilon) = f(x) + f'(x)\,\varepsilon$.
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
