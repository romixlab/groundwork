//! The Cholesky factorisation of a matrix that is stored by rows from the first entry to the diagonal.

use crate::error::{MatrixError, NUMBERS_MAX, check_length};
use crate::graph::Graph;
use crate::order::Order;
use crate::vector::VectorViewMut;
use gw_math::sqrt;

/// Which entries of a symmetric matrix are stored, and where.
///
/// Only the lower triangle is stored. Each row is kept from its first entry that may differ from zero to the diagonal,
/// zeros in between included. The rows follow each other in one slice of values, and `starts` gives the start of each
/// row and the end of the last one. The Cholesky factor fits the same places: no entry outside becomes non-zero.
///
/// An envelope can carry an [`Order`]. The rows are then stored and eliminated in that order. Every row and column that
/// goes in or comes out stays in the numbering of the caller, and so does the vector of a solve.
///
/// ```
/// use gw_matrix::{Envelope, Graph, VectorViewMut};
///
/// // a chain of three unknowns
/// let graph = Graph::new(&[0, 1, 3, 4], &[1, 0, 2, 1])?;
/// let mut starts = [0; 4];
/// let envelope = Envelope::of_graph(graph, None, &mut starts)?;
/// assert_eq!(envelope.starts(), [0, 1, 3, 5]);
///
/// let mut values = [0.0; 5];
/// for (row, diagonal) in [4.0, 5.0, 5.0].into_iter().enumerate() {
///     envelope.add(&mut values, row, row, diagonal)?;
/// }
/// envelope.add(&mut values, 1, 0, 2.0)?;
/// envelope.add(&mut values, 1, 2, 2.0)?;
///
/// envelope.factor(&mut values)?;
/// assert_eq!(values, [2.0, 1.0, 2.0, 1.0, 2.0]);
/// let mut x = [6.0, 9.0, 7.0];
/// envelope.solve(&values, &mut VectorViewMut::new(&mut x))?;
/// assert_eq!(x, [1.0, 1.0, 1.0]);
/// # Ok::<(), gw_matrix::MatrixError>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Envelope<'a> {
    starts: &'a [usize],
    order: Option<Order<'a>>,
}

/// The place of one stored row.
#[derive(Clone, Copy)]
struct Span {
    /// The first column that is stored.
    first: usize,
    /// Where that column is in the values.
    start: usize,
    /// Where the diagonal is in the values.
    diagonal: usize,
}

impl<'a> Envelope<'a> {
    /// An envelope from row starts that were kept.
    ///
    /// `starts` has one number more than the matrix has rows. An order, if any, is the one the starts were made with.
    pub fn new(starts: &'a [usize], order: Option<Order<'a>>) -> Result<Self, MatrixError> {
        let Some(&first) = starts.first() else {
            return Err(MatrixError::TooShort { needed: 1, given: 0 });
        };
        let envelope = Self { starts, order };
        let rows = envelope.rows();
        if let Some(order) = order {
            check_length(rows, order.nodes().len())?;
        }
        if first != 0 {
            // without a row there is no order to ask either
            let row = if rows == 0 { 0 } else { envelope.node(0) };
            return Err(MatrixError::BrokenRowStarts { row });
        }
        for (position, pair) in starts.windows(2).enumerate() {
            // a row has its diagonal, and at most every column before it
            let fits = pair[0] < pair[1] && pair[1] - pair[0] <= position + 1;
            if !fits {
                let row = envelope.node(position);
                return Err(MatrixError::BrokenRowStarts { row });
            }
        }
        Ok(envelope)
    }

    /// The smallest envelope that has a place for every edge of a graph.
    ///
    /// The row starts are written to `starts`, which has one number more than the graph has nodes. The count of the
    /// values is checked: an envelope that no slice of `f64` can hold gives [`MatrixError::TooLarge`]. This happens
    /// before any memory for the values is needed, which [`Envelope::value_count`] then gives.
    pub fn of_graph(graph: Graph<'_>, order: Option<Order<'a>>, starts: &'a mut [usize]) -> Result<Self, MatrixError> {
        let rows = graph.node_count();
        check_length(rows + 1, starts.len())?;
        if let Some(order) = order {
            check_length(rows, order.nodes().len())?;
        }
        let place = |node: usize| order.map_or(node, |order| order.positions()[node]);
        // first the first column of each row, one place after its start
        starts[0] = 0;
        for row in 0..rows {
            starts[row + 1] = row;
        }
        for node in 0..rows {
            for &other in graph.neighbours(node) {
                let (a, b) = (place(node), place(other));
                let first = &mut starts[a.max(b) + 1];
                *first = a.min(b).min(*first);
            }
        }
        let mut end = 0_usize;
        for (row, start) in starts[1..].iter_mut().enumerate() {
            let len = row - *start + 1;
            end = end
                .checked_add(len)
                .filter(|&end| end <= NUMBERS_MAX)
                .ok_or(MatrixError::TooLarge)?;
            *start = end;
        }
        Ok(Self { starts, order })
    }

    /// The number of rows of the matrix.
    pub const fn rows(self) -> usize {
        self.starts.len() - 1
    }

    /// The number of values that are stored, which is the length of the slice for them.
    pub const fn value_count(self) -> usize {
        self.starts[self.rows()]
    }

    /// Where each stored row starts in the values, and where the last one ends.
    pub const fn starts(self) -> &'a [usize] {
        self.starts
    }

    /// The order of the rows, if they are not stored as the caller numbers them.
    pub const fn order(self) -> Option<Order<'a>> {
        self.order
    }

    /// Where an entry is in the values.
    ///
    /// Row and column can be swapped, since both name the one stored entry of a symmetric matrix.
    pub fn position(self, row: usize, column: usize) -> Result<usize, MatrixError> {
        let outside = MatrixError::OutsideEnvelope { row, column };
        let (Some(a), Some(b)) = (self.place(row), self.place(column)) else {
            return Err(outside);
        };
        let (low, high) = (a.min(b), a.max(b));
        let span = self.span(high);
        if low < span.first {
            return Err(outside);
        }
        Ok(span.start + (low - span.first))
    }

    /// Adds a number to an entry of the matrix.
    ///
    /// An entry off the diagonal stands for both of its places in the symmetric matrix, so it is added once, not once
    /// for each triangle. An entry outside the envelope is refused with [`MatrixError::OutsideEnvelope`].
    pub fn add(self, values: &mut [f64], row: usize, column: usize, amount: f64) -> Result<(), MatrixError> {
        check_length(self.value_count(), values.len())?;
        values[self.position(row, column)?] += amount;
        Ok(())
    }

    /// Replaces a symmetric positive definite matrix by its lower Cholesky factor.
    ///
    /// The factor `L` satisfies `L * L^T = A`, and it is stored in the places of `A`. After a success each of its
    /// numbers is finite and its diagonal is positive.
    ///
    /// [`MatrixError::UnusablePivot`] names the first row, in the order of elimination, whose pivot is not positive or
    /// not finite. An infinity or a NaN in the matrix ends there too. The values are partly overwritten then. A pivot
    /// is never changed to go on.
    pub fn factor(self, values: &mut [f64]) -> Result<(), MatrixError> {
        check_length(self.value_count(), values.len())?;
        for position in 0..self.rows() {
            let span = self.span(position);
            let (done, rest) = values.split_at_mut(span.start);
            let (left, right) = rest.split_at_mut(position - span.first);
            for column in span.first..position {
                let other = self.span(column);
                // both rows are zero before the later one of their first columns
                let first = span.first.max(other.first);
                let (known, unknown) = left.split_at_mut(column - span.first);
                let known = &known[first - span.first..];
                let other_known = &done[other.start + (first - other.first)..other.diagonal];
                unknown[0] = subtract_products(unknown[0], known, other_known) / done[other.diagonal];
            }
            let pivot = subtract_products(right[0], left, left);
            // the comparison is false for a NaN
            if pivot > 0.0 && pivot.is_finite() {
                right[0] = sqrt(pivot);
            } else {
                let row = self.node(position);
                return Err(MatrixError::UnusablePivot { row });
            }
        }
        Ok(())
    }

    /// Replaces `b` by the solution of `L * y = b`, the first half of [`Envelope::solve`].
    ///
    /// `factor` comes from [`Envelope::factor`]. The number that belongs to a row stays at that row. An infinity or a
    /// NaN gives [`MatrixError::SolutionNotFinite`], and the vector is partly overwritten then.
    pub fn forward(self, factor: &[f64], vector: &mut VectorViewMut<'_>) -> Result<(), MatrixError> {
        self.check_system(factor, vector)?;
        for position in 0..self.rows() {
            let span = self.span(position);
            let row = self.node(position);
            let mut value = vector.read(row);
            for (&entry, column) in factor[span.start..span.diagonal].iter().zip(span.first..) {
                value -= entry * vector.read(self.node(column));
            }
            vector.write(row, finite(value / factor[span.diagonal], row)?);
        }
        Ok(())
    }

    /// Replaces `y` by the solution of `L^T * x = y`, the second half of [`Envelope::solve`].
    ///
    /// It takes and refuses the same as [`Envelope::forward`].
    pub fn backward(self, factor: &[f64], vector: &mut VectorViewMut<'_>) -> Result<(), MatrixError> {
        self.check_system(factor, vector)?;
        for position in (0..self.rows()).rev() {
            let span = self.span(position);
            let row = self.node(position);
            let value = finite(vector.read(row) / factor[span.diagonal], row)?;
            vector.write(row, value);
            for (&entry, column) in factor[span.start..span.diagonal].iter().zip(span.first..) {
                let above = self.node(column);
                vector.write(above, vector.read(above) - entry * value);
            }
        }
        Ok(())
    }

    /// Replaces `b` by the solution of `A * x = b`.
    ///
    /// `factor` comes from [`Envelope::factor`], and one factor serves any number of vectors. An infinity or a NaN
    /// gives [`MatrixError::SolutionNotFinite`], and the vector is partly overwritten then.
    pub fn solve(self, factor: &[f64], vector: &mut VectorViewMut<'_>) -> Result<(), MatrixError> {
        self.forward(factor, vector)?;
        self.backward(factor, vector)
    }

    /// Compares the lengths of a factor and a vector with the matrix.
    fn check_system(self, factor: &[f64], vector: &VectorViewMut<'_>) -> Result<(), MatrixError> {
        check_length(self.value_count(), factor.len())?;
        check_length(self.rows(), vector.len())
    }

    /// The stored row at a position.
    fn span(self, position: usize) -> Span {
        let start = self.starts[position];
        let diagonal = self.starts[position + 1] - 1;
        Span {
            first: position - (diagonal - start),
            start,
            diagonal,
        }
    }

    /// The caller's number of the row at a position.
    fn node(self, position: usize) -> usize {
        self.order.map_or(position, |order| order.nodes()[position])
    }

    /// The position of a row of the caller, if the matrix has it.
    fn place(self, row: usize) -> Option<usize> {
        match self.order {
            Some(order) => order.positions().get(row).copied(),
            None => Some(row).filter(|&row| row < self.rows()),
        }
    }
}

/// Subtracts the products of two rows from a number, one after the other from the first column to the last.
fn subtract_products(from: f64, a: &[f64], b: &[f64]) -> f64 {
    let mut value = from;
    for (&a, &b) in a.iter().zip(b) {
        value -= a * b;
    }
    value
}

/// The number, if it is finite.
fn finite(value: f64, row: usize) -> Result<f64, MatrixError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(MatrixError::SolutionNotFinite { row })
    }
}
