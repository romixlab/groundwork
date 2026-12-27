//! The textbook factorisation of a full matrix, to compare with.

/// The lower Cholesky factor of a positive definite matrix.
pub(crate) fn factor(matrix: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let count = matrix.len();
    let mut factor = vec![vec![0.0; count]; count];
    for i in 0..count {
        for j in 0..=i {
            let mut value = matrix[i][j];
            for k in 0..j {
                value -= factor[i][k] * factor[j][k];
            }
            factor[i][j] = if i == j {
                gw_math::sqrt(value)
            } else {
                value / factor[j][j]
            };
        }
    }
    factor
}

/// The solution of a system from the factor of its matrix.
pub(crate) fn solve(factor: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let mut x = b.to_vec();
    for i in 0..x.len() {
        for j in 0..i {
            x[i] -= factor[i][j] * x[j];
        }
        x[i] /= factor[i][i];
    }
    for i in (0..x.len()).rev() {
        for j in (i + 1..x.len()).rev() {
            x[i] -= factor[j][i] * x[j];
        }
        x[i] /= factor[i][i];
    }
    x
}
