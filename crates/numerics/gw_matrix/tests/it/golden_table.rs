//! The expected digests of `golden.rs`, each over the bits of an order, a factor, and a solution.
//!
//! They come from one run on aarch64. Every other computer has to give the same numbers.

/// The serpentine of 936 points, with its rows as given and ordered.
pub(crate) const SERPENTINE: [u64; 2] = [0x9928_a09a_56fe_d520, 0x05a2_2093_425a_c3ae];

/// The path of 40 triangles with mixed numbers, with its rows as given and ordered.
pub(crate) const TRIANGLE_PATH: [u64; 2] = [0x5e22_a50b_bf3f_04b6, 0xf144_6bdd_a0e0_be2d];

/// The 200 random systems, with their rows as given and ordered.
pub(crate) const RANDOM: [u64; 2] = [0xdfd3_7d6f_96b0_575b, 0x5644_a16b_b5e2_896d];
