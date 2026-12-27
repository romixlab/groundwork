//! The factorisation and the solves, against the textbook method on the full matrix.

use crate::reference;
use crate::sequence::Sequence;
use crate::systems::{Edges, Matrix, Rows, solve};
use gw_matrix::{Envelope, MatrixError, MatrixViewMut, Order, VectorViewMut};

/// Compares every number of the factor and the solution with the textbook method.
///
/// They are equal and not only close: both subtract the same products in the same order, and those that the envelope
/// leaves out are zero. The comparison is by value, since a zero may have the other sign.
fn check(matrix: &Matrix, rows: Rows, b: &[f64]) {
    let solved = solve(matrix, rows, b);
    let expected = reference::factor(&matrix.dense(&solved.nodes));
    assert_eq!(solved.dense_factor(), expected, "the factor, {rows:?}");
    let by_position = |numbers: &[f64]| -> Vec<f64> { solved.nodes.iter().map(|&node| numbers[node]).collect() };
    assert_eq!(
        by_position(&solved.solution),
        reference::solve(&expected, &by_position(b)),
        "the solution, {rows:?}"
    );
}

#[test]
fn random_matrices_give_the_numbers_of_the_full_method() {
    let mut sequence = Sequence::new(1);
    for nodes in 1..=60 {
        // from a few parts that hang apart to graphs with many cycles
        for draws in [nodes / 2, nodes, 3 * nodes] {
            let edges = Edges::random(&mut sequence, nodes, draws);
            let matrix = Matrix::dominant(&mut sequence, edges);
            let b = sequence.numbers(nodes);
            check(&matrix, Rows::AsGiven, &b);
            check(&matrix, Rows::Ordered, &b);
        }
    }
}

#[test]
fn a_serpentine_gives_the_numbers_of_the_full_method() {
    let mut sequence = Sequence::new(2);
    let edges = Edges::serpentine(9, 12);
    let matrix = Matrix::dominant(&mut sequence, edges);
    let b = sequence.numbers(matrix.edges.nodes);
    check(&matrix, Rows::AsGiven, &b);
    check(&matrix, Rows::Ordered, &b);
}

#[test]
fn an_empty_system_has_an_empty_solution() {
    for rows in [Rows::AsGiven, Rows::Ordered] {
        let matrix = Matrix::dominant(&mut Sequence::new(3), Edges::new(0, &[]));
        let solved = solve(&matrix, rows, &[]);
        assert_eq!(solved.starts, [0]);
        assert!(solved.factor.is_empty());
        assert!(solved.solution.is_empty());
    }
}

#[test]
fn a_single_unknown_is_a_division() {
    let matrix = Matrix {
        edges: Edges::new(1, &[]),
        entries: Vec::new(),
        diagonal: vec![9.0],
    };
    for rows in [Rows::AsGiven, Rows::Ordered] {
        let solved = solve(&matrix, rows, &[18.0]);
        assert_eq!((solved.factor, solved.solution), (vec![3.0], vec![2.0]));
    }
}

#[test]
fn a_column_of_a_matrix_is_solved_in_place() {
    // the factor of [[4, 2, 0], [2, 5, 2], [0, 2, 5]]
    let envelope = Envelope::new(&[0, 1, 3, 5], None).unwrap();
    let factor = [2.0, 1.0, 2.0, 1.0, 2.0];
    let mut numbers = [-1.0, 6.0, -1.0, 9.0, -1.0, 7.0];
    let mut matrix = MatrixViewMut::new(&mut numbers, 3, 2).unwrap();
    envelope.solve(&factor, &mut matrix.column_mut(1).unwrap()).unwrap();
    assert_eq!(numbers, [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0]);
}

#[test]
fn an_entry_goes_to_its_place_from_both_sides() {
    // rows of 1, 2, 1, and 3 entries: the third row has no entry before its diagonal
    let starts = [0, 1, 3, 4, 7];
    let envelope = Envelope::new(&starts, None).unwrap();
    let mut values = [0.0; 7];
    envelope.add(&mut values, 3, 1, 0.5).unwrap();
    envelope.add(&mut values, 1, 3, 0.25).unwrap();
    envelope.add(&mut values, 2, 2, 8.0).unwrap();
    assert_eq!(values, [0.0, 0.0, 0.0, 8.0, 0.75, 0.0, 0.0]);
    for (row, column) in [(2, 1), (1, 2), (3, 0), (0, 3), (4, 0), (0, 4), (4, 4)] {
        let outside = MatrixError::OutsideEnvelope { row, column };
        assert_eq!(envelope.position(row, column), Err(outside));
        assert_eq!(envelope.add(&mut values, row, column, 1.0), Err(outside));
    }
    assert_eq!(values, [0.0, 0.0, 0.0, 8.0, 0.75, 0.0, 0.0]);
}

#[test]
fn faults_name_the_row_of_the_caller() {
    // the chain 3, 0, 4, 1, 2, stored in that order
    let (nodes, positions) = ([3, 0, 4, 1, 2], [1, 3, 4, 0, 2]);
    let order = Order::new(&nodes, &positions).unwrap();
    let starts = [0, 1, 3, 5, 7, 9];
    let envelope = Envelope::new(&starts, Some(order)).unwrap();
    assert_eq!(envelope.position(4, 0), Ok(3));
    assert_eq!(
        envelope.add(&mut [0.0; 9], 3, 4, 1.0),
        Err(MatrixError::OutsideEnvelope { row: 3, column: 4 })
    );
    let mut values = [0.0; 9];
    for (row, number) in [1.0, 1.0, 1.0, 1.0, -1.0].into_iter().enumerate() {
        envelope.add(&mut values, row, row, number).unwrap();
    }
    assert_eq!(envelope.factor(&mut values), Err(MatrixError::UnusablePivot { row: 4 }));
    let factor = [1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0];
    let mut b = [1.0, f64::INFINITY, 1.0, 1.0, 1.0];
    assert_eq!(
        envelope.solve(&factor, &mut VectorViewMut::new(&mut b)),
        Err(MatrixError::SolutionNotFinite { row: 1 })
    );
    let short = [0, 1, 3, 3, 5, 7];
    assert_eq!(
        Envelope::new(&short, Some(order)).unwrap_err(),
        MatrixError::BrokenRowStarts { row: 4 }
    );
}
