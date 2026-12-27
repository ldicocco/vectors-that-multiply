# Chapter 5 · Orbits

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 3 and 4.
> *Library:* `space`, `mechanics`. *Programs:* `ch05_ellipse`, `ch05_perihelion` (headless).

In 1609 Kepler announced that Mars moves on an ellipse with the Sun in one focus. Newton
derived the ellipse from the inverse square law, and since then the derivation has been a rite
of passage: a differential equation, a clever substitution, an integral.

There is a shorter way. The Kepler problem has more conserved quantities than it needs, and
once we have them all, the shape of the orbit is an identity between products of vectors. No
differential equation is solved at all.

**In this chapter you will learn:**

- how angular momentum confines an orbit to a plane;
- how a second conserved quantity, the eccentricity vector, appears;
- how to read ellipse, parabola and hyperbola from one equation;
- what a small disturbance does to an orbit.

## The plane of the orbit

Work per unit of mass, with $\ddot{\mathbf{x}} = -k\thinspace \mathbf{x}/r^3$ and $k = GM$. The bivector
$h = \mathbf{x}\wedge\dot{\mathbf{x}}$ is constant: a plane, an orientation and the area law.
With the unit vector $\hat{\mathbf{x}} = \mathbf{x}/r$ it has a second form,

$$
h = r^2\thinspace \hat{\mathbf{x}}\thinspace \dot{\hat{\mathbf{x}}} ,
$$

a geometric product, because a unit vector is perpendicular to its derivative.

## The eccentricity vector

Multiply the acceleration by $h$ in its second form. The powers of $r$ cancel and
$\hat{\mathbf{x}}\hat{\mathbf{x}} = 1$ does the rest: $\ddot{\mathbf{x}}\thinspace h = -k\thinspace \dot{\hat{\mathbf{x}}}$.
Both sides are derivatives. Since $h$ anticommutes with vectors of its own plane, the constant
can be written as

$$
\mathbf{e} = \frac{h\thinspace \dot{\mathbf{x}}}{k} - \hat{\mathbf{x}} .
$$

This is the vector that textbooks attribute to Laplace, Runge and Lenz. The derivation needs
the inverse square law exactly once, and the text should point at the place: with any other
power the factors of $r$ do not cancel.

## The shape

Take the dot product of $\mathbf{x}$ with $\mathbf{e} + \hat{\mathbf{x}}$:

$$
r\thinspace (1 + e\cos\theta) = \frac{\lVert h\rVert^2}{k} ,
$$

where $\theta$ is the angle from $\mathbf{e}$, which points to the closest approach. Circle,
ellipse, parabola and hyperbola for $e = 0$, $0 < e < 1$, $e = 1$, $e > 1$. The energy gives the
same classification, through $e^2 - 1 = 2E\lVert h\rVert^2/k^2$.

## Where on the orbit?

The shape does not say *when*. Kepler's equation $M = E - e\sin E$, solved by Newton's method;
a word on why no formula exists, and a preview: Chapter 6 makes this equation unnecessary by
changing the clock.

## Disturbed orbits

If a small extra force acts, $h$ and $\mathbf{e}$ change slowly, and they are the right variables
to watch. For an extra acceleration $\mathbf{f}$, derive

$$
\dot h = \mathbf{x}\wedge\mathbf{f}, \qquad
k\thinspace \dot{\mathbf{e}} = \dot h\thinspace \dot{\mathbf{x}} + h\thinspace \mathbf{f} .
$$

Each product on the right may contain a trivector when $\mathbf{f}$ leaves the plane of the
orbit; the two trivectors cancel. Example: a small term $1/r^3$ in the force turns the ellipse
in its plane.

## At work: a turning ellipse

`ch05_ellipse` integrates an orbit and prints $h$, $\mathbf{e}$ and the deviation from the orbit
equation; in a trial with `rk4_step` all three stayed constant to twelve digits.
`ch05_perihelion` adds the disturbance and measures the advance per revolution against the
first-order formula.

## Open questions

- How much astronomy? Orbital elements are how satellites are described in practice, and the
  translation from $h$ and $\mathbf{e}$ to them would be useful in Chapter 20.
- Mercury's perihelion invites a mention of general relativity. Give the number and the source,
  not a derivation.
