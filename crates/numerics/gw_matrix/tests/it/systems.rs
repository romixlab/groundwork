//! Graphs and matrices to test with, and the whole way from a matrix to a solution.

use crate::sequence::Sequence;
use gw_matrix::{Envelope, Graph, Order, VectorViewMut, reverse_cuthill_mckee};

/// The edges of a graph, each listed once.
pub(crate) struct Edges {
    pub(crate) nodes: usize,
    pub(crate) pairs: Vec<(usize, usize)>,
}

/// A graph in compressed form that owns its lists.
pub(crate) struct Lists {
    offsets: Vec<usize>,
    neighbours: Vec<usize>,
}

impl Lists {
    pub(crate) fn graph(&self) -> Graph<'_> {
        Graph::new(&self.offsets, &self.neighbours).unwrap()
    }
}

impl Edges {
    pub(crate) fn new(nodes: usize, pairs: &[(usize, usize)]) -> Self {
        Self {
            nodes,
            pairs: pairs.to_vec(),
        }
    }

    /// The lists of the graph. The neighbours of a node come in the order of the edges.
    pub(crate) fn lists(&self) -> Lists {
        let mut lists = vec![Vec::new(); self.nodes];
        for &(a, b) in &self.pairs {
            lists[a].push(b);
            lists[b].push(a);
        }
        let mut offsets = vec![0];
        let mut neighbours = Vec::new();
        for list in lists {
            neighbours.extend(list);
            offsets.push(neighbours.len());
        }
        Lists { offsets, neighbours }
    }

    /// The same graph with new numbers for its nodes.
    pub(crate) fn renumbered(&self, numbers: &[usize]) -> Self {
        let pairs = self.pairs.iter().map(|&(a, b)| (numbers[a], numbers[b])).collect();
        Self {
            nodes: self.nodes,
            pairs,
        }
    }

    /// Triangles in a row, each joined to the next one by an edge.
    pub(crate) fn triangle_path(triangles: usize) -> Self {
        let mut pairs = Vec::new();
        for first in (0..3 * triangles).step_by(3) {
            if first > 0 {
                pairs.push((first - 1, first));
            }
            pairs.extend([(first, first + 1), (first, first + 2), (first + 1, first + 2)]);
        }
        Self {
            nodes: 3 * triangles,
            pairs,
        }
    }

    /// One chain that runs to and fro in legs of equal length.
    ///
    /// Each point of a leg but the last touches a piece of the next leg, which makes a triangle.
    pub(crate) fn serpentine(legs: usize, leg_points: usize) -> Self {
        let node = |leg: usize, place: usize| {
            let along = if leg.is_multiple_of(2) {
                place
            } else {
                leg_points - 1 - place
            };
            leg * leg_points + along
        };
        let nodes = legs * leg_points;
        let mut pairs: Vec<_> = (1..nodes).map(|point| (point - 1, point)).collect();
        for leg in 1..legs {
            for place in 1..leg_points {
                let point = node(leg - 1, place - 1);
                for other in [node(leg, place - 1), node(leg, place)] {
                    // at a turn the contact is a piece of the chain itself
                    if point + 1 != other {
                        pairs.push((point, other));
                    }
                }
            }
        }
        Self { nodes, pairs }
    }

    /// Pairs of nodes drawn at random, without loops and repeats.
    pub(crate) fn random(sequence: &mut Sequence, nodes: usize, draws: usize) -> Self {
        let mut pairs = Vec::new();
        for _ in 0..draws {
            let (a, b) = (sequence.below(nodes), sequence.below(nodes));
            let pair = (a.min(b), a.max(b));
            if a != b && !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
        Self { nodes, pairs }
    }
}

/// A symmetric matrix by its entries. Each entry off the diagonal is listed once.
pub(crate) struct Matrix {
    pub(crate) edges: Edges,
    pub(crate) entries: Vec<f64>,
    pub(crate) diagonal: Vec<f64>,
}

impl Matrix {
    /// A matrix with random entries whose diagonal exceeds the sum of the other entries by one.
    ///
    /// Such a matrix is positive definite.
    pub(crate) fn dominant(sequence: &mut Sequence, edges: Edges) -> Self {
        let entries = sequence.numbers(edges.pairs.len());
        let mut diagonal = vec![1.0; edges.nodes];
        for (&(a, b), entry) in edges.pairs.iter().zip(&entries) {
            diagonal[a] += entry.abs();
            diagonal[b] += entry.abs();
        }
        Self {
            edges,
            entries,
            diagonal,
        }
    }

    /// All numbers of the matrix, row by row, with its rows and columns in the given order.
    pub(crate) fn dense(&self, nodes: &[usize]) -> Vec<Vec<f64>> {
        let count = nodes.len();
        let mut positions = vec![0; count];
        for (position, &node) in nodes.iter().enumerate() {
            positions[node] = position;
        }
        let mut dense = vec![vec![0.0; count]; count];
        for (node, &number) in self.diagonal.iter().enumerate() {
            dense[positions[node]][positions[node]] = number;
        }
        for (&(a, b), &number) in self.edges.pairs.iter().zip(&self.entries) {
            dense[positions[a]][positions[b]] = number;
            dense[positions[b]][positions[a]] = number;
        }
        dense
    }
}

/// How the rows are ordered.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Rows {
    AsGiven,
    Ordered,
}

/// What the crate makes of a system.
pub(crate) struct Solved {
    pub(crate) nodes: Vec<usize>,
    pub(crate) starts: Vec<usize>,
    pub(crate) factor: Vec<f64>,
    pub(crate) solution: Vec<f64>,
}

impl Solved {
    /// All numbers of the lower factor, row by row, by position.
    pub(crate) fn dense_factor(&self) -> Vec<Vec<f64>> {
        let count = self.nodes.len();
        let mut dense = vec![vec![0.0; count]; count];
        for (row, numbers) in dense.iter_mut().enumerate() {
            let stored = &self.factor[self.starts[row]..self.starts[row + 1]];
            numbers[row + 1 - stored.len()..=row].copy_from_slice(stored);
        }
        dense
    }
}

/// Solves a system with the crate.
pub(crate) fn solve(matrix: &Matrix, rows: Rows, b: &[f64]) -> Solved {
    let count = matrix.edges.nodes;
    let lists = matrix.edges.lists();
    let mut nodes: Vec<usize> = (0..count).collect();
    let mut positions = nodes.clone();
    let order: Option<Order<'_>> = match rows {
        Rows::AsGiven => None,
        Rows::Ordered => Some(reverse_cuthill_mckee(lists.graph(), &mut nodes, &mut positions).unwrap()),
    };
    let mut starts = vec![0; count + 1];
    let envelope = Envelope::of_graph(lists.graph(), order, &mut starts).unwrap();
    let mut factor = vec![0.0; envelope.value_count()];
    for (row, &number) in matrix.diagonal.iter().enumerate() {
        envelope.add(&mut factor, row, row, number).unwrap();
    }
    for (&(row, column), &number) in matrix.edges.pairs.iter().zip(&matrix.entries) {
        envelope.add(&mut factor, row, column, number).unwrap();
    }
    envelope.factor(&mut factor).unwrap();
    let mut solution = b.to_vec();
    envelope.solve(&factor, &mut VectorViewMut::new(&mut solution)).unwrap();
    Solved {
        nodes,
        starts,
        factor,
        solution,
    }
}
