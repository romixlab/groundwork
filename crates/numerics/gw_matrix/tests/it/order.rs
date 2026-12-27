//! The reverse Cuthill-McKee order, against graphs worked by hand and against what the envelope needs.

use crate::sequence::Sequence;
use crate::systems::Edges;
use gw_matrix::{Envelope, Graph, MatrixError, Order, reverse_cuthill_mckee};

/// The nodes in their new order. The inverse is checked on the way.
fn order(edges: &Edges) -> Vec<usize> {
    let lists = edges.lists();
    let (mut nodes, mut positions) = (vec![7; edges.nodes], vec![7; edges.nodes]);
    let order = reverse_cuthill_mckee(lists.graph(), &mut nodes, &mut positions).unwrap();
    assert!(Order::new(order.nodes(), order.positions()).is_ok());
    nodes
}

/// How many values the envelope has with the rows as given, and with the rows ordered.
fn value_counts(edges: &Edges) -> (usize, usize) {
    let lists = edges.lists();
    let count = edges.nodes;
    let (mut nodes, mut positions) = (vec![0; count], vec![0; count]);
    let order = reverse_cuthill_mckee(lists.graph(), &mut nodes, &mut positions).unwrap();
    let (mut given, mut ordered) = (vec![0; count + 1], vec![0; count + 1]);
    (
        Envelope::of_graph(lists.graph(), None, &mut given)
            .unwrap()
            .value_count(),
        Envelope::of_graph(lists.graph(), Some(order), &mut ordered)
            .unwrap()
            .value_count(),
    )
}

#[test]
fn small_graphs_worked_by_hand() {
    assert_eq!(order(&Edges::new(0, &[])), [0_usize; 0]);
    assert_eq!(order(&Edges::new(1, &[])), [0]);
    // a path: both ends have degree one, and 2 is the lower one
    assert_eq!(
        order(&Edges::new(5, &[(3, 0), (0, 4), (4, 1), (1, 2)])),
        [3, 0, 4, 1, 2]
    );
    // a ring: all degrees are equal, so the walk is 0, then 1 and 3, then 2
    assert_eq!(order(&Edges::new(4, &[(0, 1), (1, 2), (2, 3), (3, 0)])), [2, 3, 1, 0]);
}

#[test]
fn parts_follow_each_other_by_their_lowest_node() {
    // node 0 alone, a star round 1 with the tips 3, 4, and 6, and the pair 2 and 5
    let edges = Edges::new(7, &[(1, 6), (1, 4), (1, 3), (5, 2)]);
    assert_eq!(order(&edges), [0, 6, 4, 1, 3, 5, 2]);
}

#[test]
fn the_start_moves_to_the_far_end() {
    // Two triangles joined by the path 3, 4, 5, with the tip 0 at its middle. The tip has the least degree, but the walk
    // from it has four levels, and the walk from 1 has five.
    let pairs = [(1, 2), (1, 3), (2, 3), (3, 4), (4, 5), (5, 6), (5, 7), (6, 7), (0, 4)];
    let edges = Edges::new(8, &pairs);
    assert_eq!(order(&edges), [7, 6, 5, 0, 4, 3, 2, 1]);

    let lists = edges.lists();
    let mut starts = [0; 9];
    Envelope::of_graph(lists.graph(), None, &mut starts).unwrap();
    assert_eq!(starts, [0, 1, 2, 4, 7, 12, 14, 16, 19]);
    let (mut nodes, mut positions) = ([0; 8], [0; 8]);
    let order = reverse_cuthill_mckee(lists.graph(), &mut nodes, &mut positions).unwrap();
    Envelope::of_graph(lists.graph(), Some(order), &mut starts).unwrap();
    assert_eq!(starts, [0, 1, 3, 6, 7, 10, 12, 14, 17]);
}

#[test]
fn a_path_of_triangles_gets_its_smallest_envelope_back() {
    let mut sequence = Sequence::new(6);
    for triangles in [1, 2, 3, 10, 50] {
        // numbered along the path, a triangle has rows of 2, 2, and 3 values, and the first one has 1, 2, and 3
        let smallest = 7 * triangles - 1;
        let edges = Edges::triangle_path(triangles);
        assert_eq!(value_counts(&edges), (smallest, smallest));
        let mixed = edges.renumbered(&sequence.permutation(3 * triangles));
        let (given, ordered) = value_counts(&mixed);
        assert_eq!(ordered, smallest);
        assert!(ordered <= given, "{ordered} is more than {given}");
    }
}

#[test]
fn a_long_serpentine_keeps_a_narrow_envelope() {
    let edges = Edges::serpentine(26, 36);
    assert_eq!(edges.nodes, 936);
    let whole_triangle = 936 * 937 / 2;
    let (_, ordered) = value_counts(&edges);
    // The walk starts in a corner, and its levels run across the 26 legs. A row reaches back over two levels at most.
    assert!(ordered < whole_triangle / 8, "{ordered} values");
}

#[test]
fn the_lists_may_have_any_order() {
    let mut sequence = Sequence::new(7);
    for nodes in [5, 40, 200] {
        let mut edges = Edges::random(&mut sequence, nodes, 2 * nodes);
        let expected = order(&edges);
        edges.pairs.reverse();
        assert_eq!(order(&edges), expected);
    }
}

#[test]
fn an_edge_at_one_end_only_still_gets_a_place() {
    // node 2 lists 0, and 0 lists nobody; 1 lists 2
    let graph = Graph::new(&[0, 0, 1, 2], &[2, 0]).unwrap();
    let (mut nodes, mut positions) = ([0; 3], [0; 3]);
    let order = reverse_cuthill_mckee(graph, &mut nodes, &mut positions).unwrap();
    assert!(Order::new(order.nodes(), order.positions()).is_ok());
    for order in [None, Some(order)] {
        let mut starts = [0; 4];
        let envelope = Envelope::of_graph(graph, order, &mut starts).unwrap();
        assert!(envelope.position(0, 2).is_ok());
        assert!(envelope.position(2, 1).is_ok());
    }
}

#[test]
fn slices_that_do_not_undo_each_other_are_no_order() {
    let refused = |nodes: &[usize], positions: &[usize]| Order::new(nodes, positions).unwrap_err();
    assert!(Order::new(&[], &[]).is_ok());
    assert_eq!(refused(&[0, 1], &[0]), MatrixError::WrongLength { needed: 2, given: 1 });
    assert_eq!(refused(&[0, 0], &[0, 1]), MatrixError::BrokenOrder { position: 1 });
    assert_eq!(refused(&[1, 2], &[1, 0]), MatrixError::BrokenOrder { position: 1 });
}
