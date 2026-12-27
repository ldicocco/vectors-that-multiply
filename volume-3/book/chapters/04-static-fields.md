# Chapter 4 · Static Fields

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 1 to 3, and Volume 1,
> Chapter 7. *Library:* `calculus`. *Programs:* `ch04_field_lines`, `ch04_coil` (headless);
> viewer `field_lines`.

Rub a balloon, and it sticks to the wall. Run a current through a wire, and a compass needle
beside it turns. The two effects look different, and for charges at rest and steady currents
they are: neither needs the other. This chapter treats them side by side to show how alike
their mathematics is and where it differs. A charge is a number, and it makes a field of
vectors. A current is a vector, and it makes a field of areas.

That last sentence is worth a pause. The magnetic field is usually drawn as an arrow, along
with a rule about which hand to use. Volume 1, Chapter 7 showed that the arrow fails the
mirror test. The bivector passes it, and it answers the practical question directly: a
charge moving in the plane of the magnetic area is bent within that plane.

**In this chapter you will learn:**

- Coulomb's law as the field whose derivative is zero except at the charge;
- the law of Biot and Savart as an outer product;
- why both come from one formula with $\nabla$ inverted;
- how to trace field lines, and what they do and do not show;
- the potentials, and why the magnetic one is not unique.

## Charges

$$
\mathbf{E}(\mathbf{x}) = \frac{q}{4\pi} \frac{\mathbf{x}}{\lvert \mathbf{x} \rvert^3}, \qquad
\nabla \mathbf{E} = \rho
$$

One equation instead of two, since the bivector part $\nabla \wedge \mathbf{E} = 0$ is
included: static electric fields do not turn. Gauss's theorem gives the field of a sphere
and a plane by symmetry. Units are those of Appendix A, without $\varepsilon_0$.

## Currents

Write the magnetic area as $B = I\mathbf{B}$. A short piece of wire $d\mathbf{l}$ with
current $i$ contributes

$$
dB = \frac{i}{4\pi} \frac{d\mathbf{l} \wedge \mathbf{r}}{\lvert \mathbf{r} \rvert^3}
$$

where $\mathbf{r}$ points from the wire to the place of observation. No right hand is
needed: the area is spanned by the wire and the line of sight. For steady currents,
$\nabla B = -\mathbf{J}$, again one equation for two.

## The two are one formula

If $\nabla F = S$, then $F$ is the source $S$, a number or a vector, multiplied by the field
of a point and summed. Coulomb and Biot–Savart differ only in the grade of $S$. The step
from here to Chapter 5 is to let both sources be present and changing.

## Potentials

$\mathbf{E} = -\nabla\phi$ and $B = \nabla \wedge \mathbf{A}$. Any gradient can be added to
$\mathbf{A}$. That looks like a blemish here and becomes a principle in Chapter 19.

## Drawing fields

Tracing a line is an integration problem, and Volume 2, Chapter 3 has the integrators. For
the magnetic field we draw small oriented disks along with the lines.

## At work: a pair of coils

`ch04_coil` sums the wire of two coils, finds the spacing at which the field between them is
most uniform, and recovers the known answer, one radius (Helmholtz). `ch04_field_lines`
writes the lines of a dipole. The viewer shows the same field with the areas.

## Open questions

- Conductors and dielectrics are left out. Is one section on images in a conducting plane
  worth it? It would reuse the mirrors of Volume 1, Chapter 6.
- Decide once whether $B$ or $I\mathbf{B}$ appears in the text, and follow Appendix A.
