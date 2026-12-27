//! Vectors with a stride.

use gw_matrix::{MatrixError, VectorViewMut};

const NUMBERS: [f64; 8] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];

fn numbers(vector: &VectorViewMut<'_>) -> Vec<f64> {
    (0..vector.len()).filter_map(|index| vector.get(index)).collect()
}

#[test]
fn a_stride_skips_what_lies_between() {
    let mut data = NUMBERS;
    let vector = VectorViewMut::with_stride(&mut data, 3, 3).unwrap();
    assert_eq!((vector.len(), vector.stride()), (3, 3));
    assert_eq!(numbers(&vector), [1.0, 4.0, 7.0]);
    assert_eq!(vector.get(3), None);
}

#[test]
fn a_slice_is_a_vector() {
    let mut data = NUMBERS;
    let vector = VectorViewMut::new(&mut data);
    assert_eq!((vector.len(), vector.stride()), (8, 1));
    assert_eq!(numbers(&vector), NUMBERS);
    assert!(!vector.is_empty());
    assert!(VectorViewMut::new(&mut []).is_empty());
}

#[test]
fn length_and_stride_are_checked() {
    let built = |len, stride| {
        let mut data = NUMBERS;
        VectorViewMut::with_stride(&mut data, len, stride).map(|vector| vector.len())
    };
    assert_eq!(built(0, 5), Ok(0));
    assert_eq!(built(8, 1), Ok(8));
    assert_eq!(built(2, 7), Ok(2));
    assert_eq!(built(2, 8), Err(MatrixError::TooShort { needed: 9, given: 8 }));
    assert_eq!(built(2, 0), Err(MatrixError::ZeroStride));
    assert_eq!(built(3, usize::MAX), Err(MatrixError::TooLarge));
    assert_eq!(built(2, usize::MAX), Err(MatrixError::TooLarge));
}
