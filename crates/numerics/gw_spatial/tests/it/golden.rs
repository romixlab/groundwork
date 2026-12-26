//! The exact answers. They are the same on every target and in every build profile.
//!
//! Each digest is over a fixed sequence of queries. The visits are counted apart from the answers: a better placement
//! of the tree may change them, and nothing may change the answers.

use crate::sequence::{Digest, Sequence};
use gw_spatial::{Aabb, Budget, Coordinate, Hit, SpatialIndex};

#[test]
fn answers_in_the_plane() {
    let rect = |min, max| Aabb::new(min, max).unwrap();
    let index = SpatialIndex::build(&[
        (rect([0, 0], [10, 10]), 40),
        (rect([10, 10], [20, 20]), 30),
        (rect([-5, 13], [-1, 14]), 20),
        (rect([30, -2], [31, 50]), 10),
        (rect([0, 0], [10, 10]), 5),
    ])
    .unwrap();
    let mut budget = Budget::new(6);
    assert_eq!(
        index.meeting(&rect([10, 10], [10, 10]), &mut budget),
        Ok(vec![5, 30, 40])
    );
    assert_eq!(index.meeting(&rect([11, 0], [29, 9]), &mut budget), Ok(vec![]));
    assert_eq!(
        index.meeting(&rect([-9, -9], [99, 99]), &mut budget),
        Ok(vec![5, 10, 20, 30, 40])
    );

    let hit = |id, distance_squared| Hit { id, distance_squared };
    let point = Aabb::point([2, 14]).unwrap();
    assert_eq!(
        index.within(&point, 4, &mut budget),
        Ok(vec![hit(5, 16), hit(20, 9), hit(40, 16)])
    );
    assert_eq!(index.nearest(&point, 2, &mut budget), Ok(vec![hit(5, 16), hit(20, 9)]));
    assert_eq!(
        index.nearest(&point, 9, &mut budget),
        Ok(vec![hit(5, 16), hit(10, 784), hit(20, 9), hit(30, 64), hit(40, 16)])
    );
    assert_eq!(budget.visits_left(), 0);
}

#[test]
fn answers_in_space() {
    let far = 1 << 61;
    let index = SpatialIndex::build(&[
        (Aabb::new([-far; 3], [-far + 1; 3]).unwrap(), 'c'),
        (Aabb::new([1, 2, 3], [4, 5, 6]).unwrap(), 'b'),
        (Aabb::point([far, 0, 0]).unwrap(), 'a'),
    ])
    .unwrap();
    let mut budget = Budget::new(3);
    let zero = Aabb::point([0_i64; 3]).unwrap();
    let hit = |id, distance_squared| Hit { id, distance_squared };
    assert_eq!(index.within(&zero, 4, &mut budget), Ok(vec![hit('b', 14)]));
    assert_eq!(
        index.nearest(&zero, 3, &mut budget),
        Ok(vec![
            hit('a', 5_316_911_983_139_663_491_615_228_241_121_378_304),
            hit('b', 14),
            hit('c', 15_950_735_949_418_990_461_010_626_668_081_971_203),
        ])
    );
    let faces = Aabb::new([4, 5, 6], [far, far, far]).unwrap();
    assert_eq!(index.meeting(&faces, &mut budget), Ok(vec!['b']));
}

/// The digest of all queries over a fixed sequence, and how many visits they took.
fn digest<C: Coordinate + TryFrom<i128>, const D: usize>(seed: u64, spread: u64) -> (u64, u64) {
    let mut sequence = Sequence::new(seed);
    let items = sequence.items::<C, D>(10_000, spread, spread / 50);
    let index = SpatialIndex::build(&items).unwrap();
    let mut budget = Budget::new(u64::MAX);
    let mut digest = Digest::new();
    for _ in 0..500 {
        let target = sequence.aabb(spread, spread / 10);
        let distance = sequence.below(spread / 10);
        let count = sequence.below(40) as usize;
        digest.add_ids(&index.meeting(&target, &mut budget).unwrap());
        digest.add_hits(&index.within(&target, distance, &mut budget).unwrap());
        digest.add_hits(&index.nearest(&target, count, &mut budget).unwrap());
        digest.add_hits(&index.nearest_within(&target, count, distance, &mut budget).unwrap());
    }
    (digest.value(), u64::MAX - budget.visits_left())
}

#[test]
fn digest_in_the_plane() {
    let digests = [
        digest::<i32, 2>(1, 1_000),
        digest::<i32, 2>(2, 1 << 31),
        digest::<i64, 2>(3, 1 << 62),
    ];
    assert_eq!(
        digests,
        [
            (0x35df_5e13_2e25_5884, 19_126),
            (0x37bb_4f52_6828_aacd, 18_948),
            (0xedcb_039d_b4e7_1611, 18_775)
        ]
    );
}

#[test]
fn digest_in_space() {
    let digests = [
        digest::<i32, 3>(4, 300),
        digest::<i32, 3>(5, 1 << 31),
        digest::<i64, 3>(6, 1 << 62),
    ];
    assert_eq!(
        digests,
        [
            (0x014f_bb25_da61_d78d, 20_745),
            (0x7057_2430_6c4d_db01, 21_796),
            (0x3fe8_f413_4a58_0ad9, 20_403)
        ]
    );
}
