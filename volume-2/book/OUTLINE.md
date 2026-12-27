# Volume 2 · Mechanics: Newton, Lagrange, Hamilton — Outline

**The question of the volume.** Geometric algebra is good at geometry. Is it also a good
language for the *analytical* mechanics of Lagrange and Hamilton, whose whole point is to be
independent of coordinates and geometry? Chapter 1 asks, Chapter 21 answers. The short
answer, which the pilot chapters 11 and 15 already support with running code: **yes where the
coordinates are geometric** (rotors, rigid bodies, symmetries, the area in phase space),
**little is gained where they are not** (a double pendulum's two angles), and in phase space
only the outer product has physical meaning, not the metric.

**Reader.** Volume 1, Parts I to III; Chapters 16, 18 and 20 for the chapters that say so.
No previous Lagrangian or Hamiltonian mechanics.

**Library.** `bladeworks::mechanics`. **Status.** Chapters 11 and 15 (the pilots) and
Appendix A are being written; the rest are sketches. They come first because they carry the
risk.

## Part I — Newton

1. **The Question.** One pendulum, solved three ways: forces, action, energy. What each method
   asks for and gives. The claims this volume will test.
2. **Motion and Turning Frames.** Ṙ = −½ Ω R; the rate of turning as a bivector, in space and
   in the body; centrifugal, Coriolis and Euler terms; Foucault's pendulum.
3. **Stepping Through Time.** Euler, midpoint, Runge–Kutta 4, leapfrog; order; energy drift as
   the thing to watch; keeping rotors on the unit sphere.
4. **Torque and Angular Momentum.** L = x ∧ p; torque as x ∧ F; systems of particles; the
   center of mass; collisions.
5. **Orbits.** Kepler from the conserved bivector L and the eccentricity vector; the orbit
   equation without solving a differential equation; perturbations.
6. **The Square Root of an Orbit.** x = u² in the plane (Levi-Civita), x = U e₁ Ũ in space
   (Kustaanheimo–Stiefel): the Kepler problem becomes a harmonic oscillator. Regularization.
7. **Rigid Bodies.** Inertia as a linear map on bivectors; Ṁ = Ω × M; Poinsot; the
   tennis-racket effect; the symmetric top.
8. **Screws.** Rigid motion in `Pga3`: velocity and force as bivectors, one equation of motion
   for translation and rotation; needs Volume 1, Chapter 18.

## Part II — Lagrange

9. **Least Action.** The action of a path; a program that finds the path by lowering it; the
   Euler–Lagrange equation; generalized coordinates; automatic derivatives of L.
10. **Derivatives by Multivectors.** ∂/∂X; the handful of rules needed; checking them
    numerically; reading ∂L/∂Ṙ.
11. **Lagrangians with Rotors** (written). L(R, Ω) with a rotor as the coordinate; varying a
    rotor without leaving the rotors, δΩ = η̇ + η × Ω; Euler's equation in one line; the heavy
    top; a check of stationarity on a computed path; a variational integrator.
12. **Symmetry and Conservation.** Noether's theorem with multivector parameters; momentum,
    angular momentum as a bivector, energy; the hidden symmetry of the Kepler problem.
13. **Constraints.** Multipliers; the rotor constraint R R̃ = 1; the pendulum as a constrained
    point; projection and SHAKE-like methods; where geometric algebra does *not* help.
14. **Small Oscillations.** Normal modes; the symmetric eigenproblem; coupled pendulums; a
    molecule.

## Part III — Hamilton

15. **Phase Space Is a Plane** (written). x = q e₁ + p e₂ and ẋ = I ∇H; energy, area
    (Liouville), Poisson bracket as ∇f ∧ ∇g; the pendulum's phase portrait; Euler's method
    creates area, leapfrog does not; what the metric of phase space is and is not.
16. **Many Degrees of Freedom.** One plane per degree of freedom; the symplectic bivector J;
    ẋ = ∇H ⌋ J up to sign; Poisson brackets; canonical transformations; the balanced algebra
    𝒢(n,n), which needs no metric on phase space.
17. **Integrators That Keep the Area.** Splitting; leapfrog, Yoshida's fourth order; shadow
    Hamiltonians; the solar system for a million years.
18. **Hamilton's Rigid Body.** The Lie–Poisson bracket on bivectors, {f, g}(M) = −M · (∇f × ∇g)
    up to sign; Casimirs; the splitting integrator already in `RigidBody::free_step`; the top.
19. **Order, Chaos and Waves.** Poincaré sections; the double pendulum; action–angle variables;
    Hamilton–Jacobi and the road to wave mechanics (Volume 3).

## Part IV — Putting It Together

20. **Capstone: A Mechanics Laboratory.** A tumbling satellite in the gravity gradient, built
    three times (Newton, Lagrange, Hamilton) and compared; headless and in the viewer.
21. **The Verdict.** The scorecard: where the algebra helped, where it was neutral, where other
    tools (differential forms, plain coordinates) are better.

## Appendices

A Mechanics Formulas (written) · B Integrators at a Glance · C Calculus of Variations in Five
Pages.
