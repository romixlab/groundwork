//! The exact bits of the results. They are the same on every target and in every build profile.
//!
//! A test here that fails is never fixed by changing the expected bits of a released function.

use crate::golden_table::{RANDOM, SERPENTINE, TRIANGLE_PATH};
use crate::sequence::{Digest, Sequence};
use crate::systems::{Edges, Matrix, Rows, solve};

/// The digests of a list of systems, with their rows as given and ordered.
fn digests(systems: &[(Matrix, Vec<f64>)]) -> [u64; 2] {
    [Rows::AsGiven, Rows::Ordered].map(|rows| {
        let mut digest = Digest::new();
        for (matrix, b) in systems {
            let solved = solve(matrix, rows, b);
            digest.add_indices(&solved.nodes);
            digest.add_numbers(&solved.factor);
            digest.add_numbers(&solved.solution);
        }
        digest.value()
    })
}

/// A system with random numbers on the given edges.
fn system(sequence: &mut Sequence, edges: Edges) -> (Matrix, Vec<f64>) {
    let matrix = Matrix::dominant(sequence, edges);
    let b = sequence.numbers(matrix.edges.nodes);
    (matrix, b)
}

#[track_caller]
fn check(name: &str, digests: [u64; 2], expected: [u64; 2]) {
    assert_eq!(
        digests, expected,
        "{name}: the digests are [{:#018x}, {:#018x}]",
        digests[0], digests[1]
    );
}

#[test]
fn bits_worked_by_hand() {
    // [[4, 2, 0], [2, 5, 2], [0, 2, 5]] * (1, 1, 1) = (6, 9, 7), without any rounding
    let matrix = Matrix {
        edges: Edges::new(3, &[(0, 1), (1, 2)]),
        entries: vec![2.0, 2.0],
        diagonal: vec![4.0, 5.0, 5.0],
    };
    let solved = solve(&matrix, Rows::AsGiven, &[6.0, 9.0, 7.0]);
    assert_eq!(solved.factor, [2.0, 1.0, 2.0, 1.0, 2.0]);
    assert_eq!(solved.solution, [1.0, 1.0, 1.0]);
    // the square root of two, correctly rounded
    let matrix = Matrix {
        edges: Edges::new(1, &[]),
        entries: Vec::new(),
        diagonal: vec![2.0],
    };
    let solved = solve(&matrix, Rows::AsGiven, &[0.0]);
    assert_eq!(solved.factor[0].to_bits(), 0x3ff6_a09e_667f_3bcd);
}

#[test]
fn digest_of_a_serpentine() {
    let mut sequence = Sequence::new(11);
    let systems = [system(&mut sequence, Edges::serpentine(26, 36))];
    check("SERPENTINE", digests(&systems), SERPENTINE);
}

#[test]
fn digest_of_a_triangle_path() {
    let mut sequence = Sequence::new(12);
    let numbers = sequence.permutation(120);
    let edges = Edges::triangle_path(40).renumbered(&numbers);
    let systems = [system(&mut sequence, edges)];
    check("TRIANGLE_PATH", digests(&systems), TRIANGLE_PATH);
}

#[test]
fn digest_of_random_systems() {
    let mut sequence = Sequence::new(13);
    let mut systems = Vec::new();
    for _ in 0..200 {
        let nodes = 1 + sequence.below(80);
        let draws = sequence.below(3 * nodes);
        let edges = Edges::random(&mut sequence, nodes, draws);
        systems.push(system(&mut sequence, edges));
    }
    check("RANDOM", digests(&systems), RANDOM);
}
