# Chapter 10 · Derivatives by Multivectors

The Euler–Lagrange equation asks for $\partial L/\partial\dot q$, the slope of $L$ when one
coordinate changes. If the state of a body is a rotor, we would like to write
$\partial L/\partial\dot R$ and mean it: the slope with respect to a whole multivector, not
with respect to its four components, one after the other.

Such a derivative exists. It is easy to define, and four rules cover everything that this
volume needs. This chapter is the toolbox, and a short one. If you want to see first what
the tools are for, read Chapter 11 and come back.

**In this chapter you will learn:**

- what it means to differentiate a number by a multivector;
- the rules for the products that occur in Lagrangians, and how to prove them;
- how to test such a rule with a program, in any algebra;
- which momentum belongs to a rotor;
- why momenta are dual to velocities, and what this has to do with Chapter 8.

## A slope for every direction

For a function of a number, the derivative tells how much $f$ changes if $x$ changes a
little: $df = f'(x)\thinspace dx$. For a function of a vector, the gradient does this for all
directions at once: $df = d\mathbf{x}\cdot\nabla f$. We want the same for a function $f(X)$
that takes a multivector and gives a number.

Change $X$ by a small multivector $dX$. To first order, the change of $f$ is a linear
function of $dX$. Every such function can be written as a scalar product with some fixed
multivector. This multivector is the **derivative** of $f$ by $X$:

$$
df = \langle\thinspace  dX\enspace \partial_X f\thinspace \rangle
$$

The angle brackets stand for the scalar part, as always. For a vector $X$ this is the
gradient, since the scalar part of a product of two vectors is their dot product. For a
number it is the ordinary derivative.

If $X$ is restricted, for example to vectors, bivectors or even elements, then $dX$ is
restricted, too, and only the corresponding part of the derivative has a meaning. The other
grades do not show up in $df$.

## The rules

Let $A$ and $B$ be constant multivectors. Then

| $f(X)$ | $\partial_X f$ |
|---|---|
| $\langle X A\rangle$ | $A$ |
| $\langle\widetilde{X} A\rangle$ | $\widetilde{A}$ |
| $\langle X\widetilde{X}\rangle$ | $2\widetilde{X}$ |
| $\langle X A\widetilde{X} B\rangle$ | $A\widetilde{X}B + \widetilde{A}\widetilde{X}\widetilde{B}$ |

There is no need to learn them by heart, because all of them follow from three facts about
the scalar part. It is linear. The factors can be rotated in a circle:

$$
\langle A B C\rangle = \langle C A B\rangle
$$

And it does not change under reversal, $\langle A\rangle = \langle\widetilde{A}\rangle$.

The first rule is the definition itself. For the second one, we reverse inside the brackets:
$\langle d\widetilde{X}\thinspace A\rangle = \langle\widetilde{A}\thinspace dX\rangle$, and rotating the
factors gives $\langle dX\thinspace \widetilde{A}\rangle$.

The last rule is the one that is needed for a rotor, $R\thinspace A\thinspace \widetilde{R}$. We prove it in
full. By the product rule, the change has two parts:

$$
df = \langle dX\thinspace A\widetilde{X}B\rangle + \langle X A\thinspace d\widetilde{X}\thinspace B\rangle
$$

In the first part, $dX$ already stands at the front, and the rest is $A\widetilde{X}B$. In
the second part we reverse everything. The order turns around, and $d\widetilde{X}$ becomes
$dX$:

$$
\langle X A\thinspace d\widetilde{X}\thinspace B\rangle = \langle\widetilde{B}\thinspace dX\thinspace \widetilde{A}\widetilde{X}\rangle = \langle dX\thinspace \widetilde{A}\widetilde{X}\widetilde{B}\rangle
$$

In the last step, $\widetilde{B}$ has been rotated from the front to the end. The sum of
both parts is the rule. The third rule is the special case $A = B = 1$.

This is the pattern for all such calculations: *write down the change, and bring $dX$ to the
front.*

> [!WARNING]
> For a bivector $\Omega$, the definition gives
> $\partial _\Omega\langle\Omega^2\rangle = 2\Omega$. But in mechanics we use the *positive*
> product of bivectors, $\Omega\cdot\Omega = -\langle\Omega^2\rangle$. Then slopes come out
> with the opposite sign. The angular momentum is $M = \mathcal{I}(\Omega)$ if one measures
> with the positive product, and $-M$ with the definition above. Chapter 11 uses the
> positive product for bivectors. When you compare formulas from different books, look for
> this sign first.

## Checking a rule with a program

A rule of this kind can be tested without understanding its proof. For each basis blade $E$,
compute the slope of $f$ in the direction $E$, and put the slopes together. With dual
numbers as components, the slopes are exact up to rounding:

```rust
/// The derivative `∂f` of a number by a multivector: `df = ⟨dX ∂f⟩` for every small `dX`.
///
/// It has a part for every grade. If `X` is known to be a vector, only the vector part of
/// the result has a meaning, and so on.
pub fn multivector_derivative<A: Nondegenerate>(
    f: impl Fn(Multivector<A, Dual>) -> Dual,
    at: Multivector<A>,
) -> Multivector<A> {
    let f = |x| Multivector::from(f(x));
    let all = blades::<A>().into_iter();
    all.fold(Multivector::zero(), |sum, blade| {
        let blade = Multivector::term(blade, 1.0);
        // The blade that gives 1 with this one, and 0 with all others.
        let inverse = blade * (blade * blade).scalar();
        sum + inverse * derivative_along(f, at, blade).scalar()
    })
}
```

The line with `inverse` turns slopes into a multivector. The slope in the direction $E$ is
$\langle E\thinspace \partial_X f\rangle$, and this is the component of the derivative that belongs
to the blade $E$, times $E^2$.

The example takes random multivectors of all grades and compares:

```rust
/// The largest deviation of each rule from the derivative by dual numbers.
fn check<A: Nondegenerate>() -> [f64; 4] {
    let mut random = Random::new(10);
    let [x, a, b] = std::array::from_fn(|_| element::<A>(&mut random));
    let (da, db) = (constant(a), constant(b));
    let one = multivector_derivative(|x| (x * da).scalar(), x);
    let two = multivector_derivative(|x| (x.reverse() * da).scalar(), x);
    let three = multivector_derivative(|x| (x * x.reverse()).scalar(), x);
    let four = multivector_derivative(|x| (x * da * x.reverse() * db).scalar(), x);
    let back = x.reverse();
    [
        one.deviation(&a),
        two.deviation(&a.reverse()),
        three.deviation(&(back * 2.0)),
        four.deviation(&(a * back * b + a.reverse() * back * b.reverse())),
    ]
}
```

```text
rule              G2     G3     Sta
<X A>             ok     ok     ok
<X~ A>            ok     ok     ok
<X X~>            ok     ok     ok
<X A X~ B>        ok     ok     ok
```

The rules hold in the plane, in space and in the algebra of spacetime, where some basis
vectors have a negative square. Nothing in the proofs depended on the algebra.

> [!TIP]
> Test every formula that you derive in this way before you build on it. When this chapter
> was written, each formula in it went through such a program. Signs and the order of
> factors are easy to get wrong on paper, and three random multivectors find practically
> every such error.

## The momentum that belongs to a rotor

Now the most important example. The rate of turning in the body is
$\Omega = -2\widetilde{R}\dot R$ (Chapter 2), and the kinetic energy is

$$
T = \tfrac12\thinspace \Omega\cdot\mathcal{I}(\Omega) = \tfrac12\thinspace \Omega\cdot M
$$

What is $\partial T/\partial\dot R$? We follow the pattern. If $\dot R$ changes by
$d\dot R$, the rate changes by $d\Omega = -2\widetilde{R}\thinspace d\dot R$. Since the inertia is a
symmetric map, the energy changes by $M\cdot d\Omega$, and the positive product is minus the
scalar part:

$$
dT = -\langle M\thinspace d\Omega\rangle = 2\thinspace \langle M\widetilde{R}\thinspace d\dot R\rangle = \langle d\dot R\enspace 2M\widetilde{R}\rangle
$$

So

$$
\frac{\partial T}{\partial\dot R} = 2\thinspace M\widetilde{R}
$$

The momentum of a rotor is the angular momentum in the body, wrapped in the rotor. In the
same way, one finds the slope with respect to the rotor itself:

$$
\frac{\partial T}{\partial R} = -2\thinspace M\thinspace \widetilde{\dot R}
$$

(Exercise 3.) The example writes the kinetic energy as an ordinary function of two
multivectors:

```rust
/// The kinetic energy of a body with the moments 1, 2 and 3, for a rotor `r` and its
/// rate of change.
fn kinetic(r: Multivector<G3, Dual>, change: Multivector<G3, Dual>) -> Dual {
    let rate = r.reverse() * change * Dual::from(-2.0);
    (rate * momentum(rate)).scalar() * Dual::from(-0.5)
}

/// The angular momentum: every plane has its own factor.
fn momentum<T: bladeworks::Real>(rate: Multivector<G3, T>) -> Multivector<G3, T> {
    rate.map(|blade, x| match blade.bits() {
        0b110 => x,
        0b101 => x * T::from(2.0),
        0b011 => x * T::from(3.0),
        _ => T::ZERO,
    })
}
```

and compares both formulas with the derivative by dual numbers:

```text
2 M R~  = -3.0112 + 1.2023 e12 + 4.4920 e13 + 3.3452 e23
by dR/dt: -3.0112 + 1.2023 e12 + 4.4920 e13 + 3.3452 e23
-2 M (dR/dt)~ = 2.2660 + 3.4928 e12 - 1.2485 e13 + 2.4610 e23
by R:           2.2660 + 3.4928 e12 - 1.2485 e13 + 2.4610 e23
```

If we now write the Euler–Lagrange equation,
$\frac{d}{dt}(2M\widetilde{R}) = -2M\widetilde{\dot R}$, something seems to be wrong. The
product rule on the left gives $2\dot M\widetilde{R} + 2M\widetilde{\dot R}$, and the result
$\dot M = -2M\thinspace \widetilde{\dot R}R$ is not Euler's equation. It is not even a bivector. The
reason is that a rotor is not an arbitrary even element. Its length must stay 1, and the
Euler–Lagrange equation in this simple form assumes that $R$ can be varied in *all*
directions. There are two ways to do it right. Chapter 11 varies only along the rotors.
Chapter 13 lets $R$ vary freely and adds a condition. Both arrive at
$\dot M = \Omega\times M$.

## Momenta are dual

In $\mathcal{G}(3,0,1)$, the algebra of Chapter 8, the function `multivector_derivative`
does not compile. It asks for a `Nondegenerate` algebra, like the dual in Volume 1, Chapter 14.
The reason is the definition: $\mathbf{e}_0$ has the square zero, so
$\langle dX\enspace \partial_X f\rangle$ is blind to all components with $\mathbf{e}_0$. A slope in
such a direction cannot be written in this way.

There is a way out, and we have already used it. A linear function of $dX$ can also be
written with the join, which needs no squares:

$$
df = dX \vee Y
$$

For a screw $V = \Omega + \mathbf{e}_0\wedge\mathbf{v}$ and the kinetic energy
$T = \frac12\thinspace V\vee P$, the change is $dT = dV\vee P$. So the momentum of Chapter 8 *is* the
derivative of the kinetic energy by the velocity, written with the join instead of the
scalar product. That is why the complement appeared there. A momentum is a slope: a function
that takes a velocity and gives a number. Whether we may identify such functions with
elements of the same algebra depends on the metric. In space we may. In projective space we
may not, and the algebra insists on the difference.

## The derivative by a vector is ∇

If $X$ is a position $\mathbf{x}$, then $\partial_X$ is the vector derivative of Volume 1,
Chapter 21, applied to a function with values in the numbers. With the third rule,
$\nabla\mathbf{x}^2 = 2\mathbf{x}$. With the fourth, for a constant vector $\mathbf{a}$ and
$B = \mathbf{b}$, we get the slope of
$\langle\mathbf{x}\mathbf{a}\mathbf{x}\mathbf{b}\rangle$, a reflection measured along
$\mathbf{b}$.

**For computer science:** people who train neural networks know this chapter under the name *matrix
calculus*. There, $X$ is a matrix, and the change of the loss is
$df = \operatorname{tr}(dX^T\thinspace G)$ with the gradient $G$. The trace plays the role of the
scalar part. It is linear, factors can be rotated in a circle, and it does not change under
transposition. The proofs are the same, word for word. So is the most common mistake: half
of all tables define the gradient as the transpose of what the other half does.

## At work: fitting a rotation

The rules are not only for mechanics. Suppose that a scanner has measured the directions
$\mathbf{a}_i$ in one frame and $\mathbf{b}_i$ in another. Which rotation fits best? We look
for the rotor with the largest sum

$$
f(R) = \sum_i \langle R\thinspace \mathbf{a}_i\widetilde{R}\thinspace \mathbf{b}_i\rangle
$$

By the fourth rule, and since vectors are their own reverse, the derivative is
$2\sum\mathbf{a}_i\widetilde{R}\thinspace \mathbf{b}_i$. This is a *linear* function of $R$. At the
best rotor, moving along the sphere of rotors must not change $f$, so the derivative has to
point in the direction of $\widetilde{R}$ itself (compare Chapter 13):

$$
\sum_i \mathbf{b}_i\thinspace R\thinspace \mathbf{a}_i = \lambda R
$$

Here we have reversed both sides. The best rotor is an eigenvector of the map
$X \to \sum\mathbf{b}_iX\mathbf{a}_i$, a symmetric map on the four-dimensional space of even
elements, and it belongs to the largest eigenvalue. This is the best known method for the
attitude of satellites from star cameras. In the literature it is called Davenport's
q-method, and it is written with a symmetric matrix of four rows, whose entries look
arbitrary. Here it is one line. We return to such problems of fitting in Volume 4.

## Common confusions

**"Is $\partial_X f$ a derivative in the direction of $X$?"** No. It contains the slopes for
all directions. The slope in one direction $D$ is $\langle D\thinspace \partial_X f\rangle$.

**"Why does the derivative of $\langle X\widetilde{X}\rangle$ contain a reverse?"** Because
the definition puts $dX$ in front without a reverse. If one defines
$df = \langle d\widetilde{X}\enspace \partial f\rangle$ instead, the result is $2X$. Both
conventions are in use.

**"The rules differ from the ones for numbers."** The order of the factors has to be
respected, and the reverse has to be handled. Apart from this they are the same: for
numbers, the last rule says that the slope of $abx^2$ is $2abx$.

**"Do I need this to use rotors?"** No. Chapter 11 gets along without these rules, because
it varies the rotor by a small turn. The rules are useful when you want to differentiate
many expressions without thinking anew each time.

## Summary

- The derivative of a number $f$ by a multivector $X$ is defined by
  $df = \langle dX\thinspace \partial_Xf\rangle$.
- Rules follow from three properties of the scalar part: it is linear, factors can be
  rotated in a circle, and it does not change under reversal.
- The pattern: write down the change, and bring $dX$ to the front.
- The momentum of a rotor is $\partial T/\partial\dot R = 2M\widetilde{R}$.
- In a degenerate algebra, slopes are written with the join. Momenta are dual to velocities.

## Exercises

1. Derive the slope of $\langle X^2 A\rangle$.
   *Hint:* two terms. Bring $dX$ to the front in each.

2. Show that $\partial_X\langle X A\widetilde{X}B\rangle = 2A\widetilde{X}B$ if $A$ and $B$
   are both vectors, or both bivectors.
   *Hint:* what does the reversal do to them?

3. Derive $\partial T/\partial R = -2M\widetilde{\dot R}$.
   *Hint:* now $d\Omega = -2\thinspace d\widetilde{R}\thinspace \dot R$. Reverse the expression inside the
   brackets, and use $\widetilde{M} = -M$.

4. Add the rule for $\langle X A X B\rangle$ to the example `ch10_rules`. First derive it.
   *Hint:* no reversal is needed.

5. The rule for $\langle X\widetilde{X}\rangle$ is used to keep a rotor normalized: a step
   $X \to X - \alpha\thinspace (X\widetilde{X} - 1)\thinspace X$ with a small $\alpha$. Of which function is
   this a step downhill?
   *Hint:* $\frac14\thinspace (X\widetilde{X} - 1)^2$. Mind the reverse.

6. Take three pairs of directions that belong to a known rotation, and find the rotor with
   the map $X \to \sum\mathbf{b}_iX\mathbf{a}_i$ by applying it many times to a random even
   element. Why does this work?
   *Hint:* the part with the largest eigenvalue grows fastest. Add a multiple of $X$ first
   if there are negative eigenvalues of the same size.
