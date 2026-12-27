//! A vector in the memory of the caller.

use crate::error::MatrixError;

/// A vector of `f64` in the memory of the caller that can be written to.
///
/// Its numbers may be apart by a stride. The number at an index is at `index * stride` of the slice, and no routine
/// touches what lies between. A column of a matrix that is stored by rows is such a vector.
///
/// ```
/// use gw_matrix::VectorViewMut;
///
/// // the second column of a matrix with three rows and two columns
/// let mut matrix = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
/// let column = VectorViewMut::with_stride(&mut matrix[1..], 3, 2)?;
/// assert_eq!([column.get(0), column.get(1), column.get(2)], [Some(2.0), Some(4.0), Some(6.0)]);
/// # Ok::<(), gw_matrix::MatrixError>(())
/// ```
#[derive(Debug)]
pub struct VectorViewMut<'a> {
    data: &'a mut [f64],
    len: usize,
    stride: usize,
}

impl<'a> VectorViewMut<'a> {
    /// All numbers of the slice.
    pub const fn new(data: &'a mut [f64]) -> Self {
        let len = data.len();
        Self { data, len, stride: 1 }
    }

    /// A vector of `len` numbers that are `stride` apart.
    ///
    /// The slice needs `(len - 1) * stride + 1` numbers, or none for an empty vector, and may be longer. The stride is
    /// at least one.
    pub fn with_stride(data: &'a mut [f64], len: usize, stride: usize) -> Result<Self, MatrixError> {
        if stride == 0 {
            return Err(MatrixError::ZeroStride);
        }
        let needed = match len.checked_sub(1) {
            Some(gaps) => gaps
                .checked_mul(stride)
                .and_then(|last| last.checked_add(1))
                .ok_or(MatrixError::TooLarge)?,
            None => 0,
        };
        let given = data.len();
        if given < needed {
            return Err(MatrixError::TooShort { needed, given });
        }
        Ok(Self { data, len, stride })
    }

    /// How many numbers the vector has.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Whether the vector has no numbers.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The distance in the slice between two numbers that follow each other.
    pub const fn stride(&self) -> usize {
        self.stride
    }

    /// One number, or `None` beyond the end.
    pub fn get(&self, index: usize) -> Option<f64> {
        if index < self.len { Some(self.read(index)) } else { None }
    }

    /// One number. The caller has compared the index with the length.
    pub(crate) fn read(&self, index: usize) -> f64 {
        self.data[index * self.stride]
    }

    /// Replaces one number. The caller has compared the index with the length.
    pub(crate) fn write(&mut self, index: usize, value: f64) {
        self.data[index * self.stride] = value;
    }
}
