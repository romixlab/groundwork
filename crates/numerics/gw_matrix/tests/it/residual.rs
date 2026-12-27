//! The error of badly conditioned systems, against a bound from the theory.
//!
//! With `u = 2^-53` and `n` rows, Higham (*Accuracy and Stability of Numerical Algorithms*, second edition, theorems 10.3
//! and 10.4) bounds the errors by the numbers of the factor, whatever the condition of the matrix is:
//!
//! - `|A - L * L^T| <= (n + 1) * u * |L| * |L^T|` for the factor, and
//! - `|b - A * x| <= (3 * n + 1) * u * |L| * |L^T| * |x|` for the solution, both up to terms in `u^2`.
//!
//! The tests compute the left sides in `f64` too, which adds at most `2 * (n + 2) * u` times the same products. The bounds
//! used are therefore `(4 * n + 8) * u` and `(6 * n + 8) * u`.

use crate::sequence::Sequence;
use crate::systems::{Edges, Matrix, Rows, solve};

const U: f64 = f64::EPSILON / 2.0;

/// Holds the factor and the solution of a system to the bounds, in both orders of the rows.
fn check(matrix: &Matrix, b: &[f64]) {
    for rows in [Rows::AsGiven, Rows::Ordered] {
        let solved = solve(matrix, rows, b);
        let (a, l) = (matrix.dense(&solved.nodes), solved.dense_factor());
        let count = b.len();
        let x: Vec<f64> = solved.nodes.iter().map(|&node| solved.solution[node]).collect();
        for i in 0..count {
            let mut residual = b[solved.nodes[i]];
            let mut size = 0.0;
            for j in 0..count {
                let mut difference = a[i][j];
                let mut products = 0.0;
                for k in 0..=i.min(j) {
                    difference -= l[i][k] * l[j][k];
                    products += (l[i][k] * l[j][k]).abs();
                }
                let bound = (4 * count + 8) as f64 * U * products;
                assert!(
                    difference.abs() <= bound,
                    "{rows:?}, entry {i}, {j}: {difference:e} is above {bound:e}"
                );
                residual -= a[i][j] * x[j];
                size += products * x[j].abs();
            }
            let bound = (6 * count + 8) as f64 * U * size;
            assert!(
                residual.abs() <= bound,
                "{rows:?}, row {i}: {residual:e} is above {bound:e}"
            );
        }
    }
}

/// Two to a power between -1022 and 1023.
fn power_of_two(exponent: i32) -> f64 {
    f64::from_bits(((1023 + exponent) as u64) << 52)
}

#[test]
fn chained_hilbert_blocks() {
    // The Hilbert matrix with 9 rows has the condition number 4.9e11. A small multiple of (1, -1) * (1, -1)^T joins each
    // block to the next one, which leaves the matrix positive definite.
    const BLOCK: usize = 9;
    const BLOCKS: usize = 6;
    let link = power_of_two(-20);
    let count = BLOCK * BLOCKS;
    let mut edges = Edges::new(count, &[]);
    let mut entries = Vec::new();
    let mut diagonal = Vec::new();
    for row in 0..count {
        let (block, inner) = (row / BLOCK, row % BLOCK);
        for column in 0..inner {
            edges.pairs.push((row, block * BLOCK + column));
            entries.push(1.0 / (inner + column + 1) as f64);
        }
        let mut number = 1.0 / (2 * inner + 1) as f64;
        if inner == 0 && block > 0 {
            edges.pairs.push((row, row - 1));
            entries.push(-link);
            number += link;
        }
        if inner == BLOCK - 1 && block < BLOCKS - 1 {
            number += link;
        }
        diagonal.push(number);
    }
    let matrix = Matrix {
        edges,
        entries,
        diagonal,
    };
    check(&matrix, &Sequence::new(4).numbers(count));
}

#[test]
fn graded_diagonals() {
    // rows and columns scaled by powers of two from 2^-60 to 2^60, so the diagonal spans 2^240
    let mut sequence = Sequence::new(5);
    for edges in [
        Edges::triangle_path(20),
        Edges::serpentine(5, 11),
        Edges::random(&mut sequence, 50, 120),
    ] {
        let mut matrix = Matrix::dominant(&mut sequence, edges);
        let scales: Vec<f64> = (0..matrix.edges.nodes)
            .map(|_| power_of_two(sequence.below(121) as i32 - 60))
            .collect();
        for (number, scale) in matrix.diagonal.iter_mut().zip(&scales) {
            *number *= scale * scale;
        }
        for (&(row, column), number) in matrix.edges.pairs.iter().zip(&mut matrix.entries) {
            *number *= scales[row] * scales[column];
        }
        let b = sequence.numbers(matrix.edges.nodes);
        check(&matrix, &b);
    }
}
