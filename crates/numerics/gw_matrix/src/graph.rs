//! The graph of a symmetric matrix.

use crate::error::{MatrixError, check_length};

/// A symmetric graph in compressed form: one list of neighbours, cut into one part per node.
///
/// The neighbours of node `n` are `neighbours[offsets[n]..offsets[n + 1]]`, in any order. The offsets have one number
/// more than the graph has nodes.
///
/// In the graph of a matrix, the nodes are the rows, and an edge joins a row and a column whose entry may differ from
/// zero. The diagonal needs no edge.
///
/// An edge is listed at both of its ends. This is not checked, since the search would cost more than the walk through
/// the graph. An edge that is listed at one end only still gets its place in an [`Envelope`](crate::Envelope), and the
/// order of such a graph is valid but may be a poor one.
#[derive(Clone, Copy, Debug)]
pub struct Graph<'a> {
    offsets: &'a [usize],
    neighbours: &'a [usize],
}

impl<'a> Graph<'a> {
    /// The graph of these lists.
    pub fn new(offsets: &'a [usize], neighbours: &'a [usize]) -> Result<Self, MatrixError> {
        let (Some(&first), Some(&last)) = (offsets.first(), offsets.last()) else {
            return Err(MatrixError::TooShort { needed: 1, given: 0 });
        };
        if first != 0 {
            return Err(MatrixError::BrokenGraph { node: 0 });
        }
        if let Some(node) = offsets.windows(2).position(|pair| pair[0] > pair[1]) {
            return Err(MatrixError::BrokenGraph { node });
        }
        check_length(last, neighbours.len())?;
        let graph = Self { offsets, neighbours };
        let nodes = graph.node_count();
        for node in 0..nodes {
            if graph.neighbours(node).iter().any(|&other| other >= nodes) {
                return Err(MatrixError::BrokenGraph { node });
            }
        }
        Ok(graph)
    }

    /// The number of nodes.
    pub const fn node_count(self) -> usize {
        self.offsets.len() - 1
    }

    /// The neighbours of a node. The caller has compared the node with the count.
    pub(crate) fn neighbours(self, node: usize) -> &'a [usize] {
        &self.neighbours[self.offsets[node]..self.offsets[node + 1]]
    }

    /// The length of a node's list. The caller has compared the node with the count.
    pub(crate) fn degree(self, node: usize) -> usize {
        self.offsets[node + 1] - self.offsets[node]
    }
}
