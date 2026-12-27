//! Solves sparse symmetric positive definite systems in the memory of the caller.
//!
//! The matrix is stored by rows, each from its first entry to the diagonal ([`Envelope`]), and is replaced by its
//! Cholesky factor. [`reverse_cuthill_mckee`] finds an order of the rows that keeps those rows short. [`MatrixView`] and
//! [`VectorView`] give a slice rows, columns, and a stride at run time.
//!
//! ```
//! use gw_matrix::{Envelope, Graph, VectorViewMut, reverse_cuthill_mckee};
//!
//! // a chain that visits its unknowns in the order 3, 0, 4, 1, 2
//! let graph = Graph::new(&[0, 2, 4, 5, 6, 8], &[3, 4, 4, 2, 1, 0, 0, 1])?;
//! let (mut nodes, mut positions, mut starts) = ([0; 5], [0; 5], [0; 6]);
//! let order = reverse_cuthill_mckee(graph, &mut nodes, &mut positions)?;
//! let envelope = Envelope::of_graph(graph, Some(order), &mut starts)?;
//! // one place for the first row, and two for each other one
//! assert_eq!(envelope.value_count(), 9);
//!
//! let mut values = [0.0; 9];
//! for (row, diagonal) in [5.0, 5.0, 5.0, 4.0, 5.0].into_iter().enumerate() {
//!     envelope.add(&mut values, row, row, diagonal)?;
//! }
//! for (row, column) in [(3, 0), (0, 4), (4, 1), (1, 2)] {
//!     envelope.add(&mut values, row, column, 2.0)?;
//! }
//! envelope.factor(&mut values)?;
//!
//! // rows, entries, and vectors keep the numbers of the caller
//! let mut x = [9.0, 9.0, 7.0, 6.0, 9.0];
//! envelope.solve(&values, &mut VectorViewMut::new(&mut x))?;
//! assert_eq!(x, [1.0; 5]);
//! # Ok::<(), gw_matrix::MatrixError>(())
//! ```
//!
//! # What is in the crate
//!
//! - **Views** of matrices and vectors: [`MatrixView`], [`MatrixViewMut`], [`VectorView`], [`VectorViewMut`].
//! - **The envelope factorisation:** [`Envelope::of_graph`] finds the places, [`Envelope::add`] fills them,
//!   [`Envelope::factor`] factorises, and [`Envelope::solve`] solves.
//! - **The order:** [`reverse_cuthill_mckee`]. It is apart from the factorisation, so a caller can keep an order or bring
//!   another one ([`Order::new`]).
//!
//! # What is not in the crate
//!
//! - Factorisations of dense matrices, LU, QR, and eigenvalues. The views are shaped to serve them.
//! - Matrices that are symmetric but not positive definite. They end with [`MatrixError::UnusablePivot`].
//! - Regularisation. A caller that wants a larger diagonal adds it with [`Envelope::add`], where it can be seen.
//! - Orders for graphs with wide levels, such as nested dissection. The envelope suits chains and narrow bands.
//!
//! # What is promised
//!
//! - **Equal bits.** Only `+ - * /` and the square root of `gw_math` are used, in the order given below. The same input
//!   gives the same bits on every supported target and in every build profile.
//! - **No allocation.** Every routine works in the slices it is given, and none needs scratch memory. A small matrix can
//!   live on the stack.
//! - **No panic on input.** Lengths, graphs, orders, and row starts are checked, and each fault is a [`MatrixError`].
//! - **No NaN as a result.** A factor or a solution that is not finite is refused with its row.
//! - **`no_std`,** with `gw_math` as the only dependency.
//!
//! # The order of the operations
//!
//! With the rows numbered by position, the factor is computed row by row, and each row from left to right:
//!
//! ```text
//! L[i][j] = (A[i][j] - L[i][f] * L[j][f] - ... - L[i][j-1] * L[j][j-1]) / L[j][j]
//! L[i][i] = sqrt(A[i][i] - L[i][f] * L[i][f] - ... - L[i][i-1] * L[i][i-1])
//! ```
//!
//! The first column `f` is the later one of the first columns of the two rows. The products are subtracted one at a
//! time, from left to right. The forward solve subtracts in the same direction. The backward solve goes from the last row
//! to the first, and takes the products of each row out of the rows above it as soon as its own number is known.
//!
//! The products before `f` have a factor of zero. The results therefore equal those of the textbook factorisation of the
//! full matrix, number for number.
//!
//! # Accuracy
//!
//! The method is stable without a choice of pivots. With `u = 2^-53` and `n` rows, the computed `x` solves a system whose
//! matrix differs from `A` by at most about `(3 * n + 1) * u * |L| * |L^T|` in each entry (N. J. Higham, *Accuracy and
//! Stability of Numerical Algorithms*, second edition, theorem 10.4). The tests hold the residual to this bound.
//!
//! # Cost
//!
//! A row with `w` stored entries costs about `w^2 / 2` multiplications to factorise and `2 * w` to solve. A band of width
//! `w` and `n` rows therefore costs about `n * w^2 / 2` and `2 * n * w`.

#![no_std]

mod envelope;
mod error;
mod graph;
mod order;
mod view;

pub use envelope::Envelope;
pub use error::MatrixError;
pub use graph::Graph;
pub use order::{FAR_END_ROUNDS, Order, reverse_cuthill_mckee};
pub use view::{MatrixView, MatrixViewMut, VectorView, VectorViewMut, matrix_len};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
