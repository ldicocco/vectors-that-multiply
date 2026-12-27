# Chapter 17 · Symmetry, Energy and Momentum

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapters 11 and 16, and Volume 2, Chapter 12.
> *Library:* `calculus`. *Programs:* `ch17_balance` (headless).

Sunlight warms your hand, so light carries energy. It also pushes, if only a little, so it
carries momentum. Where are they, while the light is on its way? Emmy Noether's theorem of
1918 answers: if the action does not care where and when something happens, there is a
density of energy and momentum and a flow, and what leaves one region arrives in the next.

**In this chapter you will learn:**

- Noether's theorem for fields: every symmetry gives a conserved current;
- energy–momentum as a linear map from directions to flows;
- the energy–momentum of the electromagnetic field in one sandwich;
- how angular momentum and spin enter;
- how charge conservation follows from a rotation inside the wave function.

## From conserved numbers to conserved currents

In mechanics a symmetry gave a number that stays constant. A field spreads out, so the
statement becomes local: a current $j$ with $\nabla \cdot j = 0$. Integrating over a region
(Chapter 2) turns it into "the change inside equals what crosses the boundary".

## Translations

Moving the whole field by a constant vector changes nothing. The conserved quantity depends
on the direction $a$ of the shift, so it is a linear map, $a \mapsto T(a)$: the flow of the
momentum component along $a$. Volume 1, Chapter 15 has the language for such maps. The
canonical recipe gives a map that is conserved but, for electromagnetism, neither symmetric
nor independent of the choice of potential.

## The field's energy and momentum

Repairing it gives

$$
T(a) = \tfrac12 F a \widetilde{F}
$$

which we met in Chapter 11. It is symmetric, $a \cdot T(b) = b \cdot T(a)$, its trace is
zero, and in the presence of charges $\nabla \cdot T$ is balanced by the force on them.
Radiation pressure and the tension along field lines are read off its eigenvectors.

## Rotations

Turning the field gives a conserved bivector for every plane: angular momentum. For the
vector and the spinor field a part appears that does not depend on the position. That is the
spin of the field, and its presence explains why the canonical map was not symmetric.

## A rotation nobody sees

Replace $\psi$ by $\psi\thinspace  e^{\alpha I\sigma_3}$. No observable changes, and the current that
belongs to this symmetry is $\psi\gamma_0\widetilde{\psi}$: the conservation of charge. What
happens if $\alpha$ may differ from place to place is the subject of Chapter 19.

## At work: a balance sheet

`ch17_balance` puts a box around part of a simulated wave (Chapter 7), adds up energy inside
and flow through the walls, and shows the books balancing to the accuracy of the scheme. A
second run includes a charge that is pushed, and the work done on it.

## Open questions

- The step from the canonical to the symmetric map is technical. Show it for
  electromagnetism only.
- Which slot of $T$ is the direction of flow and which the component? For symmetric maps it
  does not matter; for the electron it does (check).
- A discrete Noether theorem for the scheme of Chapter 7 would be a beautiful addition.
  Research the state of the literature first.
