//! The expected digests of `golden.rs`, each over the bits of an order, a factor, and a solution.
//!
//! A digest of zero has not been filled in yet, and its test fails with the value to write here. It is filled in once,
//! from a run on one computer. Every other computer has to give the same number.

/// The serpentine of 936 points, with its rows as given and ordered.
pub(crate) const SERPENTINE: [u64; 2] = [0, 0];

/// The path of 40 triangles with mixed numbers, with its rows as given and ordered.
pub(crate) const TRIANGLE_PATH: [u64; 2] = [0, 0];

/// The 200 random systems, with their rows as given and ordered.
pub(crate) const RANDOM: [u64; 2] = [0, 0];
