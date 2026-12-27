# Chapter 20 · Dual Numbers and Derivatives

> [!NOTE]
> **Sketch.** This chapter is planned, not written; its code exists. *Builds on:* Chapters 11
> and 12. *Library:* `dual`, `scalar`. *Programs:* `ch20_derivatives`,
> `ch20_error_bars` (headless).

How do you get the derivative of a function in a program? You can work it out on paper and type
it in, and make a mistake. You can compare two nearby values, and then either the step is too
large and the answer is inaccurate, or it is too small and rounding errors take over. There is
a third way, which is exact, needs no paper, and is hiding in the smallest algebra of
Chapter 11: the one with a single basis vector that squares to zero.

Write $\varepsilon$ for that vector, and add a little of it to $x$. Then
$(x + \varepsilon)^2 = x^2 + 2x\thinspace \varepsilon$, with nothing left over, because
$\varepsilon^2 = 0$. The coefficient of $\varepsilon$ is the derivative of $x^2$. It is no
coincidence, and it works for every function you can program.

**In this chapter you will learn:**

- how $\varepsilon^2 = 0$ turns the product rule and the chain rule into arithmetic;
- why this beats finite differences, with a plot of both errors;
- how the trait `Real` lets one formula run on numbers and on dual numbers;
- gradients of functions of several variables;
- what a multivector with dual coefficients is good for.

## The smallest algebra

$\mathcal{G}(0,0,1)$ has two blades, 1 and $\varepsilon$. For any function given by a power
series,

$$
f(x + \varepsilon) = f(x) + f'(x)\thinspace \varepsilon
$$

because every higher power of $\varepsilon$ vanishes. The product of two dual numbers is the
product rule:

$$
(a + a'\varepsilon)(b + b'\varepsilon) = ab + (a'b + ab')\thinspace \varepsilon
$$

## The type `Dual`

The module `dual` stores the two numbers as `value` and `slope`. `Dual::variable(x)` is
$x + \varepsilon$, and `Dual::constant(x)` has slope zero. Every elementary function goes
through one private method, `chain`, that takes the value and the derivative of the outer
function; the chain rule is written once. The section walks through `Mul`, `Div` and the
implementation of `Real`, and explains why `Dual` compares by value only.

## One formula, two kinds of numbers

Chapter 12 made the engine generic over `Scalar`. `Real` adds division, roots and the elementary
functions, and both `f64` and `Dual` implement it. A function written as
`fn f<T: Real>(x: T) -> T` therefore returns its value for one type and its derivative for the
other. What this costs: numbers in the formula must be written `T::from(0.5)`.

## Gradients

A function of two variables needs two runs, each with $\varepsilon$ on one variable; the
function `gradient` does that and returns a `Vector2`. Volume 2, Chapter 15 passes it the energy
of a pendulum and gets the pendulum's motion back. The number of runs grows with the number of
variables, which is why machine learning works backward through the computation instead; a
paragraph says how, and stops.

## Multivectors with slopes

`Multivector<A, Dual>` exists already, without a line of new code. A rotor whose angle is
`Dual::variable(t)` turns a vector into its new position *and* its velocity. The chapter checks
the result against the formula of Chapter 5, velocity = position times $\omega I$.

## At work: slopes that matter

- **Computer science:** `ch20_derivatives` compares three ways to differentiate, and finds
  roots with Newton's method for any `Real` function, without asking for a derivative.
- **Physics:** `ch20_error_bars` propagates measurement errors: how much does the period of a
  pendulum, or the focal length of a lens, change when one length is off by a millimeter?

## Open questions

- Second derivatives need duals of duals, and `Dual` is fixed to `f64`. Make it `Dual<T = f64>`?
  Volume 2, Chapter 14 wants second derivatives of a potential energy.
- `Dual` is a type of its own, not `Multivector<Dn>` for a one-vector algebra: simpler to read
  and faster. The chapter should prove the equivalence with a test, as Chapter 12 does for the
  plane.
- `Display` for multivectors with dual coefficients prints terms that are zero; decide whether
  to improve it.
