# Appendix C · Calculus of Variations in Five Pages

In ordinary calculus you look for the number $x$ at which a function is smallest. In the
calculus of variations you look for a whole *function*, or a whole path. The step sounds
large, but the method is the same: change the candidate a little, and demand that nothing
happens to first order.

## Numbers that depend on a path

A **functional** takes a path and returns a number. The length of a path is one; the time a
hiker needs along it is another. We consider functionals of the form

$$
S[q] = \int_{t_0}^{t_1} L\big(q(t), \dot q(t), t\big)\thinspace dt
$$

where $L$ is an ordinary function of three numbers. For a path $y(x)$ in the plane, the
length is of this form with $x$ in the role of the time: $L = \sqrt{1 + y'^2}$.

## The variation

Take a candidate $q(t)$ and add a small multiple of another function, $q + \varepsilon\eta$.
The two ends of the path are fixed, so $\eta(t_0) = \eta(t_1) = 0$; between them, $\eta$ is
arbitrary. For a chosen $\eta$, the value $S[q + \varepsilon\eta]$ is an ordinary function
of the number $\varepsilon$. The candidate is **stationary** if the derivative of that
function at $\varepsilon = 0$ is zero, for every $\eta$. This derivative is called the first
variation, $\delta S$.

![On the left the path of a thrown ball and four varied paths with the same ends; on the right the action as a curve over the size of the variation, with its lowest point at zero.](../images/appc-variation.svg)

The figure shows a ball that is thrown up and comes back after one second, with
$\eta = \sin\pi t$. The curve on the right is the action of the varied paths. At
$\varepsilon = 0$ its tangent is horizontal. For the true path, the same must happen for
every other $\eta$ as well.

By the chain rule, with $q$ changing by $\eta$ and $\dot q$ by $\dot\eta$,

$$
\delta S = \int_{t_0}^{t_1}\left(\frac{\partial L}{\partial q}\thinspace \eta +
\frac{\partial L}{\partial\dot q}\thinspace \dot\eta\right)dt
$$

A partial derivative such as $\partial L/\partial\dot q$ treats $q$, $\dot q$ and $t$ as
three separate inputs of $L$, and changes only one.

## Moving the dot

The function $\eta$ is arbitrary, but $\dot\eta$ is tied to it. Integration by parts moves
the dot to the other factor:

$$
\int_{t_0}^{t_1}\frac{\partial L}{\partial\dot q}\thinspace \dot\eta\thinspace dt =
\left[\frac{\partial L}{\partial\dot q}\thinspace \eta\right]_{t_0}^{t_1} -
\int_{t_0}^{t_1}\frac{d}{dt}\frac{\partial L}{\partial\dot q}\thinspace \eta\thinspace dt
$$

The bracket vanishes because $\eta$ is zero at both ends. What remains is

$$
\delta S = \int_{t_0}^{t_1}\left(\frac{\partial L}{\partial q} -
\frac{d}{dt}\frac{\partial L}{\partial\dot q}\right)\eta\thinspace dt
$$

## The last step

This integral must be zero for *every* $\eta$. Then the expression in parentheses must be
zero at every moment. For suppose it were positive at some time: then, being continuous, it
is positive in a small interval around that time, and we could choose an $\eta$ that is a
small bump there and zero elsewhere. The integral would be positive, a contradiction.
Therefore

$$
\frac{d}{dt}\frac{\partial L}{\partial\dot q} = \frac{\partial L}{\partial q}
$$

the **Euler–Lagrange equation**.

## Three examples

**The shortest path.** $L = \sqrt{1 + y'^2}$ does not contain $y$, so
$\partial L/\partial y' = y'/\sqrt{1 + y'^2}$ is constant. Then $y'$ is constant, and the
path is a straight line.

**A falling ball.** $L = \frac12m\dot y^2 - mgy$ gives $m\ddot y = -mg$.

**An oscillator.** $L = \frac12m\dot q^2 - \frac12kq^2$ gives $m\ddot q = -kq$. Here the
word "stationary" matters: for times shorter than half a period the action of the motion is
a minimum, for longer times it is not, although the equation is the same.

## Several coordinates, and vectors

With coordinates $q_1, \dots, q_n$ each can be varied alone, and there is one equation for
each. If three of them are the components of a vector $\mathbf{x}$, the three equations are
one,

$$
\frac{d}{dt}\frac{\partial L}{\partial\dot{\mathbf{x}}} = \frac{\partial L}{\partial\mathbf{x}}
$$

where $\partial L/\partial\mathbf{x}$ is the gradient. Chapter 10 extends the notation to
any multivector.

## Two shortcuts

- If $L$ does not contain $q$, then $\partial L/\partial\dot q$ is constant.
- If $L$ does not contain $t$, then $\dot q\thinspace \dfrac{\partial L}{\partial\dot q} - L$ is
  constant.

The second follows by differentiating and inserting the equation. In mechanics the two
constants are a momentum and the energy; Chapter 12 shows that they belong to one theorem.

## Paths with a condition

Sometimes only paths with $g(q) = 0$ are allowed: a bead stays on its wire. Add the
condition with an unknown function $\lambda(t)$, and vary $L + \lambda\thinspace g(q)$ as if there
were no condition. The result is

$$
\frac{d}{dt}\frac{\partial L}{\partial\dot q} - \frac{\partial L}{\partial q} =
\lambda\thinspace \frac{\partial g}{\partial q}
$$

together with $g(q) = 0$. The reason is the same as for ordinary functions with a side
condition: at a stationary point, the slope of $L$ need not vanish, but it must be parallel
to the slope of $g$, because only the direction across the allowed set is blocked. The
right-hand side is the force that keeps the bead on the wire. The recipe holds for
conditions on *positions*; conditions on velocities that cannot be integrated need another
principle (Chapter 13).

## Paths of rotations

A rotor $R(t)$ must satisfy $R\widetilde{R} = 1$, so $R + \varepsilon\eta$ is not allowed.
Instead of adding a condition, vary by *multiplying*: $R\thinspace e^{-\varepsilon\eta/2}$ is a rotor
for every bivector $\eta(t)$. To first order

$$
\delta R = -\tfrac12\thinspace R\thinspace \eta, \qquad \delta\widetilde{R} = \tfrac12\thinspace \eta\thinspace \widetilde{R}
$$

The rate of turning in the body, $\Omega = -2\widetilde{R}\dot R$, changes by

$$
\delta\Omega = -2\left(\delta\widetilde{R}\thinspace \dot R + \widetilde{R}\thinspace \delta\dot R\right) =
\dot\eta + \tfrac12(\eta\thinspace \Omega - \Omega\thinspace \eta) = \dot\eta + \eta\times\Omega
$$

The extra term is the only difference from the calculation above, and it is the reason why
spinning bodies are more interesting than falling ones. Chapter 11 continues from here.

## The same thing with sums

A computer has no functions, only lists. Replace the integral by

$$
S(q_0, \dots, q_n) = \sum_{k=0}^{n-1} h\left[\frac{m}{2}\left(\frac{q_{k+1} - q_k}{h}\right)^2 - V(q_k)\right]
$$

an ordinary function of the inner points. Setting its derivative with respect to $q_k$ to
zero gives

$$
m\thinspace \frac{q_{k+1} - 2q_k + q_{k-1}}{h^2} = -V'(q_k)
$$

No integration by parts, no lemma: the discrete version is the easier one. Integrators
obtained in this way inherit symmetries and conservation laws from the sum (Chapters 9, 12
and 17).

## Common confusions

- **$\partial L/\partial\dot q$ and $d/dt$ are different operations.** The first treats $q$
  and $\dot q$ as independent inputs, before a path is inserted. The second is applied after
  inserting the path.
- **Stationary does not mean minimal.** The equation finds all stationary paths, and there
  may be several, or none.
- **The ends matter.** If an end is free, the bracket from the integration by parts does not
  vanish by itself, and gives an additional condition: $\partial L/\partial\dot q = 0$
  there.

## Exercises

1. Calculate the action of the thrown ball for the path
   $y = \frac12 g\thinspace t(1-t) + \varepsilon\sin\pi t$ between $t = 0$ and $t = 1$, or only the
   part that depends on $\varepsilon$. *Answer:* the terms with a single $\varepsilon$
   cancel, and $S(\varepsilon) = S(0) + \frac14\pi^2 m\thinspace \varepsilon^2$. That is the curve in
   the figure.

2. Which path leads from a point to a given straight line and is as short as possible? Use
   the condition for a free end. *Answer:* a straight line, and $\partial L/\partial y' = 0$
   at the free end gives $y' = 0$. It arrives at a right angle.

3. The curve of fastest descent was the first famous problem of this kind (Johann Bernoulli, 1696).
   A bead slides without friction from rest. With the height $y$ counted downward, its speed
   is $\sqrt{2gy}$, and the time to minimize has $L = \sqrt{(1 + y'^2)/(2gy)}$. Use the
   second shortcut. *Answer:* $y\thinspace (1 + y'^2)$ is constant. The curve is a cycloid, the path
   of a point on a rolling wheel: $x = a(\varphi - \sin\varphi)$ and
   $y = a(1 - \cos\varphi)$ give the constant $2a$.

4. Add to $L$ the rate of change $\frac{d}{dt}f(q, t)$ of any function. Why does the
   equation of motion stay the same? *Answer:* the action changes by $f$ at the end minus
   $f$ at the start, and a variation does not touch the ends.

5. A free body with three equal moments has $L = \frac12\thinspace \Omega\cdot\Omega$. Find its
   motion with $\delta\Omega = \dot\eta + \eta\times\Omega$. *Answer:*
   $\Omega\cdot(\eta\times\Omega) = 0$, so only $-\dot\Omega\cdot\eta$ remains, and $\Omega$
   is constant.
