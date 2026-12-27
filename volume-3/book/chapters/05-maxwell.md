# Chapter 5 · Maxwell in One Equation

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 1 and 4.
> *Library:* `calculus`. *Programs:* `ch05_four_in_one` (headless).

Maxwell's equations are usually printed as four lines, two with a divergence and two with a
curl. They are among the most successful sentences ever written, and each needs its own
explanation. In geometric algebra they are the four grades of a single equation. That is a
statement about notation, and it deserves a sober look: what does the one equation contain,
what does it make easier, and what does it not add?

**In this chapter you will learn:**

- how changing fields connect $\mathbf{E}$ and $\mathbf{B}$;
- why a vector and an area may be added into one field $F$;
- how one equation splits into four by grade;
- why charge must be conserved, in one line;
- what the energy of the field is, and how it flows.

## What changes when fields change

Faraday: a changing magnetic flux drives a circulation of $\mathbf{E}$. Maxwell: a changing
electric flux acts like a current. The second is needed for consistency, and the capacitor
being charged is the classic argument.

## One field, one equation

Let $F = \mathbf{E} + I\mathbf{B}$, a vector plus a bivector. In units with $c = 1$,

$$
\left(\frac{\partial}{\partial t} + \nabla\right) F = \rho - \mathbf{J}
$$

Sorting the left side by grade gives

| Grade | Equation | Name |
|---|---|---|
| 0 | $\nabla \cdot \mathbf{E} = \rho$ | Gauss |
| 1 | $\partial_t \mathbf{E} - \nabla \times \mathbf{B} = -\mathbf{J}$ | Ampère–Maxwell |
| 2 | $I(\partial_t \mathbf{B} + \nabla \times \mathbf{E}) = 0$ | Faraday |
| 3 | $I\thinspace  \nabla \cdot \mathbf{B} = 0$ | no magnetic charge |

The source on the right has a number and a vector part. The minus sign is not an accident:
Chapter 11 finds one spacetime vector behind the pair.

## What the single equation is worth

*It is equivalent to the four, no more.* Its advantages are practical. The operator on the
left can be inverted, so the fields can be computed from the sources in one step.
Multiplying by $\partial_t - \nabla$ gives

$$
\left(\frac{\partial^2}{\partial t^2} - \nabla^2\right) F =
\left(\frac{\partial}{\partial t} - \nabla\right)(\rho - \mathbf{J})
$$

a wave equation for the whole field, whose number part has no field on the left and
therefore says $\partial_t \rho + \nabla \cdot \mathbf{J} = 0$: charge is conserved. The
disadvantage is honest too: in matter, with separate fields for charge and polarization, the
equation splits again.

## Energy and its flow

$$
\frac12 F \widetilde{F} = \frac12 (\mathbf{E}^2 + \mathbf{B}^2) + \mathbf{E} \times \mathbf{B}
$$

Energy density and energy flow (Poynting's vector) in one product. The balance between them
and the work done on charges follows from the field equation.

## At work: four in one

`ch05_four_in_one` takes fields with random quadratic components, computes the left side
once as a single product and once as the four classical expressions, and shows that they
agree grade by grade. Then it charges a capacitor and follows the energy through the space
between the plates.

## Open questions

- The outline's short form of the equation writes $J$ for the source; the text must
  introduce it as $\rho - \mathbf{J}$ in the algebra of space.
- SI units: show the equation once with all constants (Appendix A has it), or leave it
  there?
- How much on fields in matter? One section, or a pointer.
