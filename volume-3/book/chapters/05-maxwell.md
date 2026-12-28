# Chapter 5 · Maxwell in One Equation

In 1831, Michael Faraday pushed a magnet into a coil of wire, and a current flowed. The
magnet was not connected to anything. What mattered was that it *moved*. Thirty years later,
James Clerk Maxwell put everything that was known about electricity and magnetism into
equations and found that they contradicted each other. He repaired them with a single
additional term. Nobody had observed the effect of this term, but with it the equations had
solutions that ran through empty space with the speed of light.

Today these laws are printed on T-shirts, as four equations. In geometric algebra there is
one. We should not be impressed too quickly, because anybody can hide four equations behind
a new symbol. In this chapter we will derive the equation, take it apart again, and then ask
soberly what the short form is good for.

**In this chapter you will learn:**

- what a changing magnetic field does, and what a changing electric field does;
- why the law for currents had to be repaired;
- how the four equations become one, sorted by grade;
- why it follows that charge is never lost;
- where the energy of a field is, and which way it flows;
- what the single equation is worth, and what it is not.

## Faraday: a magnetic field that changes

So far we know two equations for fields that do not change:

$$
\nabla \mathbf{E} = \rho, \qquad \nabla (I\mathbf{B}) = -\mathbf{J}
$$

The first one contains $\nabla \wedge \mathbf{E} = 0$. If you carry a charge around a closed
loop, the electric field does no work. Faraday's coil contradicts this. While the magnet
moves, there is work, or no current would flow against the resistance of the wire. The
experiment says how much. The circulation of $\mathbf{E}$ around the loop is the rate at
which the magnetic field through the loop *decreases*:

$$
\nabla \wedge \mathbf{E} = -\frac{\partial (I\mathbf{B})}{\partial t}
$$

Both sides are areas. This is the first time that the magnetic field as an area makes a law
simpler. A changing area field turns the electric field in the plane of the change. If the
magnetic area decreases, the electric field circulates in its orientation, drives a current
around it, and this current makes a new magnetic area with the same orientation. The coil
tries to keep what it is about to lose. Every power station works by this law, and so does
every transformer.

## Maxwell: an electric field that changes

The second equation has a problem that you can find with a pencil. Take the contraction with
$\nabla$ once more. On the left side, $\nabla \cdot \nabla \cdot (I\mathbf{B})$ is zero. So
the equation demands

$$
\nabla \cdot \mathbf{J} = 0
$$

As much current must flow out of every region as flows in. For steady currents this is true.
But now charge a capacitor, two metal plates with a gap between them. Current flows into one
plate, and none flows out on the other side. The charge stays there.

![On the left, a capacitor with a current, and two surfaces with the same edge. The current passes through surface 1. Surface 2 goes between the plates, where no current flows. On the right, the electric field between the plates and the flow of energy, which comes from the sides.](../images/ch05-capacitor.svg)

Stokes' theorem makes the contradiction visible. The circulation of $\mathbf{B}$ around the
wire is the current through *any* surface with this edge. Through surface 1 in the figure
flows the current $i$. Through surface 2, which passes between the plates, flows nothing.
The law gives two different answers to the same question.

What is there between the plates? An electric field, and it grows. The charge on the plates
grows with $\partial\rho/\partial t = -\nabla \cdot \mathbf{J}$, and by the first equation,
$\rho$ is $\nabla \cdot \mathbf{E}$. Together:

$$
\nabla \cdot \left(\mathbf{J} + \frac{\partial \mathbf{E}}{\partial t}\right) = 0
$$

So $\mathbf{J}$ alone may begin and end, but the sum of $\mathbf{J}$ and the change of
$\mathbf{E}$ does not. If the sum stands in the law, all surfaces agree again:

$$
\nabla \cdot (I\mathbf{B}) = -\mathbf{J} - \frac{\partial \mathbf{E}}{\partial t}
$$

This is Maxwell's term. It is a guess, though a compelling one. The simplest repair needs
not be the right one, and nature had to be asked. The effect is tiny in a laboratory with
wires. Heinrich Hertz found it in 1887, by producing the waves that it predicts.

## Adding a vector and an area

Now we have two equations with time derivatives. Write them down with everything that
belongs to the fields on the left:

$$
\frac{\partial \mathbf{E}}{\partial t} + \nabla \cdot (I\mathbf{B}) = -\mathbf{J}, \qquad
\frac{\partial (I\mathbf{B})}{\partial t} + \nabla \wedge \mathbf{E} = 0
$$

Each equation contains the time derivative of one field and half of the vector derivative of
the other. The other halves are $\nabla \cdot \mathbf{E} = \rho$ and
$\nabla \wedge (I\mathbf{B}) = 0$. The four pieces want to be one. Add the vector
$\mathbf{E}$ and the area $I\mathbf{B}$ to one multivector,

$$
F = \mathbf{E} + I\mathbf{B}
$$

and add all four equations. Then $\nabla$ finds its two halves again, and what remains is

$$
\left(\frac{\partial}{\partial t} + \nabla\right) F = \rho - \mathbf{J}
$$

This is **Maxwell's equation**. In our units, the speed of light is 1, so time and length
have the same unit and may be added. Appendix A shows the equation with all constants.

"Adding" a vector and an area sounds suspicious, but you have done it for a long time. A
rotor is a number plus an area, and nobody adds these two either. They only stand side by
side, and the product knows what to do with each. As in a complex number, every grade keeps
its own account. So nothing has been lost, and the four equations can be read off by grade:

| Grade | Equation | In words | Name |
| :--- | :--- | :--- | :--- |
| 0 | $\nabla \cdot \mathbf{E} = \rho$ | electric field begins and ends at charges | Gauss |
| 1 | $\partial_t\mathbf{E} - \nabla\times\mathbf{B} = -\mathbf{J}$ | currents and changing electric fields make magnetic areas | Ampère, Maxwell |
| 2 | $I(\partial_t\mathbf{B} + \nabla\times\mathbf{E}) = 0$ | a changing magnetic area turns the electric field | Faraday |
| 3 | $I\thinspace \nabla\cdot\mathbf{B} = 0$ | there is no magnetic charge | |

Here $\nabla\times$ is the curl of the textbooks, and we have used
$\nabla \cdot (I\mathbf{B}) = -\nabla\times\mathbf{B}$ and
$\nabla \wedge (I\mathbf{B}) = I\thinspace \nabla\cdot\mathbf{B}$.

The right side has a number and a vector, but no area and no volume. That is a statement
about nature. If somebody finds a magnetic charge tomorrow, the equation will get a volume
on the right side, and a magnetic current would be an area. The equation has room for both.
So far nobody has found anything to put there.

### Four in one, checked

The program `ch05_four_in_one` takes a field whose components are random polynomials in the
time and the place. It is not a solution of anything. We want to see whether both ways of
writing the left side agree, for any field. The one-line version differentiates once in time
and once in space:

```rust
// The change with time at a fixed place, and the vector derivative at a fixed time.
let changing = field.at(Dual::variable(t), constant(x));
let in_time: Field = changing.terms().map(|(b, f)| (b, f.slope)).collect();
let in_space = vector_derivative(|x| field.at(t.into(), x), x);
let one = in_time + in_space;
```

The classical version calculates the 18 slopes of the six components and combines them as
the textbooks do:

```rust
// The slopes of the six components along the three axes.
let slopes = [0, 1, 2].map(|k| {
    let along = derivative_along(|x| field.at(t.into(), x), x, Field::basis(k));
    split(along).map(<[f64; 3]>::from)
});
let divergence = |f: usize| (0..3).map(|k| slopes[k][f][k]).sum::<f64>();
let curl = |f: usize| {
    let d = |k: usize, component: usize| slopes[k][f][component];
    Vector3::new(d(1, 2) - d(2, 1), d(2, 0) - d(0, 2), d(0, 1) - d(1, 0))
};
let [e_changes, b_changes] = split(in_time);
let four = [
    ("div E", Field::from(divergence(0))),
    ("dE/dt - curl B", (e_changes - curl(1)).into()),
    (
        "dB/dt + curl E, as an area",
        (b_changes + curl(0)).plane().into(),
    ),
    ("div B, as a volume", volume(divergence(1))),
];
```

```text
grade 0: 8.197
         div E: true
grade 1: -11.741 e1 + 21.747 e2 - 10.788 e3
         dE/dt - curl B: true
grade 2: -32.395 e12 - 24.307 e13 - 7.819 e23
         dB/dt + curl E, as an area: true
grade 3: -27.261 e123
         div B, as a volume: true
```

All four grades agree. The signs and the pairs of indices in the closure `curl` are the
usual place for mistakes. In the first version there is nothing of this kind to get wrong.

## Charge is never lost

Multiply the equation by $\partial_t - \nabla$ from the left. The mixed terms cancel, as in
$(a - b)(a + b) = a^2 - b^2$, and

$$
\left(\frac{\partial^2}{\partial t^2} - \nabla^2\right) F = \left(\frac{\partial}{\partial t} - \nabla\right)(\rho - \mathbf{J})
$$

The operator on the left is a number, so it does not change grades. $F$ has no number and no
volume, and so the left side has none. Then the number on the right must be zero as well:

$$
\frac{\partial\rho}{\partial t} + \nabla \cdot \mathbf{J} = 0
$$

This is the conservation of charge. Charge can disappear from a place only by flowing away.
We put this in when we repaired the law for currents, so it is no surprise that it comes
out. But now it is a consequence of the field equation. A universe with our $F$ and this
equation *cannot* lose charge. If you write a simulation in which charge disappears, the
equation has no solution, and the program shows you nonsense.

The rest of the line is a wave equation. In empty space, each component of $F$ satisfies

$$
\frac{\partial^2 F}{\partial t^2} = \nabla^2 F
$$

and waves run with the speed 1, the speed of light. The next chapter is about them.

## The energy of a field

To charge a capacitor takes work. Where is the energy afterwards? One answer is: in the
charges that repel each other. Maxwell's answer is: in the space between the plates, in the
field. Multiply $F$ by its reverse, $\widetilde{F} = \mathbf{E} - I\mathbf{B}$:

$$
\frac12 F\widetilde{F} = \frac12\left(\mathbf{E}^2 + \mathbf{B}^2\right) + \mathbf{E}\times\mathbf{B}
$$

The number is the energy per volume. The vector is the *flow* of the energy, how much passes
through a square meter per second. It is named after Poynting. For static fields one can
argue whether the energy is in the charges or in the field. For a radio wave that is on its
way from the Moon there is no doubt.

The balance follows from the field equation. Multiply it by $\widetilde{F}$ from the left
and keep the number. The time derivative gives the change of the energy, $\nabla$ gives the
divergence of the flow, and the source gives $-\mathbf{E}\cdot\mathbf{J}$, the work done on
the charges:

$$
\frac{\partial}{\partial t}\thinspace \frac12\left(\mathbf{E}^2 + \mathbf{B}^2\right) + \nabla\cdot\left(\mathbf{E}\times\mathbf{B}\right) = -\mathbf{E}\cdot\mathbf{J}
$$

What disappears from a region has flowed out or has been given to the charges.

```rust
/// The energy of a field per volume, and the vector of its flow: `½ F F̃`.
pub fn energy(field: Field) -> (f64, Vector3) {
    let product = field * field.reverse() * 0.5;
    let [flow, _] = split(product);
    (product.scalar(), flow)
}
```

## At work: where does the energy flow?

**Electrical engineering.** A battery with 12 V drives a current of 2 A through a cable to a
heater. The heater gets 24 W. Which way does the energy take? "Through the copper, with the
electrons" is what most people say. Let us calculate. In a round cable, the electric field
points from the rod to the tube, and the magnetic area contains the axis and the line of
sight, so both are perpendicular to each other and to the axis:

```rust
/// The field between the rod and the tube of a round cable.
struct Cable {
    rod: f64,
    tube: f64,
    voltage: f64,
    current: f64,
}

impl Cable {
    fn field(&self, at: Vector3) -> Field {
        // The part of the place across the cable, and its size.
        let across = Vector3::new(at.x, at.y, 0.0);
        let r2 = across.length_squared();
        let electric = across * (self.voltage / (self.tube / self.rod).ln() / r2);
        let magnetic = Vector3::E3.wedge(across) * (self.current / TAU / r2);
        Field::from(electric) + magnetic.into()
    }

    /// The power that flows along the cable between two distances from the axis.
    fn power(&self, from: f64, to: f64) -> f64 {
        let parts = 1000;
        let dr = (to - from) / f64::from(parts);
        (0..parts)
            .map(|i| from + (f64::from(i) + 0.5) * dr)
            .map(|r| {
                let (_, flow) = energy(self.field(Vector3::E1 * r));
                flow.dot(Vector3::E3) * TAU * r * dr
            })
            .sum()
    }
}
```

The function `power` adds up the flow of energy through a ring between two distances from
the axis:

```text
distance from the axis   power in this ring
    0.50 to 0.75 mm          7.77 W
    0.75 to 1.00 mm          5.51 W
    1.00 to 1.25 mm          4.27 W
    1.25 to 1.50 mm          3.49 W
    1.50 to 1.75 mm          2.95 W
    all together         24.00 W
```

All 24 watts flow *in the insulator*, between the rod and the tube, and more of them close to the rod than near the tube. In the copper there is almost no electric field, and so almost no flow. The wires
do not carry the energy, they guide it, as rails guide a train. (A real wire has some
resistance, and a small electric field along it. The energy flows sideways into the wire
there and heats it. This is Exercise 4.)

Engineers know this from experience. The insulator decides how fast a signal travels, and a
kink in a cable reflects a part of it, although the copper is intact.

**The capacitor.** Where does the energy come from while the capacitor is charged? Between
its round plates, the electric field grows evenly. Inside, no current flows, but the change
of $\mathbf{E}$ takes the place of the current and makes a magnetic area, spanned by the
direction of the change and the line of sight from the axis:

```rust
/// The field between two round plates, `t` seconds after the charging began.
///
/// The electric field grows evenly. The magnetic area is spanned by `e3`, the direction
/// of the change, and the line of sight from the axis.
fn between_plates(growth: f64, t: f64, at: Vector3) -> Field {
    let electric = Vector3::E3 * (growth * t);
    let magnetic = Vector3::E3.wedge(at) * (growth / 2.0);
    Field::from(electric) + magnetic.into()
}
```

The program compares two numbers: how fast the energy inside grows, and how much flows in
through the open edge between the plates. (The magnetic field is constant here, and so is
its energy. The table contains only the electric energy.)

```text
time   energy inside   grows by   flows in at the edge
   0           0.000      0.000                  0.000
   1           5.655     11.310                 11.310
   2          22.619     22.619                 22.619
   3          50.894     33.929                 33.929
```

They agree at all times. The energy enters *from the side*, through the gap. The wire is
connected to the middle of the plates, but nothing comes from there. The flow
$\mathbf{E}\times\mathbf{B}$ is perpendicular to $\mathbf{E}$, and $\mathbf{E}$ goes
straight from plate to plate.

## What is it worth?

Is one equation better than four? Let us be careful with the answer.

*It does not say more.* Every solution of the one equation is a solution of the four and the
other way around. No experiment can tell them apart. Somebody who has learned the four with
divergence and curl is not missing any physics.

*It is easier to work with.* We have seen three examples. The conservation of charge and the
wave equation follow with one multiplication. The energy and its flow are one product. And
the operator $\partial_t + \nabla$ can be inverted, just as $\nabla$ was in Chapter 2, while
divergence and curl alone cannot. The field of an antenna is one integral over the source
and not two.

*It shows a structure.* The time derivative and $\nabla$ stand side by side, and so do
$\rho$ and $\mathbf{J}$. That is a hint. Why is time added to the vectors of space as if it
were a number? And why the minus sign? In Chapter 11 the hint is resolved. In spacetime the
equation is $\nabla F = J$, with one derivative, one field and one source, and the split
into electric and magnetic is a matter of who is looking.

*It has a limit.* In water, glass and iron, the material itself contains countless small
charges and currents. The usual way to deal with them is to use two pairs of fields:
$\mathbf{E}$ and $\mathbf{B}$, and in addition $\mathbf{D}$ and $\mathbf{H}$, which leave
the charges of the material out. Then there are two field multivectors, and the four
equations fall apart into two pairs that do not combine. For simple materials like glass
there is a way around, and we will use it in the next chapter. For iron, stay with the
classical form.

## Common confusions

**"Maxwell's term is a current of something."** The old name "displacement current" suggests
that. Between the plates of a capacitor in empty space, nothing moves. The changing electric
field has the same effect on the magnetic field as a current.

**"A changing electric field *causes* a magnetic field, which causes an electric field, and
so on."** The equations do not speak of causes. They say that certain changes in time and in
space occur together at the same place. The sources of both fields are the charges and their
motions.

**"The field $F$ is a complex vector."** In many books, $\mathbf{E} + i\mathbf{B}$ is introduced as a
trick, with a number $i$ that has no meaning. Here $I$ is the unit volume, $I\mathbf{B}$ is
an area, and the sum is an element of the algebra like any other. The calculations are the
same, because $I$ commutes with everything in space and squares to $-1$.

**"The energy flows in circles around a charged magnet at rest."** Take a magnet that is
electrically charged. Then $\mathbf{E}\times\mathbf{B}$ is not zero, although nothing
changes. That is correct, strange as it sounds. The field contains angular momentum, and
when the magnetism is switched off, the magnet begins to turn.

## Summary

- A changing magnetic area turns the electric field:
  $\nabla\wedge\mathbf{E} = -\partial_t(I\mathbf{B})$. A changing electric field acts like a
  current.
- With $F = \mathbf{E} + I\mathbf{B}$, all laws of electricity and magnetism are
  $(\partial_t + \nabla)F = \rho - \mathbf{J}$. The grades 0 to 3 are the four equations of
  Maxwell.
- Multiplied by $\partial_t - \nabla$, the equation says that charge is conserved and that
  the fields satisfy a wave equation.
- $\frac12 F\widetilde{F}$ contains the energy density and the flow of energy.
- Energy flows through the space between the wires, not through the metal.
- One equation is not more than four. It is easier to invert, to multiply and to transform.

## Exercises

1. A coil with 100 windings and an area of 0.01 m² turns 50 times per second in a field of 0.1
   T. Which voltage does it deliver at most? *Hint:* the angle between the plane of the coil
   and the magnetic area changes evenly. The result is about 31 V.
2. Verify that the field of the capacitor in the program satisfies
   $(\partial_t + \nabla)F = 0$ between the plates. *Hint:* the rules of Chapter 1 are
   enough. What is $\nabla(\mathbf{e}_3 \wedge \mathbf{x})$ if $\mathbf{x}$ has no part
   along $\mathbf{e}_3$?
3. Show with the reverse that $F\widetilde{F}$ can have only a number and a vector, for any
   $F$ that consists of a vector and an area. *Hint:* which grades change their sign under
   reversion, and what is the reverse of $F\widetilde{F}$?
4. A wire with the radius $a$ carries the current $i$, and because of its resistance there
   is a voltage $u$ per meter along it. How much energy flows into one meter of the wire
   through its surface? *Hint:* the electric field on the surface is $u$, along the wire,
   and the magnetic area has the size $i/2\pi a$. Compare with voltage times current.
5. Suppose that magnetic charges exist, with the density $\rho_m$ and the current
   $\mathbf{J}_m$. Which terms must be added to the right side? Show that magnetic charge is
   conserved, too. *Hint:* the volume part of the equation multiplied by
   $\partial_t - \nabla$.
