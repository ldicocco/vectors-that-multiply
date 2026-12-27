# Chapter 23 · Capstone: A Satellite

> [!NOTE]
> **Sketch.** This chapter is planned, not written. *Builds on:* all of Volume 1, above all
> Chapters 8, 18, 19 and 20. *Library:* every module. *Programs:* `ch23_satellite`
> (headless); a view of the orbit.

Four hundred kilometers above the ground, an observation satellite moves at 7.7 kilometers per
second. It circles the Earth in a little more than an hour and a half. Its camera must look at
one river delta while the satellite rushes past, its antenna must find a ground station, and its
solar panels want the Sun. Everything about this machine is geometry: where it is, which way it
faces, what it sees, and how fast each of these changes.

Every tool for it is in your library. The orbit is a curve in a plane, and the plane is a
bivector. The attitude is a rotor. The camera's view is a line, and the ground is a sphere. This
chapter puts the pieces together in one program of moderate size, with a structure you could
extend. It does not explain *why* the satellite follows its orbit. That is the first question of
Volume 2.

**In this chapter you will learn:**

- how to describe an orbit by its plane, its shape and a position on it;
- how to solve Kepler's equation with Newton's method and dual numbers;
- how to point a camera with rotors, and how fast the satellite has to turn;
- how to intersect a line of sight with the Earth;
- how to test a simulation: conserved areas, known periods, two independent ways to one number.

## The design

One picture of the program: time goes in; position, velocity, attitude and the point on the
ground come out. The types: `Orbit` (a unit bivector for the plane, a vector for the direction
of the lowest point, two numbers for size and shape), `Attitude` (a `Rotor3`), `Station` (a
point on a turning Earth). No global state, no hidden units: kilometers and seconds, written in
the names.

## The orbit

In its own plane, an orbit is an ellipse and a clock. Kepler's equation,

$$
M = E - e \sin E
$$

links the time (as the angle $M$, which grows evenly) with the position (through the angle $E$).
It has no closed solution; Newton's method with `Dual` needs three or four steps. A rotor carries
the plane of the ellipse into space, and replaces the three angles of the textbooks, which break
down for circular orbits and for orbits above the equator.

## Pointing

`Rotor3::between` turns the camera from where it looks to where it should look, but leaves open
how the image is turned; a second direction settles that. The rate of turning is a bivector, from
the logarithm of two attitudes a second apart. For a target straight below, the program prints
how many degrees per second the satellite must manage.

## Looking at the ground

The line of sight meets the Earth in two points, one of them on the far side: the meet of a line
and a sphere in `Cga3`, or a quadratic equation in `Vector3`. The program does both and compares
them. When the line misses the Earth, a sign says so. The ground turns below the orbit, and the
track of the satellite on a map moves west with every revolution.

## Testing it

- the period of the circular orbit is $2\pi\sqrt{r^3/\mu}$, about 92.6 minutes at 400 kilometers;
- the area swept per second (Chapter 3) is constant along an elliptical orbit;
- velocity from dual numbers agrees with velocity from differences;
- the two ways to find the point on the ground agree.

## At work: one pass over a delta

`ch23_satellite` prints one pass: time, distance to the target, the angle of the camera, the rate
of turning, and the moments when the ground station rises and sets. The viewer shows the same
pass in three dimensions, with the orbit's plane drawn as the bivector it is.

## Where to go from here

The satellite follows its orbit because the program says so. In Volume 2, forces make it move,
and a tumbling satellite is the capstone there too, built three times: after Newton, after
Lagrange and after Hamilton. If computing interests you more than physics, continue with
Volume 4.

## Open questions

- How much astronomy: the Earth as a sphere, turning evenly, is enough. State what is left out
  (flattening, air drag, the precession of the orbit's plane) and how large the errors are.
- Motors instead of a rotor and a position? They are elegant for the chain station–Earth–
  satellite–camera; decide after Chapter 18 is written.
- Length: this chapter may exceed the usual limit; if so, move the ground track to an exercise.
