//! Lists of the caller are reused, and an old answer in them leaves no trace.

use crate::sequence::Sequence;
use gw_spatial::{Budget, SpatialIndex};

#[test]
fn queries_stay_in_the_list_of_the_caller() {
    let mut sequence = Sequence::new(1);
    let mut index = SpatialIndex::<i32, 3>::new();
    let mut ids = Vec::with_capacity(2_000);
    let mut hits = Vec::with_capacity(2_000);
    let before = (ids.as_ptr(), hits.as_ptr());
    for _ in 0..20 {
        let items = sequence.items(2_000, 100, 10);
        index.rebuild(&items).unwrap();
        let fresh = SpatialIndex::build(&items).unwrap();
        let mut budget = Budget::new(u64::MAX);
        for _ in 0..10 {
            let target = sequence.aabb(100, 30);
            index.meeting_into(&target, &mut budget, &mut ids).unwrap();
            assert_eq!(Ok(&ids), fresh.meeting(&target, &mut budget).as_ref());
            index.within_into(&target, 20, &mut budget, &mut hits).unwrap();
            assert_eq!(Ok(&hits), fresh.within(&target, 20, &mut budget).as_ref());
            index
                .nearest_within_into(&target, 30, u64::MAX, &mut budget, &mut hits)
                .unwrap();
            assert_eq!(Ok(&hits), fresh.nearest(&target, 30, &mut budget).as_ref());
        }
        assert_eq!((ids.as_ptr(), hits.as_ptr()), before);
    }
}
