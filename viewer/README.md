# Interactive views

Views of the ideas in *Vectors That Multiply*, in three dimensions, to turn with the mouse.
They are extras: every chapter can be understood without them.

```sh
cd viewer
cargo run --example rotor     # Volume 1, Chapter 8: what a rotor does to a vector
cargo run --example screw     # Volume 1, Chapter 18: two poses, and the screw between them
cargo run --example spheres   # Volume 1, Chapter 19: the circle in which two spheres meet
cargo run --example satellite # Volume 1, Chapter 23: one pass over a river delta
cargo run --example racket    # Volume 2, Chapter 11: the racket that flips
cargo run --example tumble    # Volume 2, Chapter 20: a satellite that swings or tumbles
```

| Input | Effect |
|---|---|
| drag with the left mouse button | look from another side |
| mouse wheel | closer or farther |
| space | pause |
| arrow keys, number keys | change the view: see the line at the bottom of the window |
| Esc | leave |

The first build compiles [Bevy](https://bevy.org), a game engine that does the drawing here.
That takes from one to several minutes and some gigabytes in `target/`. This is why the
viewer is a package of its own, and why the library and the examples of the books do not
depend on it.

On Linux, Bevy needs
[a few system packages](https://github.com/bevyengine/bevy/blob/latest/docs/linux_dependencies.md).

## How it is made

`src/draw.rs` has a trait `Draw` with methods for vectors and bivectors, implemented for
Bevy's `Gizmos`. A bivector is a disc of the right size in its plane, with arrowheads for
its sense of turning. `src/camera.rs` turns the camera with a `Rotor3` of the library. In
the book the third axis points up, in Bevy the second one does; the function `to_bevy`
converts.

`VIEWER_SCREENSHOT=picture.png cargo run --example rotor` saves a picture after a few
seconds and leaves.
