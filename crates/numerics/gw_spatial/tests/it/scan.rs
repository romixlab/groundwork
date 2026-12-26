//! Every query against a plain scan over all items, on many small random sets.

use crate::sequence::Sequence;
use gw_spatial::{Aabb, Budget, Coordinate, Hit, SpatialIndex};

/// The distance worked out without the crate, in wider numbers.
fn distance_squared<C: Coordinate + Into<i128>, const D: usize>(a: &Aabb<C, D>, b: &Aabb<C, D>) -> u128 {
    (0..D)
        .map(|axis| {
            let below: i128 = b.min()[axis].into() - a.max()[axis].into();
            let above: i128 = a.min()[axis].into() - b.max()[axis].into();
            below.max(above).max(0).unsigned_abs().pow(2)
        })
        .sum()
}

/// The scan: hits at most `limit` away by id, cut to the best `count`.
fn scan<C: Coordinate + Into<i128>, const D: usize>(
    items: &[(Aabb<C, D>, u32)],
    target: &Aabb<C, D>,
    limit: u128,
    count: usize,
) -> Vec<Hit<u32>> {
    let mut hits: Vec<_> = items
        .iter()
        .map(|(bounds, id)| Hit {
            id: *id,
            distance_squared: distance_squared(bounds, target),
        })
        .filter(|hit| hit.distance_squared <= limit)
        .collect();
    hits.sort_by_key(|hit| (hit.distance_squared, hit.id));
    hits.truncate(count);
    hits.sort_by_key(|hit| hit.id);
    hits
}

/// Compares all queries on `rounds` sets with coordinates within `spread` of zero.
fn compare<C: Coordinate + Into<i128> + TryFrom<i128>, const D: usize>(seed: u64, rounds: u32, spread: u64) {
    let mut sequence = Sequence::new(seed);
    let mut index = SpatialIndex::new();
    for round in 0..rounds {
        // from empty to four levels of nodes, more often small
        let count = match round % 128 {
            0 => 5_000,
            8 | 40 | 72 | 104 => sequence.below(600) as u32,
            _ => sequence.below(40) as u32,
        };
        let side = sequence.below(spread / 2 + 1);
        let items = sequence.items::<C, D>(count, spread, side);
        index.rebuild(&items).unwrap();
        assert_eq!(index.len(), items.len());
        for _ in 0..8 {
            let side = sequence.below(spread + 1);
            let target = sequence.aabb(spread, side);
            let distance = sequence.below(spread + 1);
            let limit = u128::from(distance).pow(2);
            let wanted = sequence.below(20) as usize;
            // enough for any one query
            let budget = || Budget::new(index.node_count());

            let touching: Vec<_> = scan(&items, &target, 0, usize::MAX).iter().map(|hit| hit.id).collect();
            assert_eq!(index.meeting(&target, &mut budget()), Ok(touching), "round {round}");
            assert_eq!(
                index.within(&target, distance, &mut budget()),
                Ok(scan(&items, &target, limit, usize::MAX)),
                "round {round}"
            );
            assert_eq!(
                index.nearest(&target, wanted, &mut budget()),
                Ok(scan(&items, &target, u128::MAX, wanted)),
                "round {round}"
            );
            assert_eq!(
                index.nearest_within(&target, wanted, distance, &mut budget()),
                Ok(scan(&items, &target, limit, wanted)),
                "round {round}"
            );
        }
    }
}

/// Coordinates so small that boxes touch and coincide and distances are equal all the time.
#[test]
fn crowded() {
    compare::<i32, 1>(1, 200, 12);
    compare::<i32, 2>(2, 400, 5);
    compare::<i64, 2>(3, 400, 9);
    compare::<i32, 3>(4, 400, 3);
    compare::<i64, 3>(5, 400, 4);
}

#[test]
fn spread_out() {
    compare::<i32, 2>(6, 300, 100_000);
    compare::<i64, 2>(7, 300, 1 << 40);
    compare::<i32, 3>(8, 300, 10_000);
    compare::<i64, 3>(9, 300, 1 << 40);
}

/// Many boxes are cut at the limits of the type, where a sum in the same type would overflow.
#[test]
fn whole_range() {
    compare::<i32, 2>(10, 300, 1 << 31);
    compare::<i64, 2>(11, 300, 1 << 62);
    compare::<i32, 3>(12, 300, 1 << 31);
    compare::<i64, 3>(13, 300, 1 << 62);
}
