//! Input that cannot be used gives a typed error.

use gw_matrix::{Envelope, Graph, MatrixError, VectorViewMut, matrix_len, reverse_cuthill_mckee};

#[test]
fn sizes_are_counted_without_overflow() {
    assert_eq!(matrix_len(3, 4, 6), Ok(16));
    assert_eq!(matrix_len(0, 4, 6), Ok(0));
    assert_eq!(matrix_len(usize::MAX, 0, 6), Ok(0));
    assert_eq!(
        matrix_len(3, 4, 3),
        Err(MatrixError::StrideTooShort { stride: 3, columns: 4 })
    );
    let most = isize::MAX as usize / 8;
    assert_eq!(matrix_len(1, most, most), Ok(most));
    for (rows, columns) in [(1, most + 1), (usize::MAX, 2), (2, usize::MAX), (usize::MAX, 1)] {
        assert_eq!(matrix_len(rows, columns, columns), Err(MatrixError::TooLarge));
    }
}

#[test]
fn broken_graphs_are_refused() {
    let refused = |offsets: &[usize], neighbours: &[usize]| Graph::new(offsets, neighbours).unwrap_err();
    assert_eq!(refused(&[], &[]), MatrixError::TooShort { needed: 1, given: 0 });
    assert_eq!(refused(&[1, 1], &[0]), MatrixError::BrokenGraph { node: 0 });
    assert_eq!(refused(&[0, 2, 1], &[1]), MatrixError::BrokenGraph { node: 1 });
    assert_eq!(
        refused(&[0, 1, 2], &[1]),
        MatrixError::WrongLength { needed: 2, given: 1 }
    );
    assert_eq!(refused(&[0, 1, 2], &[1, 2]), MatrixError::BrokenGraph { node: 1 });
}

#[test]
fn slices_of_another_length_are_refused() {
    let graph = Graph::new(&[0, 1, 2], &[1, 0]).unwrap();
    let wrong = |needed, given| MatrixError::WrongLength { needed, given };
    let order = |nodes: &mut [usize], positions: &mut [usize]| {
        reverse_cuthill_mckee(graph, nodes, positions).map(|order| order.nodes().len())
    };
    assert_eq!(order(&mut [0; 3], &mut [0; 2]), Err(wrong(2, 3)));
    assert_eq!(order(&mut [0; 2], &mut [0; 1]), Err(wrong(2, 1)));
    assert_eq!(Envelope::of_graph(graph, None, &mut [0; 2]).unwrap_err(), wrong(3, 2));

    let envelope = Envelope::new(&[0, 1, 3], None).unwrap();
    assert_eq!(envelope.add(&mut [0.0; 4], 0, 0, 1.0), Err(wrong(3, 4)));
    assert_eq!(envelope.factor(&mut [1.0; 2]), Err(wrong(3, 2)));
    let mut vector = [1.0; 3];
    let mut vector = VectorViewMut::new(&mut vector);
    assert_eq!(envelope.forward(&[1.0; 2], &mut vector), Err(wrong(3, 2)));
    assert_eq!(envelope.backward(&[1.0; 3], &mut vector), Err(wrong(2, 3)));
}

#[test]
fn broken_row_starts_are_refused() {
    let refused = |starts: &[usize]| Envelope::new(starts, None).unwrap_err();
    assert_eq!(refused(&[]), MatrixError::TooShort { needed: 1, given: 0 });
    assert_eq!(refused(&[1]), MatrixError::BrokenRowStarts { row: 0 });
    // the first row has its diagonal and nothing else
    assert_eq!(refused(&[0, 2]), MatrixError::BrokenRowStarts { row: 0 });
    assert_eq!(refused(&[0, 1, 1]), MatrixError::BrokenRowStarts { row: 1 });
    assert_eq!(refused(&[0, 1, 3, 2]), MatrixError::BrokenRowStarts { row: 2 });
}

#[test]
fn a_matrix_that_is_not_positive_definite_names_its_row() {
    let envelope = Envelope::new(&[0, 1, 3], None).unwrap();
    for (values, row) in [
        ([0.0, 0.0, 1.0], 0),
        ([-1.0, 0.0, 1.0], 0),
        ([f64::NAN, 0.0, 1.0], 0),
        ([f64::INFINITY, 0.0, 1.0], 0),
        // 1 - 2 * 2 and 4 - 2 * 2
        ([1.0, 2.0, 1.0], 1),
        ([1.0, 2.0, 4.0], 1),
        // a bad entry beside the diagonal ends in the pivot of its row
        ([1.0, f64::NAN, 1.0], 1),
        ([1.0, f64::NEG_INFINITY, f64::INFINITY], 1),
        // the square is beyond the largest number
        ([1.0, 1e200, 1.0], 1),
    ] {
        let mut factor = values;
        assert_eq!(
            envelope.factor(&mut factor),
            Err(MatrixError::UnusablePivot { row }),
            "{values:?}"
        );
    }
}

#[test]
fn a_solution_that_is_not_finite_names_its_row() {
    let envelope = Envelope::new(&[0, 1, 3], None).unwrap();
    let factor = [1.0, 1.0, 1e-200];
    let solve = |mut b: [f64; 2]| envelope.solve(&factor, &mut VectorViewMut::new(&mut b));
    assert_eq!(solve([f64::NAN, 0.0]), Err(MatrixError::SolutionNotFinite { row: 0 }));
    assert_eq!(solve([0.0, 1e200]), Err(MatrixError::SolutionNotFinite { row: 1 }));
    assert_eq!(solve([0.0, 0.0]), Ok(()));
}

#[test]
fn the_messages_say_what_is_wrong() {
    assert_eq!(
        MatrixError::OutsideEnvelope { row: 3, column: 1 }.to_string(),
        "row 3 and column 1 are outside the envelope"
    );
    assert_eq!(
        MatrixError::UnusablePivot { row: 5 }.to_string(),
        "the pivot of row 5 is not a positive finite number"
    );
}

/// A star whose hub is the first node: every row reaches back to it, so the envelope is the whole triangle.
///
/// With 24,000 rows it has 288,012,000 values, and a slice on a 32-bit computer holds 268,435,455. On other computers a
/// graph large enough does not fit into the memory.
#[cfg(target_pointer_width = "32")]
#[test]
fn an_envelope_beyond_any_slice_is_refused() {
    let nodes = 24_000;
    let tips = nodes - 1;
    let mut offsets = vec![0];
    offsets.extend(tips..=2 * tips);
    let mut neighbours: Vec<usize> = (1..nodes).collect();
    neighbours.resize(2 * tips, 0);
    let graph = Graph::new(&offsets, &neighbours).unwrap();
    let mut starts = vec![0; nodes + 1];
    assert_eq!(
        Envelope::of_graph(graph, None, &mut starts).unwrap_err(),
        MatrixError::TooLarge
    );
}
