# Chapter 20 · Capstone: A Mechanics Laboratory

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* all of this volume, mainly
> Chapters 5, 7, 9, 11, 17 and 18. *Library:* `mechanics`. *Programs:* `ch20_laboratory`,
> `ch20_compare` (headless); viewer: the satellite.

A long, thin satellite in a low orbit does not tumble at random. The end that is closer to the
Earth is pulled a little more strongly than the other one, and this tiny difference tries to align
the satellite with the vertical. Engineers have used it since the 1960s: a satellite with a long
boom points at the Earth without fuel and without electronics, if it is released gently enough.
Released less gently, it tumbles, and its tumbling can be chaotic.

This is a good final project. It has an orbit and an attitude, a potential, a constraint, a
conserved quantity that is almost conserved, and a question a customer might ask: will it settle?
We build it three times.

**In this chapter you will learn:**

- how gravity turns an extended body, in one bivector formula;
- how the same system looks to Newton, to Lagrange and to Hamilton;
- how to compare programs fairly;
- how to separate model, integrator and output so that all three fit one laboratory.

## The torque of a gradient

The satellite is small compared with its distance $r$ from the center of the Earth. With
$\hat{\mathbf{x}}$ the vertical and $\mathcal{J}$ the inertia as a map of vectors, the torque is

$$
N = \frac{3k}{r^3}\enspace \hat{\mathbf{x}}\wedge\mathcal{J}(\hat{\mathbf{x}}) .
$$

Derive it by adding up $\mathbf{y}\wedge\mathbf{F}$ over the parts of the body, to first order in
their size. It vanishes exactly when the vertical is a principal axis. (In a trial with forty
random mass points the formula was right to within the expected size ratio.) The map of planes in
`Inertia` and the map of vectors are related by duality.

## Three versions

- **Newton:** forces and torques, `rk4_step`, position, velocity, rotor and angular momentum as the
  state.
- **Lagrange:** the kinetic and potential energy as one generic function; a variational step for
  the rotor as in Chapter 11.
- **Hamilton:** the energy as a sum of parts that can be solved exactly: the free rotation of
  Chapter 18, a drift, and a kick for position and momentum.

All three implement one trait with a single method, `step`. The laboratory runs them side by side.

## What to compare

| Criterion | How it is measured |
|---|---|
| correctness | agreement with a run at very small steps |
| long-term behavior | drift of the energy and the total angular momentum |
| cost | evaluations of force and torque per orbit |
| effort | lines of physics, and where mistakes were made |

The last row is subjective and still the most useful one. The chapter keeps an honest log.

## At work: will it settle?

Without friction nothing ever settles; the satellite swings about the vertical like a pendulum, or
it tumbles. `ch20_laboratory` maps initial rates of turning to one of the two and prints the map as
characters. Adding a damper is an exercise. `ch20_compare` prints the table above. The viewer shows
satellite, orbit and the plane of the angular momentum.

## Open questions

- Does the reaction of the attitude on the orbit matter? It is tiny, but without it the total
  energy is not conserved, and the Hamiltonian version needs it.
- Circular or elliptic orbit? On an elliptic orbit the tumbling is chaotic much more easily;
  Saturn's moon Hyperion is the natural example.
- Realistic numbers: choose a historical satellite with published data, or an invented one?
