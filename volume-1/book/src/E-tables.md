# Multiplication Tables

These tables are printed by the program `code/examples/appe_tables.rs`, with the function
`blade_product` of Chapter 11. The row gives the left factor, the column the right one. The
names are those of the engine, with increasing indices: `e13`, not `e31`.

You should never need to learn them. They are useful for checking a calculation by hand.

## The plane

```text
{{#include ../../code/output/appe_tables.txt:1:7}}
```

The table splits into four blocks. Even times even, in the corners, is the multiplication
table of the complex numbers, with `e12` as $i$.

## Space

```text
{{#include ../../code/output/appe_tables.txt:9:19}}
```

Three patterns are worth looking for:

- The last row and the last column are equal. `e123` commutes with everything.
- The rows and columns `1`, `e12`, `e13`, `e23` contain only the same four elements. They
  are the quaternions.
- In the diagonal stand the squares: four times 1, four times $-1$.

With the cyclic names of the module `space`, change the sign wherever `e13` occurs once, as
a factor or as the result. For the planes this gives:

| | $\mathbf{e}_{23}$ | $\mathbf{e}_{31}$ | $\mathbf{e}_{12}$ |
|---|---|---|---|
| $\mathbf{e}_{23}$ | $-1$ | $-\mathbf{e}_{12}$ | $\mathbf{e}_{31}$ |
| $\mathbf{e}_{31}$ | $\mathbf{e}_{12}$ | $-1$ | $-\mathbf{e}_{23}$ |
| $\mathbf{e}_{12}$ | $-\mathbf{e}_{31}$ | $\mathbf{e}_{23}$ | $-1$ |

## The projective plane

One basis vector, `e0`, squares to zero. In the row and in the column of every element that
contains it, half of the products vanish:

```text
{{#include ../../code/output/appe_tables.txt:21:31}}
```

Chapter 17 gives the elements a meaning. The vectors are lines, the bivectors are points.

## Squares in the larger algebras

Projective space and spacetime have sixteen basis elements, and their tables would fill a
page each. The squares alone say which kinds of motion there are (Chapter 11):

```text
{{#include ../../code/output/ch11_small_algebras.txt:16:22}}
```

To print any other table, change the last lines of `appe_tables.rs`.
`table::<Sta>("Spacetime")` needs a wide window.
