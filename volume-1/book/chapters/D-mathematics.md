# Appendix D · Mathematics Refresher

This appendix collects the school mathematics that the chapters use without explanation. It
is for looking things up, not for reading from beginning to end. If most of it looks
familiar, you are prepared.

## Angles

Mathematics measures angles in **radians**: the length of the arc on a circle of radius 1. A
full turn is $2\pi \approx 6.283$, a right angle $\pi/2$, and 1 radian is about 57.3°.

$$
\text{radians} = \text{degrees} \cdot \frac{\pi}{180}
$$

Rust's functions expect radians. `f64::to_radians` and `f64::to_degrees` convert, and
`std::f64::consts` has `PI`, `TAU` $= 2\pi$ and `FRAC_PI_2` $= \pi/2$.

The point on the unit circle at the angle $\theta$, counted counterclockwise from the
horizontal axis, has the coordinates $(\cos\theta, \sin\theta)$. From this picture you can
read most of what is needed:

| $\theta$ | 0 | 30° | 45° | 60° | 90° | 180° |
|---|---|---|---|---|---|---|
| $\cos\theta$ | 1 | $\frac{\sqrt3}{2}$ | $\frac{1}{\sqrt2}$ | $\frac12$ | 0 | $-1$ |
| $\sin\theta$ | 0 | $\frac12$ | $\frac{1}{\sqrt2}$ | $\frac{\sqrt3}{2}$ | 1 | 0 |

$$
\cos^2\theta + \sin^2\theta = 1, \qquad \cos(-\theta) = \cos\theta, \qquad \sin(-\theta) = -\sin\theta
$$

$$
\cos(\alpha + \beta) = \cos\alpha\cos\beta - \sin\alpha\sin\beta, \qquad \sin(\alpha + \beta) = \sin\alpha\cos\beta + \cos\alpha\sin\beta
$$

You need not remember the second line: Chapter 5 derives it in one step.

The **tangent** is $\sin\theta/\cos\theta$, the slope of the line at the angle $\theta$. To
find the angle of a point $(x, y)$, use `y.atan2(x)`. It gives the correct result in all
four quadrants, between $-\pi$ and $\pi$, while the arctangent of $y/x$ does not.

In a triangle with the sides $a$, $b$, $c$ and the angle $\gamma$ between $a$ and $b$, the **law
of cosines** is $c^2 = a^2 + b^2 - 2ab\cos\gamma$. For $\gamma = 90°$ it is Pythagoras'
theorem.

## Vectors and matrices

A vector of the plane is a pair of numbers, and an arrow. Adding vectors means adding
components, or placing arrows one after the other. The length is
$|\mathbf{a}| = \sqrt{a_1^2 + a_2^2}$. The dot product is
$a_1 b_1 + a_2 b_2 = |\mathbf{a}||\mathbf{b}|\cos\theta$ and is zero for perpendicular
vectors. In space there is a third component, and nothing else changes.

A **unit vector** has the length 1. Every vector except zero can be scaled to one: divide it
by its length.

A **linear map** $f$ satisfies $f(\mathbf{a} + \mathbf{b}) = f(\mathbf{a}) + f(\mathbf{b})$
and $f(s\mathbf{a}) = s f(\mathbf{a})$. It is known completely if you know what it does to
the basis vectors. A **matrix** lists these images as its columns:

$$
\begin{pmatrix} a & b \cr  c & d \end{pmatrix} \begin{pmatrix} x \cr  y \end{pmatrix} = \begin{pmatrix} ax + by \cr  cx + dy \end{pmatrix}
$$

The first column $(a, c)$ is the image of $\mathbf{e}_1$, the second that of $\mathbf{e}_2$.
The product of two matrices describes doing the right one first and then the left one, and
the order matters.

The **determinant** $ad - bc$ is the factor by which the map changes areas. Chapter 3 finds
it from three rules, and Chapter 13 generalizes it.

Vectors are **linearly dependent** if one of them can be combined from the others: two on a
line, three in a plane.

## Powers, exponentials, logarithms

$$
a^m a^n = a^{m + n}, \qquad (a^m)^n = a^{mn}, \qquad a^{-n} = \frac{1}{a^n}, \qquad a^{1/2} = \sqrt{a}
$$

The function $e^x$, with $e \approx 2.718$, is the one that is its own derivative. Its
inverse is the natural logarithm $\ln x$. Something that grows by the same *factor* in equal
times grows exponentially.

There are two ways to define the exponential function that also work when $x$ is not a
number (Chapter 5):

$$
e^x = \lim_{n \to \infty}\left(1 + \frac{x}{n}\right)^n = 1 + x + \frac{x^2}{2!} + \frac{x^3}{3!} + \dots
$$

Here $n! = 1 \cdot 2 \cdot 3 \cdots n$ is the **factorial**.

### Three related series

$$
\cos x = 1 - \frac{x^2}{2!} + \frac{x^4}{4!} - \dots, \qquad \sin x = x - \frac{x^3}{3!} + \frac{x^5}{5!} - \dots
$$

With plus signs everywhere they become the **hyperbolic functions**:

$$
\cosh x = 1 + \frac{x^2}{2!} + \frac{x^4}{4!} + \dots = \frac{e^x + e^{-x}}{2}
$$

$$
\sinh x = x + \frac{x^3}{3!} + \frac{x^5}{5!} + \dots = \frac{e^x - e^{-x}}{2}
$$

They satisfy $\cosh^2 x - \sinh^2 x = 1$. As $(\cos\theta, \sin\theta)$ runs around a
circle, $(\cosh\varphi, \sinh\varphi)$ runs along a hyperbola. A hanging chain has the shape
of $\cosh$.

## Derivatives

The derivative of $f$ at $x$ is the slope of its graph there, the limit of
$\frac{f(x + h) - f(x)}{h}$ for small $h$. If $x$ is a time, it is the rate of change, and
physicists write a dot: $\dot{x}$ is the velocity, $\ddot{x}$ the acceleration.

| $f(x)$ | $f'(x)$ | | $f(x)$ | $f'(x)$ |
|---|---|---|---|---|
| $x^n$ | $n x^{n-1}$ | | $\sin x$ | $\cos x$ |
| $e^x$ | $e^x$ | | $\cos x$ | $-\sin x$ |
| $\ln x$ | $1/x$ | | $\sqrt{x}$ | $\frac{1}{2\sqrt{x}}$ |

$$
(f + g)' = f' + g', \qquad (fg)' = f'g + fg', \qquad \big(f(g(x))\big)' = f'(g(x))\thinspace g'(x)
$$

The second one is the **product rule**, the third the **chain rule**. For products of
vectors and multivectors the product rule holds as well, provided that you keep the order of
the factors:
$\frac{d}{dt}(\mathbf{a}\mathbf{b}) = \dot{\mathbf{a}}\mathbf{b} + \mathbf{a}\dot{\mathbf{b}}$.

The derivative of a vector that depends on time is the vector of the derivatives of its
components.

### Several variables

If a function depends on several variables, $f(x, y)$, one can change $x$ alone and hold $y$
fixed. The result is a **partial derivative**, written $\frac{\partial f}{\partial x}$. The
vector of both partial derivatives is the **gradient** $\nabla f$. It points in the
direction in which $f$ grows fastest. This volume needs it from Chapter 20 on.

### Small changes

For small $h$, $f(x + h) \approx f(x) + f'(x)h$. In particular, for small $x$:

$$
\sin x \approx x, \qquad \cos x \approx 1 - \frac{x^2}{2}, \qquad e^x \approx 1 + x, \qquad \sqrt{1 + x} \approx 1 + \frac{x}{2}, \qquad \frac{1}{1 + x} \approx 1 - x
$$

At $x = 0.1$ the first is wrong by $0.00017$.

## Integrals

The integral $\int_a^b f(x)\thinspace dx$ is the area between the graph and the axis, the sum of many
thin strips $f(x)\thinspace dx$. Integrating undoes the derivative:
$\int_a^b f'(x)\thinspace dx = f(b) - f(a)$. The distance covered is the integral of the speed over
the time. This volume uses integrals only in passing. Volumes 2 and 3 use them often.

## Counting

There are $2^n$ ways to choose any number of things out of $n$, because each is chosen or
not. There are

$$
\binom{n}{k} = \frac{n!}{k!\thinspace (n - k)!}
$$

ways to choose exactly $k$. These numbers form Pascal's triangle and appear in $(a + b)^n$.
They count the basis blades of grade $k$ (Chapter 10).

## Reading formulas

| Symbol | Read |
|---|---|
| $\sum_i a_i$ | the sum of all $a_i$ |
| $\approx$ | approximately equal |
| $\Rightarrow$ | it follows that |
| $\alpha, \beta, \gamma, \theta, \varphi$ | alpha, beta, gamma, theta, phi: usually angles |
| $\varepsilon$ | epsilon: something small |
| $\omega, \Omega$ | omega: rate of turning |
| $\pi, \sigma, \psi$ | pi, sigma, psi |
| $\Delta x$ | delta: a change of $x$ |

## Physics from school

| Quantity | Formula | Unit |
|---|---|---|
| velocity, acceleration | $\mathbf{v} = \dot{\mathbf{x}}$, $\mathbf{a} = \dot{\mathbf{v}}$ | m/s, m/s² |
| force | $\mathbf{F} = m\mathbf{a}$ | N = kg m/s² |
| momentum | $\mathbf{p} = m\mathbf{v}$ | kg m/s |
| work | $\mathbf{F} \cdot \mathbf{d}$ | J = N m |
| kinetic energy | $\frac12 m v^2$ | J |
| energy of a weight at the height $h$ | $mgh$, with $g \approx 9.81$ m/s² | J |
| gravitation between two masses | $G\thinspace m_1 m_2/r^2$ | N |
| motion on a circle | $v = \omega r$, $a = \omega^2 r$ | |
| Ohm's law | $U = RI$ | V = Ω A |

In Ohm's law, $I$ is the current. Where this course speaks of circuits, it writes the unit
area $I$ and keeps out of the way of the current.
