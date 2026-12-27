# gw_matrix

Solves sparse symmetric positive definite systems by Cholesky factorisation, in the memory of the caller.

Each row of the matrix is stored from its first entry to the diagonal. Such a store is called an envelope, and the factor needs no other places. The size of the envelope depends on the order of the rows, so the crate also finds an order that keeps it small.

```rust
use gw_matrix::{Envelope, Graph, VectorViewMut, reverse_cuthill_mckee};

// four unknowns in a chain: 2, 0, 3, 1
let graph = Graph::new(&[0, 2, 3, 4, 6], &[2, 3, 3, 0, 0, 1])?;

// the order, then the places of the entries
let (mut nodes, mut positions, mut starts) = ([0; 4], [0; 4], [0; 5]);
let order = reverse_cuthill_mckee(graph, &mut nodes, &mut positions)?;
let envelope = Envelope::of_graph(graph, Some(order), &mut starts)?;

// the matrix: 4 on the diagonal, and 1 between neighbours
let mut values = [0.0; 7];
assert_eq!(envelope.value_count(), values.len());
for row in 0..4 {
    envelope.add(&mut values, row, row, 4.0)?;
}
for (row, column) in [(2, 0), (0, 3), (3, 1)] {
    envelope.add(&mut values, row, column, 1.0)?;
}

// the factor replaces the matrix, and the solution replaces the right-hand side
envelope.factor(&mut values)?;
let mut x = [6.0, 5.0, 5.0, 6.0];
envelope.solve(&values, &mut VectorViewMut::new(&mut x))?;
assert!(x.iter().all(|x| (x - 1.0).abs() < 1e-12));
# Ok::<(), gw_matrix::MatrixError>(())
```

Rows, columns, vectors, and errors use the numbers of the caller, also when an order is in use.

## What the crate contains

| Item | What it is |
|---|---|
| `Graph` | Which rows and columns of the matrix have entries, as lists of neighbours |
| `reverse_cuthill_mckee` | Writes an order that places neighbours close to each other |
| `Order` | An order with its inverse, from that function or from the caller |
| `Envelope` | The places of the entries, the factorisation, and the solves |
| `VectorViewMut` | A right-hand side in a slice, with a stride if needed |
| `MatrixError` | Why something was refused, with the row it concerns |

Dense matrices are not in the crate yet. It has no LU or QR factorisation and no eigenvalues.

## What to expect

- The same input gives the same bits on every supported target.
- Nothing is allocated, and no routine needs scratch memory.
- A pivot that is not positive or not finite gives an error with its row. The crate never changes a pivot to go on.
- A chain or a narrow band costs little. A row with `w` stored entries takes about `w * w / 2` multiplications to factorise.

The crate is `no_std` and depends only on `gw_math`. Its documentation gives the order of the operations and the bound on the error.
