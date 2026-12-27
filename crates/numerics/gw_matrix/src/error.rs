//! Why a matrix, a graph, or a system cannot be used.

use core::error::Error;
use core::fmt;

/// Why a matrix, a graph, or a system cannot be used.
///
/// Every row, column, and node is in the numbering of the caller, also when an [`Order`](crate::Order) is in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixError {
    /// The size needs more numbers than one slice can hold.
    TooLarge,
    /// The stride is shorter than a row, so the rows would overlap.
    StrideTooShort {
        /// The distance between the starts of two rows.
        stride: usize,
        /// The columns of a row.
        columns: usize,
    },
    /// A slice is shorter than what it has to hold.
    TooShort {
        /// The least length.
        needed: usize,
        /// The length of the slice.
        given: usize,
    },
    /// A slice or a vector does not have the one length that fits.
    WrongLength {
        /// The length that fits.
        needed: usize,
        /// The length that was given.
        given: usize,
    },
    /// The offsets of a graph do not ascend from zero, or a neighbour is not a node of the graph.
    BrokenGraph {
        /// The node whose list is wrong.
        node: usize,
    },
    /// The two slices of an order do not undo each other.
    BrokenOrder {
        /// The first position in the order whose node does not lead back to it.
        position: usize,
    },
    /// The row starts of an envelope do not start at zero, or a row is empty or reaches beyond the first column.
    BrokenRowStarts {
        /// The row that is wrong.
        row: usize,
    },
    /// The envelope has no place for the entry.
    OutsideEnvelope {
        /// The row of the entry.
        row: usize,
        /// The column of the entry.
        column: usize,
    },
    /// The pivot of a row is not positive or not finite, so the matrix is not positive definite in `f64`.
    UnusablePivot {
        /// The row of the pivot.
        row: usize,
    },
    /// A number of the solution is infinite or not a number.
    SolutionNotFinite {
        /// The row of the number.
        row: usize,
    },
}

impl fmt::Display for MatrixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => f.write_str("the size needs more numbers than one slice can hold"),
            Self::StrideTooShort { stride, columns } => {
                write!(f, "a stride of {stride} is shorter than a row of {columns} columns")
            }
            Self::TooShort { needed, given } => write!(f, "a length of {given} is less than the {needed} needed"),
            Self::WrongLength { needed, given } => write!(f, "a length of {given} was given where {needed} fits"),
            Self::BrokenGraph { node } => write!(f, "the neighbours of node {node} are not a list of nodes"),
            Self::BrokenOrder { position } => write!(f, "the inverse order does not lead back to position {position}"),
            Self::BrokenRowStarts { row } => write!(f, "the row starts give row {row} no usable length"),
            Self::OutsideEnvelope { row, column } => {
                write!(f, "row {row} and column {column} are outside the envelope")
            }
            Self::UnusablePivot { row } => write!(f, "the pivot of row {row} is not a positive finite number"),
            Self::SolutionNotFinite { row } => write!(f, "the solution is not finite in row {row}"),
        }
    }
}

impl Error for MatrixError {}

/// The most `f64` that one slice can hold.
pub(crate) const NUMBERS_MAX: usize = isize::MAX as usize / size_of::<f64>();

/// Refuses every length but one.
pub(crate) fn check_length(needed: usize, given: usize) -> Result<(), MatrixError> {
    if given == needed {
        Ok(())
    } else {
        Err(MatrixError::WrongLength { needed, given })
    }
}
