//! Views of matrices and vectors over the memory of the caller.

use crate::error::{MatrixError, NUMBERS_MAX};
use core::ops::Range;

/// The length of the slice that a matrix needs.
///
/// The last row needs no memory after its last column, and a matrix without rows or columns needs none at all. The
/// function is `const`, so it can size an array.
///
/// ```
/// const LEN: usize = match gw_matrix::matrix_len(3, 4, 6) {
///     Ok(len) => len,
///     Err(_) => 0,
/// };
/// assert_eq!(LEN, 2 * 6 + 4);
/// ```
pub const fn matrix_len(rows: usize, columns: usize, stride: usize) -> Result<usize, MatrixError> {
    if stride < columns {
        return Err(MatrixError::StrideTooShort { stride, columns });
    }
    if rows == 0 || columns == 0 {
        return Ok(0);
    }
    let Some(above) = (rows - 1).checked_mul(stride) else {
        return Err(MatrixError::TooLarge);
    };
    let Some(len) = above.checked_add(columns) else {
        return Err(MatrixError::TooLarge);
    };
    if len > NUMBERS_MAX {
        return Err(MatrixError::TooLarge);
    }
    Ok(len)
}

/// Where the numbers of a matrix are in its slice.
#[derive(Clone, Copy, Debug)]
struct Layout {
    rows: usize,
    columns: usize,
    stride: usize,
}

impl Layout {
    /// The layout, if a slice of the given length can hold it.
    fn checked(rows: usize, columns: usize, stride: usize, given: usize) -> Result<Self, MatrixError> {
        let needed = matrix_len(rows, columns, stride)?;
        if given < needed {
            return Err(MatrixError::TooShort { needed, given });
        }
        Ok(Self { rows, columns, stride })
    }

    /// The place of one number.
    fn place(self, row: usize, column: usize) -> Option<usize> {
        if row < self.rows && column < self.columns {
            Some(row * self.stride + column)
        } else {
            None
        }
    }

    /// A rectangle of the matrix: its range in the slice and its layout there.
    fn part(self, row: usize, column: usize, rows: usize, columns: usize) -> Option<(Range<usize>, Self)> {
        if row.checked_add(rows)? > self.rows || column.checked_add(columns)? > self.columns {
            return None;
        }
        let layout = Self {
            rows,
            columns,
            stride: self.stride,
        };
        if rows == 0 || columns == 0 {
            return Some((0..0, layout));
        }
        let start = row * self.stride + column;
        let len = (rows - 1) * self.stride + columns;
        Some((start..start + len, layout))
    }
}

/// A matrix of `f64` in the memory of the caller, stored by rows.
///
/// The number in a row and a column is at `row * stride + column` of the slice. A stride longer than a row leaves a gap
/// that no routine reads or writes, so a part of a matrix is a matrix too.
#[derive(Clone, Copy, Debug)]
pub struct MatrixView<'a> {
    data: &'a [f64],
    layout: Layout,
}

impl<'a> MatrixView<'a> {
    /// A matrix whose rows follow each other without a gap.
    pub fn new(data: &'a [f64], rows: usize, columns: usize) -> Result<Self, MatrixError> {
        Self::with_stride(data, rows, columns, columns)
    }

    /// A matrix whose rows start `stride` numbers apart.
    ///
    /// The slice may be longer than [`matrix_len`].
    pub fn with_stride(data: &'a [f64], rows: usize, columns: usize, stride: usize) -> Result<Self, MatrixError> {
        let layout = Layout::checked(rows, columns, stride, data.len())?;
        Ok(Self { data, layout })
    }

    /// The number of rows.
    pub const fn rows(self) -> usize {
        self.layout.rows
    }

    /// The number of columns.
    pub const fn columns(self) -> usize {
        self.layout.columns
    }

    /// The distance in the slice between the starts of two rows.
    pub const fn stride(self) -> usize {
        self.layout.stride
    }

    /// The number in a row and a column, or `None` outside the matrix.
    pub fn get(self, row: usize, column: usize) -> Option<f64> {
        let place = self.layout.place(row, column)?;
        self.data.get(place).copied()
    }

    /// The numbers of a row, or `None` outside the matrix.
    pub fn row(self, row: usize) -> Option<&'a [f64]> {
        let (range, _) = self.layout.part(row, 0, 1, self.layout.columns)?;
        self.data.get(range)
    }

    /// A column as a vector, or `None` outside the matrix.
    pub fn column(self, column: usize) -> Option<VectorView<'a>> {
        self.part(0, column, self.layout.rows, 1).map(VectorView)
    }

    /// The part of so many rows and columns that starts at a row and a column.
    ///
    /// The result is `None` when the part is not inside the matrix.
    pub fn part(self, row: usize, column: usize, rows: usize, columns: usize) -> Option<Self> {
        let (range, layout) = self.layout.part(row, column, rows, columns)?;
        let data = self.data.get(range)?;
        Some(Self { data, layout })
    }
}

/// A matrix of `f64` in the memory of the caller that can be written to.
///
/// It is laid out as a [`MatrixView`].
#[derive(Debug)]
pub struct MatrixViewMut<'a> {
    data: &'a mut [f64],
    layout: Layout,
}

impl<'a> MatrixViewMut<'a> {
    /// A matrix whose rows follow each other without a gap.
    pub fn new(data: &'a mut [f64], rows: usize, columns: usize) -> Result<Self, MatrixError> {
        Self::with_stride(data, rows, columns, columns)
    }

    /// A matrix whose rows start `stride` numbers apart.
    ///
    /// The slice may be longer than [`matrix_len`].
    pub fn with_stride(data: &'a mut [f64], rows: usize, columns: usize, stride: usize) -> Result<Self, MatrixError> {
        let layout = Layout::checked(rows, columns, stride, data.len())?;
        Ok(Self { data, layout })
    }

    /// The number of rows.
    pub const fn rows(&self) -> usize {
        self.layout.rows
    }

    /// The number of columns.
    pub const fn columns(&self) -> usize {
        self.layout.columns
    }

    /// The distance in the slice between the starts of two rows.
    pub const fn stride(&self) -> usize {
        self.layout.stride
    }

    /// The same matrix for reading.
    pub fn as_view(&self) -> MatrixView<'_> {
        MatrixView {
            data: self.data,
            layout: self.layout,
        }
    }

    /// The number in a row and a column, or `None` outside the matrix.
    pub fn get_mut(&mut self, row: usize, column: usize) -> Option<&mut f64> {
        let place = self.layout.place(row, column)?;
        self.data.get_mut(place)
    }

    /// The numbers of a row, or `None` outside the matrix.
    pub fn row_mut(&mut self, row: usize) -> Option<&mut [f64]> {
        let (range, _) = self.layout.part(row, 0, 1, self.layout.columns)?;
        self.data.get_mut(range)
    }

    /// A column as a vector, or `None` outside the matrix.
    pub fn column_mut(&mut self, column: usize) -> Option<VectorViewMut<'_>> {
        let rows = self.layout.rows;
        self.part_mut(0, column, rows, 1).map(VectorViewMut)
    }

    /// The part of so many rows and columns that starts at a row and a column.
    ///
    /// The result is `None` when the part is not inside the matrix.
    pub fn part_mut(&mut self, row: usize, column: usize, rows: usize, columns: usize) -> Option<MatrixViewMut<'_>> {
        let (range, layout) = self.layout.part(row, column, rows, columns)?;
        let data = self.data.get_mut(range)?;
        Some(MatrixViewMut { data, layout })
    }
}

/// A vector of `f64` in the memory of the caller.
///
/// Its numbers may be apart by a stride, so the column of a [`MatrixView`] is a vector.
#[derive(Clone, Copy, Debug)]
pub struct VectorView<'a>(MatrixView<'a>);

impl<'a> VectorView<'a> {
    /// All numbers of the slice.
    pub const fn new(data: &'a [f64]) -> Self {
        let layout = Layout {
            rows: data.len(),
            columns: 1,
            stride: 1,
        };
        Self(MatrixView { data, layout })
    }

    /// A vector whose numbers are `stride` apart.
    ///
    /// The slice needs the length that [`matrix_len`] gives for one column.
    pub fn with_stride(data: &'a [f64], len: usize, stride: usize) -> Result<Self, MatrixError> {
        MatrixView::with_stride(data, len, 1, stride).map(Self)
    }

    /// How many numbers the vector has.
    pub const fn len(self) -> usize {
        self.0.rows()
    }

    /// Whether the vector has no numbers.
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// The distance in the slice between two numbers that follow each other.
    pub const fn stride(self) -> usize {
        self.0.stride()
    }

    /// One number, or `None` beyond the end.
    pub fn get(self, index: usize) -> Option<f64> {
        self.0.get(index, 0)
    }
}

/// A vector of `f64` in the memory of the caller that can be written to.
///
/// It is laid out as a [`VectorView`].
#[derive(Debug)]
pub struct VectorViewMut<'a>(MatrixViewMut<'a>);

impl<'a> VectorViewMut<'a> {
    /// All numbers of the slice.
    pub const fn new(data: &'a mut [f64]) -> Self {
        let layout = Layout {
            rows: data.len(),
            columns: 1,
            stride: 1,
        };
        Self(MatrixViewMut { data, layout })
    }

    /// A vector whose numbers are `stride` apart.
    ///
    /// The slice needs the length that [`matrix_len`] gives for one column.
    pub fn with_stride(data: &'a mut [f64], len: usize, stride: usize) -> Result<Self, MatrixError> {
        MatrixViewMut::with_stride(data, len, 1, stride).map(Self)
    }

    /// How many numbers the vector has.
    pub const fn len(&self) -> usize {
        self.0.rows()
    }

    /// Whether the vector has no numbers.
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The distance in the slice between two numbers that follow each other.
    pub const fn stride(&self) -> usize {
        self.0.stride()
    }

    /// The same vector for reading.
    pub fn as_view(&self) -> VectorView<'_> {
        VectorView(self.0.as_view())
    }

    /// One number, or `None` beyond the end.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut f64> {
        self.0.get_mut(index, 0)
    }

    /// One number. The caller has compared the index with the length.
    pub(crate) fn read(&self, index: usize) -> f64 {
        self.0.data[index * self.0.layout.stride]
    }

    /// Replaces one number. The caller has compared the index with the length.
    pub(crate) fn write(&mut self, index: usize, value: f64) {
        self.0.data[index * self.0.layout.stride] = value;
    }
}
