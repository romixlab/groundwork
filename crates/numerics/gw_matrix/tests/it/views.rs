//! Views of matrices and vectors in a slice.

use gw_matrix::{MatrixError, MatrixView, MatrixViewMut, VectorView, VectorViewMut};

/// Two rows of three columns, with a gap of two numbers between them.
const GAPPED: [f64; 8] = [1.0, 2.0, 3.0, -1.0, -1.0, 4.0, 5.0, 6.0];

fn numbers(vector: VectorView<'_>) -> Vec<f64> {
    (0..vector.len()).filter_map(|index| vector.get(index)).collect()
}

#[test]
fn a_stride_skips_the_gap() {
    let matrix = MatrixView::with_stride(&GAPPED, 2, 3, 5).unwrap();
    assert_eq!((matrix.rows(), matrix.columns(), matrix.stride()), (2, 3, 5));
    assert_eq!(matrix.row(1), Some([4.0, 5.0, 6.0].as_slice()));
    assert_eq!(matrix.row(2), None);
    assert_eq!(matrix.get(1, 0), Some(4.0));
    assert_eq!(matrix.get(0, 3), None);
    assert_eq!(matrix.get(2, 0), None);
    let column = matrix.column(2).unwrap();
    assert_eq!((column.stride(), numbers(column)), (5, vec![3.0, 6.0]));
    assert!(matrix.column(3).is_none());
}

#[test]
fn a_part_of_a_matrix_is_a_matrix() {
    let matrix = MatrixView::with_stride(&GAPPED, 2, 3, 5).unwrap();
    let part = matrix.part(0, 1, 2, 2).unwrap();
    assert_eq!(part.row(0), Some([2.0, 3.0].as_slice()));
    assert_eq!(part.row(1), Some([5.0, 6.0].as_slice()));
    for (row, column, rows, columns) in [(1, 0, 2, 1), (0, 2, 1, 2), (3, 0, 0, 0), (usize::MAX, 0, 2, 1)] {
        assert!(matrix.part(row, column, rows, columns).is_none());
    }
    let empty = matrix.part(2, 3, 0, 0).unwrap();
    assert_eq!((empty.rows(), empty.columns()), (0, 0));
}

#[test]
fn writing_leaves_the_gap_alone() {
    let mut data = GAPPED;
    let mut matrix = MatrixViewMut::with_stride(&mut data, 2, 3, 5).unwrap();
    assert_eq!((matrix.rows(), matrix.columns(), matrix.stride()), (2, 3, 5));
    matrix.row_mut(0).unwrap().fill(7.0);
    *matrix.get_mut(1, 1).unwrap() = 8.0;
    assert!(matrix.get_mut(1, 3).is_none());
    let mut column = matrix.column_mut(2).unwrap();
    assert_eq!((column.len(), column.stride()), (2, 5));
    *column.get_mut(1).unwrap() = 9.0;
    assert!(column.get_mut(2).is_none());
    assert_eq!(numbers(column.as_view()), [7.0, 9.0]);
    matrix.part_mut(1, 0, 1, 1).unwrap().row_mut(0).unwrap().fill(0.5);
    assert_eq!(matrix.as_view().row(1), Some([0.5, 8.0, 9.0].as_slice()));
    assert_eq!(data, [7.0, 7.0, 7.0, -1.0, -1.0, 0.5, 8.0, 9.0]);
}

#[test]
fn a_matrix_without_columns_needs_no_memory() {
    let matrix = MatrixView::with_stride(&[], 4, 0, 3).unwrap();
    assert_eq!(matrix.row(3), Some([].as_slice()));
    assert_eq!(matrix.row(4), None);
    assert!(matrix.column(0).is_none());
}

#[test]
fn a_short_slice_is_refused() {
    let short = MatrixError::TooShort { needed: 8, given: 7 };
    assert_eq!(MatrixView::with_stride(&GAPPED[1..], 2, 3, 5).unwrap_err(), short);
    assert_eq!(MatrixView::new(&GAPPED[1..], 2, 4).unwrap_err(), short);
    let mut data = GAPPED;
    assert_eq!(MatrixViewMut::new(&mut data[1..], 2, 4).unwrap_err(), short);
}

#[test]
fn vectors_have_a_stride_too() {
    let vector = VectorView::with_stride(&GAPPED, 3, 3).unwrap();
    assert_eq!(numbers(vector), [1.0, -1.0, 5.0]);
    assert_eq!(numbers(VectorView::new(&GAPPED)), GAPPED);
    assert!(VectorView::new(&[]).is_empty());
    let mut data = GAPPED;
    assert!(!VectorViewMut::new(&mut data).is_empty());
    assert_eq!(
        VectorViewMut::with_stride(&mut data, 4, 3).unwrap_err(),
        MatrixError::TooShort { needed: 10, given: 8 }
    );
    assert_eq!(
        VectorView::with_stride(&GAPPED, 2, 0).unwrap_err(),
        MatrixError::StrideTooShort { stride: 0, columns: 1 }
    );
}
