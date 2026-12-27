# Chapter 6 · Light

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* Chapter 5, and Volume 1,
> Chapters 5, 6 and 8. *Library:* `calculus`. *Programs:* `ch06_polarization`, `ch06_fresnel`
> (headless).

Take away all charges, and the equation of the last chapter does not say that the field
vanishes. It says $(\partial_t + \nabla)F = 0$, and it has solutions that travel. Maxwell
computed their speed from two constants measured with wires and jars, and found the speed of
light.

What travels is a small pattern of a vector and an area, locked together. In a circularly
polarized wave the pattern turns as it goes, and turning is what rotors do. Polarization,
which optics courses treat with columns of complex numbers, is the plane algebra of Volume 1
once more.

**In this chapter you will learn:**

- the plane wave as the simplest solution, and the condition $\hat{\mathbf{k}} F = F$;
- why $\mathbf{E}$, $\mathbf{B}$ and the direction of travel are perpendicular, all in one
  line;
- circular, linear and elliptic polarization as rotors in time;
- how a wave is reflected and refracted at a glass surface;
- how glasses that block glare work.

## A wave that travels

Try $F(t, \mathbf{x}) = F_0\thinspace  f(t - \hat{\mathbf{k}} \cdot \mathbf{x})$ with a unit vector
$\hat{\mathbf{k}}$. The equation demands

$$
(1 - \hat{\mathbf{k}}) F_0 = 0, \qquad \text{so} \qquad F_0 = (1 + \hat{\mathbf{k}})\thinspace  \mathbf{E}_0
\quad \text{with} \quad \hat{\mathbf{k}} \cdot \mathbf{E}_0 = 0
$$

The bivector part gives $\mathbf{B} = \hat{\mathbf{k}} \times \mathbf{E}$. Also $F_0^2 = 0$:
a light wave is a field that squares to zero, which every observer will agree on (Chapter
11).

## Polarization

Because $\hat{\mathbf{k}} F_0 = F_0$, multiplying by $I$ is the same as multiplying by
$I\hat{\mathbf{k}}$, a rotation in the wavefront: $F_0\thinspace  e^{I\varphi}$ is $F_0$ turned by
$-\varphi$ in the plane $I\hat{\mathbf{k}}$. So a circularly polarized wave is
$F_0\thinspace  e^{\pm I(\omega t - \mathbf{k} \cdot \mathbf{x})}$, and the sign is the handedness.
Two opposite circles add up to a line, and unequal ones to an ellipse. Two conventions exist
for "right-handed", and the text states its own with a picture.

Polarizers project, wave plates turn. The dictionary to Jones vectors and to the Stokes
parameters is a short table, and the sphere of polarization states returns in Chapter 14 as
the sphere of spin states.

## At a surface

The wave vector of the reflected ray is a mirror image, $-\mathbf{n}\mathbf{k}\mathbf{n}$.
Refraction keeps the part of $\mathbf{k}$ along the surface, which is Snell's law. Matching
the fields on both sides gives Fresnel's formulas for the two polarizations, and Brewster's
angle, where one of them is not reflected at all.

## Energy and pressure

The flow of energy of a wave is its energy density times $\hat{\mathbf{k}}$. Sunlight
pushes: a number for a solar sail, and the reason for the factor 2 on a mirror.

## At work: sunglasses

`ch06_polarization` sends a wave through a wave plate and prints the ellipse behind it.
`ch06_fresnel` tabulates the reflection from water against the angle, finds Brewster's angle
numerically, and shows how much glare a vertical polarizer removes.

## Open questions

- Use $e^{I\varphi}$ on the right throughout, and test the handedness against a known source
  (check).
- Interference and diffraction are left out; a chapter on waves may be missed. Perhaps the
  Huygens principle belongs in Chapter 2 as an application.
