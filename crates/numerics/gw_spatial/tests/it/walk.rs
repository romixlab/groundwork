//! The walk with visitors from outside.

use crate::sequence::Sequence;
use gw_spatial::{Aabb, Budget, BudgetSpent, SpatialIndex, Visitor};

/// A ray from a point along the first axis that looks for what it hits first.
struct Ray {
    from: [i64; 3],
    first: Option<(i64, u32)>,
    items: u32,
}

impl Ray {
    fn new(from: [i64; 3]) -> Self {
        Self {
            from,
            first: None,
            items: 0,
        }
    }

    /// Where the ray comes into a box.
    fn hit(&self, bounds: &Aabb<i64, 3>) -> Option<i64> {
        let (min, max) = (bounds.min(), bounds.max());
        let beside = (1..3).any(|axis| self.from[axis] < min[axis] || self.from[axis] > max[axis]);
        (!beside && self.from[0] <= max[0]).then(|| min[0].max(self.from[0]))
    }
}

impl Visitor<i64, 3, u32> for Ray {
    fn enter(&mut self, bounds: &Aabb<i64, 3>) -> bool {
        self.hit(bounds)
            .is_some_and(|at| self.first.is_none_or(|(first, _)| at <= first))
    }

    fn item(&mut self, bounds: &Aabb<i64, 3>, id: u32) {
        self.items += 1;
        if let Some(at) = self.hit(bounds) {
            self.first = Some(self.first.map_or((at, id), |first| first.min((at, id))));
        }
    }
}

/// Goes everywhere and counts.
struct All {
    nodes: u64,
    ids: Vec<u32>,
}

impl<const D: usize> Visitor<i64, D, u32> for All {
    fn enter(&mut self, _: &Aabb<i64, D>) -> bool {
        self.nodes += 1;
        true
    }

    fn item(&mut self, _: &Aabb<i64, D>, id: u32) {
        self.ids.push(id);
    }
}

#[test]
fn a_ray_finds_its_first_hit() {
    let mut sequence = Sequence::new(1);
    let items = sequence.items::<i64, 3>(2_000, 100, 20);
    let index = SpatialIndex::build(&items).unwrap();
    let mut hits = 0;
    for _ in 0..200 {
        let from = sequence.aabb(100, 0).min();
        let mut ray = Ray::new(from);
        index.walk(&mut Budget::new(index.node_count()), &mut ray).unwrap();
        let mut plain = Ray::new(from);
        for (bounds, id) in &items {
            plain.item(bounds, *id);
        }
        assert_eq!(ray.first, plain.first, "from {from:?}");
        assert!(ray.items < plain.items / 2, "the walk leaves most items out");
        hits += u32::from(ray.first.is_some());
    }
    assert!(hits > 100, "{hits} rays hit something");
}

#[test]
fn a_walk_everywhere_meets_each_item_once() {
    let mut sequence = Sequence::new(2);
    for count in [0, 1, 16, 17, 256, 257, 4_097] {
        let items = sequence.items::<i64, 2>(count, 1_000, 10);
        let index = SpatialIndex::build(&items).unwrap();
        let mut all = All {
            nodes: 0,
            ids: Vec::new(),
        };
        let mut budget = Budget::new(index.node_count());
        index.walk(&mut budget, &mut all).unwrap();
        assert_eq!((all.nodes, budget.visits_left()), (index.node_count(), 0));
        let mut expected: Vec<_> = items.iter().map(|item| item.1).collect();
        expected.sort_unstable();
        all.ids.sort_unstable();
        assert_eq!(all.ids, expected);
    }
}

#[test]
fn a_walk_stops_when_the_budget_is_spent() {
    let items = Sequence::new(3).items::<i64, 3>(500, 1_000, 10);
    let index = SpatialIndex::build(&items).unwrap();
    let mut all = All {
        nodes: 0,
        ids: Vec::new(),
    };
    let mut budget = Budget::new(5);
    assert_eq!(index.walk(&mut budget, &mut all), Err(BudgetSpent));
    assert_eq!(budget.visits_left(), 0);
    assert!(all.ids.len() <= 5 * 16);
}
