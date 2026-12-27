//! The order in which the rows of a matrix are eliminated.

use crate::error::{MatrixError, check_length};
use crate::graph::Graph;

/// How often [`reverse_cuthill_mckee`] looks for a start that is farther out, for each component.
///
/// A round that finds none leaves nothing for the later ones, so the walk ends there.
pub const FAR_END_ROUNDS: usize = 8;

/// The mark of a node that has no position yet. No position is as large, since a slice cannot be as long.
const UNPLACED: usize = usize::MAX;

/// An order of the nodes of a graph, with its inverse.
///
/// It comes from [`reverse_cuthill_mckee`], or from any other source through [`Order::new`].
#[derive(Clone, Copy, Debug)]
pub struct Order<'a> {
    nodes: &'a [usize],
    positions: &'a [usize],
}

impl<'a> Order<'a> {
    /// An order from its two slices.
    ///
    /// The first slice gives the node at each position, and the second one gives the position of each node. Each has to
    /// undo the other.
    pub fn new(nodes: &'a [usize], positions: &'a [usize]) -> Result<Self, MatrixError> {
        check_length(nodes.len(), positions.len())?;
        // each position leads to a node and back, so no node comes twice, and with equal lengths none is left out
        for (position, &node) in nodes.iter().enumerate() {
            if positions.get(node) != Some(&position) {
                return Err(MatrixError::BrokenOrder { position });
            }
        }
        Ok(Self { nodes, positions })
    }

    /// The node at each position.
    pub const fn nodes(self) -> &'a [usize] {
        self.nodes
    }

    /// The position of each node.
    pub const fn positions(self) -> &'a [usize] {
        self.positions
    }
}

/// Writes the reverse Cuthill-McKee order of a graph.
///
/// The order places neighbours close to each other, which keeps an [`Envelope`](crate::Envelope) small. Both slices
/// have one number for each node: `nodes` receives the node at each position, and `positions` the position of each
/// node. No other memory is needed.
///
/// The order is one fixed function of the graph, whatever the order inside the lists of neighbours:
///
/// 1. The components follow each other by their lowest node.
/// 2. The walk through a component starts at the node of least degree. Among equals the lowest node is taken.
/// 3. The start is moved outwards at most [`FAR_END_ROUNDS`] times. The node of least degree, then of lowest number, in
///    the last level of the walk becomes the start if the walk from there has more levels.
/// 4. The walk goes level by level. It appends the new neighbours of each node by ascending degree, then by number.
/// 5. The positions inside the component are reversed.
///
/// The degree of a node is the length of its list. The work is that of a few walks through the graph and of sorting
/// each list of neighbours.
///
/// ```
/// use gw_matrix::{Graph, reverse_cuthill_mckee};
///
/// // the path 3, 0, 4, 1, 2
/// let offsets = [0, 2, 4, 5, 6, 8];
/// let neighbours = [3, 4, 4, 2, 1, 0, 0, 1];
/// let (mut nodes, mut positions) = ([0; 5], [0; 5]);
/// let order = reverse_cuthill_mckee(Graph::new(&offsets, &neighbours)?, &mut nodes, &mut positions)?;
/// assert_eq!(order.nodes(), [3, 0, 4, 1, 2]);
/// assert_eq!(order.positions(), [1, 3, 4, 0, 2]);
/// # Ok::<(), gw_matrix::MatrixError>(())
/// ```
pub fn reverse_cuthill_mckee<'a>(
    graph: Graph<'_>,
    nodes: &'a mut [usize],
    positions: &'a mut [usize],
) -> Result<Order<'a>, MatrixError> {
    let count = graph.node_count();
    check_length(count, nodes.len())?;
    check_length(count, positions.len())?;
    positions.fill(UNPLACED);
    let mut placed = 0;
    for lowest in 0..count {
        // once is enough for a component, unless an edge is listed at one end only
        while positions[lowest] == UNPLACED {
            let component = walk_component(graph, lowest, &mut nodes[placed..], positions);
            component.reverse();
            for (offset, &node) in component.iter().enumerate() {
                positions[node] = placed + offset;
            }
            placed += component.len();
        }
    }
    Ok(Order { nodes, positions })
}

/// What a walk through a component found.
struct Walk {
    /// How many nodes it reached.
    reached: usize,
    /// Where the last level starts in the list of the nodes.
    last_level: usize,
    /// How many levels follow the first.
    depth: usize,
}

/// Lists the component of a node in the Cuthill-McKee order, not reversed, at the front of `queue`.
fn walk_component<'q>(graph: Graph<'_>, node: usize, queue: &'q mut [usize], marks: &mut [usize]) -> &'q mut [usize] {
    let mut found = walk(graph, node, queue, marks);
    let mut start = least_degree(graph, &queue[..found.reached]);
    unmark(&queue[..found.reached], marks);
    found = walk(graph, start, queue, marks);
    for _ in 0..FAR_END_ROUNDS {
        let candidate = least_degree(graph, &queue[found.last_level..found.reached]);
        unmark(&queue[..found.reached], marks);
        let other = walk(graph, candidate, queue, marks);
        if other.depth > found.depth {
            start = candidate;
            found = other;
        } else {
            unmark(&queue[..other.reached], marks);
            found = walk(graph, start, queue, marks);
            break;
        }
    }
    &mut queue[..found.reached]
}

/// Walks level by level from a node to every node it can reach that has no mark, and marks them.
fn walk(graph: Graph<'_>, start: usize, queue: &mut [usize], marks: &mut [usize]) -> Walk {
    // any number but UNPLACED is a mark; the position replaces it later
    marks[start] = 0;
    queue[0] = start;
    let mut reached = 1;
    let mut level = 0..1;
    let mut depth = 0;
    loop {
        let next_level = reached;
        for place in level.clone() {
            let first_new = reached;
            for &node in graph.neighbours(queue[place]) {
                if marks[node] == UNPLACED {
                    marks[node] = 0;
                    queue[reached] = node;
                    reached += 1;
                }
            }
            // no two keys are equal, so the sort has one result
            queue[first_new..reached].sort_unstable_by_key(|&node| (graph.degree(node), node));
        }
        if reached == next_level {
            return Walk {
                reached,
                last_level: level.start,
                depth,
            };
        }
        level = next_level..reached;
        depth += 1;
    }
}

/// The node of least degree in a list that is not empty; the lowest one among equals.
fn least_degree(graph: Graph<'_>, nodes: &[usize]) -> usize {
    let mut least = nodes[0];
    for &node in nodes {
        if (graph.degree(node), node) < (graph.degree(least), least) {
            least = node;
        }
    }
    least
}

/// Takes the marks of these nodes away.
fn unmark(nodes: &[usize], marks: &mut [usize]) {
    for &node in nodes {
        marks[node] = UNPLACED;
    }
}
