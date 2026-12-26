//! Lists that give no index, and the smallest and largest that do.

use gw_spatial::{Aabb, Budget, BuildError, Coordinate, Hit, ITEMS_MAX, SpatialIndex};

#[test]
fn an_empty_index_finds_nothing_for_free() {
    let index = SpatialIndex::<i64, 3>::build(&[]).unwrap();
    assert!(index.is_empty());
    assert_eq!((index.len(), index.node_count()), (0, 0));
    let all = Aabb::new([i64::COORDINATE_MIN; 3], [i64::COORDINATE_MAX; 3]).unwrap();
    let mut none = Budget::new(0);
    assert_eq!(index.meeting(&all, &mut none), Ok(vec![]));
    assert_eq!(index.within(&all, u64::MAX, &mut none), Ok(vec![]));
    assert_eq!(index.nearest(&all, usize::MAX, &mut none), Ok(vec![]));
}

#[test]
fn a_repeated_id_is_refused() {
    let at = |x| Aabb::point([x, 0]).unwrap();
    // 4 and 2 both repeat; the lowest id is named, at its first two places
    let items = [(at(0), 4), (at(1), 2), (at(2), 4), (at(3), 2), (at(4), 2)];
    let error = BuildError::DuplicateId { first: 1, repeat: 3 };
    assert_eq!(SpatialIndex::build(&items).unwrap_err(), error);
    assert_eq!(error.to_string(), "the items at 1 and 3 have the same id");
}

#[test]
fn a_refused_rebuild_keeps_the_old_items() {
    let at = |x| Aabb::point([x]).unwrap();
    let mut index = SpatialIndex::build(&[(at(5), 1)]).unwrap();
    assert!(index.rebuild(&[(at(6), 2), (at(7), 2), (at(8), 3)]).is_err());
    let hit = Hit {
        id: 1,
        distance_squared: 0,
    };
    assert_eq!(index.nearest(&at(5), 9, &mut Budget::new(1)), Ok(vec![hit]));
}

#[test]
fn too_many_items_are_refused() {
    // the same id throughout: the length is checked before anything else
    let items = vec![(Aabb::point([0]).unwrap(), ()); ITEMS_MAX + 1];
    let error = BuildError::TooManyItems { count: ITEMS_MAX + 1 };
    assert_eq!(SpatialIndex::build(&items).unwrap_err(), error);
    assert_eq!(
        error.to_string(),
        "16777217 items are more than the 16777216 an index may hold"
    );
}

#[test]
fn the_farthest_boxes_are_found() {
    let max = i64::COORDINATE_MAX;
    let index = SpatialIndex::build(&[(Aabb::point([max; 3]).unwrap(), 1)]).unwrap();
    let far = Aabb::point([-max; 3]).unwrap();
    let side = (1_u128 << 63) - 2;
    let hit = Hit {
        id: 1,
        distance_squared: 3 * side * side,
    };
    assert_eq!(index.nearest(&far, 1, &mut Budget::new(1)), Ok(vec![hit]));
    assert_eq!(index.within(&far, u64::MAX, &mut Budget::new(1)), Ok(vec![hit]));
    // one axis is as far as two i64 of this range can be, and exactly that is enough
    let near = Aabb::point([-max, max, max]).unwrap();
    assert_eq!(index.within(&near, side as u64, &mut Budget::new(1)).unwrap().len(), 1);
    assert_eq!(index.within(&near, side as u64 - 1, &mut Budget::new(1)), Ok(vec![]));
}
