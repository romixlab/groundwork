//! The work budget: what a visit is, and what happens when none is left.

use crate::sequence::Sequence;
use gw_spatial::{Aabb, Budget, BudgetSpent, Hit, SpatialIndex};

fn grid() -> SpatialIndex<i32, 2> {
    // 1024 points: 64 leaves, 4 nodes above them, and the root
    let items: Vec<_> = (0..1_024)
        .map(|n| (Aabb::point([n % 32, n / 32]).unwrap(), n as u32))
        .collect();
    SpatialIndex::build(&items).unwrap()
}

#[test]
fn a_query_pays_for_the_nodes_it_enters() {
    let index = grid();
    assert_eq!(index.node_count(), 64 + 4 + 1);
    let mut budget = Budget::new(100);
    let all = Aabb::new([0, 0], [31, 31]).unwrap();
    assert_eq!(index.meeting(&all, &mut budget).unwrap().len(), 1_024);
    assert_eq!(budget.visits_left(), 100 - 69);
    // one path from the root to a leaf
    let corner = Aabb::point([0, 0]).unwrap();
    assert_eq!(index.meeting(&corner, &mut budget), Ok(vec![0]));
    assert_eq!(budget.visits_left(), 100 - 69 - 3);
    // outside the box of the root
    let outside = Aabb::point([-1, 0]).unwrap();
    assert_eq!(index.meeting(&outside, &mut budget), Ok(vec![]));
    assert_eq!(index.nearest(&corner, 0, &mut budget), Ok(vec![]));
    assert_eq!(budget.visits_left(), 100 - 69 - 3);
}

#[test]
fn one_visit_too_few_is_an_error() {
    let index = grid();
    let mut sequence = Sequence::new(1);
    let mut ids = vec![7];
    let mut hits = vec![Hit {
        id: 7,
        distance_squared: 7,
    }];
    for _ in 0..50 {
        let target = sequence.aabb::<i32, 2>(20, 10);
        let needed = |query: &mut dyn FnMut(&mut Budget) -> Result<(), BudgetSpent>| {
            let mut budget = Budget::new(u64::MAX);
            query(&mut budget).unwrap();
            let visits = u64::MAX - budget.visits_left();
            let mut exact = Budget::new(visits);
            assert_eq!(query(&mut exact), Ok(()));
            assert_eq!(exact.visits_left(), 0);
            if visits > 0 {
                let mut short = Budget::new(visits - 1);
                assert_eq!(query(&mut short), Err(BudgetSpent));
                assert_eq!(short.visits_left(), 0);
            }
            visits > 0
        };
        if needed(&mut |budget| index.meeting_into(&target, budget, &mut ids)) {
            assert_eq!(ids, [], "no partial answer");
        }
        if needed(&mut |budget| index.within_into(&target, 3, budget, &mut hits)) {
            assert_eq!(hits, [], "no partial answer");
        }
        assert!(needed(&mut |budget| {
            index.nearest_within_into(&target, 5, u64::MAX, budget, &mut hits)
        }));
        assert_eq!(hits, [], "no partial answer");
    }
    assert_eq!(BudgetSpent.to_string(), "the budget of node visits is spent");
}

#[test]
fn the_nearest_items_take_few_visits() {
    let index = grid();
    let mut budget = Budget::new(12);
    let near = Aabb::point([13, 18]).unwrap();
    assert_eq!(index.nearest(&near, 1, &mut budget).unwrap()[0].id, 18 * 32 + 13);
}
