# Appendix E · Multiplication Tables

These tables are printed by the program `code/examples/appe_tables.rs`, with the function
`blade_product` of Chapter 11. The row gives the left factor, the column the right one. The
names are those of the engine, with increasing indices: `e13`, not `e31`.

You should never need to learn them. They are useful for checking a calculation by hand.

## The plane

```text
G2: the plane
       |    1   e1   e2  e12
----------------------------
    1  |    1   e1   e2  e12
   e1  |   e1    1  e12   e2
   e2  |   e2 -e12    1  -e1
  e12  |  e12  -e2   e1   -1
```

The table splits into four blocks. Even times even, in the corners, is the multiplication
table of the complex numbers, with `e12` as $i$.

## Space

```text
G3: space
        |     1    e1    e2    e3   e12   e13   e23  e123
---------------------------------------------------------
     1  |     1    e1    e2    e3   e12   e13   e23  e123
    e1  |    e1     1   e12   e13    e2    e3  e123   e23
    e2  |    e2  -e12     1   e23   -e1 -e123    e3  -e13
    e3  |    e3  -e13  -e23     1  e123   -e1   -e2   e12
   e12  |   e12   -e2    e1  e123    -1  -e23   e13   -e3
   e13  |   e13   -e3 -e123    e1   e23    -1  -e12    e2
   e23  |   e23  e123   -e3    e2  -e13   e12    -1   -e1
  e123  |  e123   e23  -e13   e12   -e3    e2   -e1    -1
```

Three patterns are worth looking for:

- The last row and the last column are equal. `e123` commutes with everything.
- The rows and columns `1`, `e12`, `e13`, `e23` contain only the same four elements. They
  are the quaternions.
- In the diagonal stand the squares: four times 1, four times $-1$.

With the cyclic names of the module `space`, change the sign wherever `e13` occurs once, as
a factor or as the result. For the planes this gives:

| | $\mathbf{e} _{23}$ | $\mathbf{e} _{31}$ | $\mathbf{e} _{12}$ |
|---|---|---|---|
| $\mathbf{e} _{23}$ | $-1$ | $-\mathbf{e} _{12}$ | $\mathbf{e} _{31}$ |
| $\mathbf{e} _{31}$ | $\mathbf{e} _{12}$ | $-1$ | $-\mathbf{e} _{23}$ |
| $\mathbf{e} _{12}$ | $-\mathbf{e} _{31}$ | $\mathbf{e} _{23}$ | $-1$ |

## The projective plane

One basis vector, `e0`, squares to zero. In the row and in the column of every element that
contains it, half of the products vanish:

```text
Pga2: the projective plane
        |     1    e0    e1    e2   e01   e02   e12  e012
---------------------------------------------------------
     1  |     1    e0    e1    e2   e01   e02   e12  e012
    e0  |    e0     0   e01   e02     0     0  e012     0
    e1  |    e1  -e01     1   e12   -e0 -e012    e2  -e02
    e2  |    e2  -e02  -e12     1  e012   -e0   -e1   e01
   e01  |   e01     0    e0  e012     0     0   e02     0
   e02  |   e02     0 -e012    e0     0     0  -e01     0
   e12  |   e12  e012   -e2    e1  -e02   e01    -1   -e0
  e012  |  e012     0  -e02   e01     0     0   -e0     0
```

Chapter 17 gives the elements a meaning. The vectors are lines, the bivectors are points.

## Squares in the larger algebras

Projective space and spacetime have sixteen basis elements, and their tables would fill a
page each. The squares alone say which kinds of motion there are (Chapter 11):

```text
spacetime
   1: 1 g0 g01 g02 g03 g123
  -1: g1 g2 g3 g12 g13 g23 g012 g013 g023 g0123
projective space
   1: 1 e1 e2 e3
  -1: e12 e13 e23 e123
   0: e0 e01 e02 e03 e012 e013 e023 e0123
```

To print any other table, change the last lines of `appe_tables.rs`.
`table::<Sta>("Spacetime")` needs a wide window.
