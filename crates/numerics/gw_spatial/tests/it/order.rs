//! The order of the answers: by id, whatever the order of the list, also where boxes and distances are equal.

use crate::sequence::Sequence;
use gw_spatial::{Aabb, Budget, Hit, SpatialIndex};

fn ids(hits: &[Hit<u32>]) -> Vec<u32> {
    hits.iter().map(|hit| hit.id).collect()
}

#[test]
fn the_order_of_the_list_has_no_effect() {
    let mut sequence = Sequence::new(1);
    // many equal boxes and centres
    let mut items = sequence.items::<i32, 3>(3_000, 6, 3);
    let answers = |items: &[(Aabb<i32, 3>, u32)]| {
        let index = SpatialIndex::build(items).unwrap();
        let mut budget = Budget::new(u64::MAX);
        let mut sequence = Sequence::new(2);
        let answers: Vec<_> = (0..50)
            .map(|_| {
                let target = sequence.aabb(8, 2);
                (
                    index.meeting(&target, &mut budget).unwrap(),
                    index.within(&target, 2, &mut budget).unwrap(),
                    index.nearest(&target, 40, &mut budget).unwrap(),
                )
            })
            .collect();
        // the work is the same too
        (answers, budget)
    };
    let expected = answers(&items);
    for _ in 0..5 {
        sequence.shuffle(&mut items);
        assert_eq!(answers(&items), expected);
    }
}

#[test]
fn equal_boxes_are_listed_and_chosen_by_id() {
    let bounds = Aabb::new([0, 0, 0], [2, 2, 2]).unwrap();
    // several levels of nodes in which every box is the same
    let items: Vec<_> = (0..1_000_u32).rev().map(|id| (bounds, id)).collect();
    let index = SpatialIndex::build(&items).unwrap();
    let point = Aabb::point([5, 1, 1]).unwrap();
    let mut budget = Budget::new(u64::MAX);
    assert!(index.meeting(&bounds, &mut budget).unwrap().into_iter().eq(0..1_000));
    assert!(
        ids(&index.within(&point, 3, &mut budget).unwrap())
            .into_iter()
            .eq(0..1_000)
    );
    for count in [1, 15, 16, 17, 256, 999, 1_000] {
        let nearest = ids(&index.nearest(&point, count, &mut budget).unwrap());
        assert!(nearest.into_iter().eq(0..count as u32), "{count}");
    }
}

#[test]
fn the_last_place_goes_to_the_lowest_id() {
    // 200 points at distance 5 from zero on four sides, their ids mixed, and one nearer point with the highest id
    let sides = [[5, 0], [0, 5], [-5, 0], [0, -5]];
    let mut items: Vec<_> = (0..200_u32)
        .map(|id| (Aabb::point(sides[(id * 7 % 4) as usize]).unwrap(), id))
        .collect();
    items.push((Aabb::point([1, 1]).unwrap(), 900));
    let index = SpatialIndex::build(&items).unwrap();
    let zero = Aabb::point([0, 0]).unwrap();
    let mut budget = Budget::new(u64::MAX);
    assert_eq!(ids(&index.nearest(&zero, 1, &mut budget).unwrap()), [900]);
    assert_eq!(ids(&index.nearest(&zero, 4, &mut budget).unwrap()), [0, 1, 2, 900]);
    assert_eq!(
        ids(&index.nearest_within(&zero, 3, 5, &mut budget).unwrap()),
        [0, 1, 900]
    );
    assert_eq!(ids(&index.nearest_within(&zero, 3, 4, &mut budget).unwrap()), [900]);
}

#[test]
fn sorted_hits_start_with_the_nearest() {
    let at = |x| Aabb::point([x]).unwrap();
    let index = SpatialIndex::build(&[(at(9), 1), (at(2), 2), (at(-2), 3)]).unwrap();
    let mut hits = index.nearest(&at(0), 3, &mut Budget::new(1)).unwrap();
    assert_eq!(ids(&hits), [1, 2, 3]);
    hits.sort_unstable();
    assert_eq!(ids(&hits), [2, 3, 1]);
}
