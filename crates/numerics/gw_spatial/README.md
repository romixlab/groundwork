# gw_spatial

A static index over boxes with whole-number coordinates. It finds the boxes that meet a box, those within a distance of it, and the nearest ones.

The index is built in one go from a list of boxes with ids. It takes no single item in or out, but it can be built again in the same memory. The same list gives the same answers on every computer, in whatever order it is written.

```rust
use gw_spatial::{Aabb, Budget, Hit, SpatialIndex};

let index = SpatialIndex::build(&[
    (Aabb::new([0, 0], [10, 10])?, 7_u32),
    (Aabb::new([20, 0], [30, 10])?, 3),
    (Aabb::new([100, 100], [110, 110])?, 5),
])?;

// every query pays for the nodes of the tree it visits
let mut budget = Budget::new(1_000);

let window = Aabb::new([5, 5], [25, 6])?;
assert_eq!(index.meeting(&window, &mut budget)?, [3, 7]);

let point = Aabb::point([13, 14])?;
assert_eq!(index.within(&point, 5, &mut budget)?, [Hit { id: 7, distance_squared: 25 }]);
assert_eq!(index.nearest(&point, 1, &mut budget)?, [Hit { id: 7, distance_squared: 25 }]);
# Ok::<(), Box<dyn core::error::Error>>(())
```

## What the crate contains

| Item | What it is |
|---|---|
| `Aabb<C, D>` | A box along the axes, with `i32` or `i64` coordinates and one to three axes |
| `SpatialIndex<C, D, I>` | The index over boxes with ids of any type `I` that has an order |
| `Budget` | How many nodes of the tree the queries may still visit |
| `Hit<I>` | An id with the exact squared distance of its box |
| `Visitor` | Decides where a walk through the tree goes, for rays, zones, and other questions |

| Query | Which items it finds |
|---|---|
| `meeting` | Those whose box shares at least one point with a box |
| `within` | Those whose box is at most a distance away |
| `nearest` | The given number of nearest ones; at equal distance the lower id wins |
| `nearest_within` | The nearest ones among those at most a distance away |

Each of these lists its items by ascending id, also `nearest`. A box may be a single point, so each query takes a point too.

`walk` leads a `Visitor` through the tree under the same budget. It hands over the items in the order of the tree, not of the ids.

## Build and ask in every step

`rebuild` replaces all items in the memory of the old tree. `meeting_into`, `within_into`, and `nearest_within_into` write into a list of the caller. When the lists are large enough, such a step allocates nothing.

## Limits

| Constant | Value | What it limits |
|---|---|---|
| `ITEMS_MAX` | 16,777,216 | Items in one index |
| `i32::COORDINATE_MIN`, `i32::COORDINATE_MAX` | All of `i32` | Coordinates of a box |
| `i64::COORDINATE_MIN`, `i64::COORDINATE_MAX` | -(2^62 - 1), 2^62 - 1 | Coordinates of a box |
| `AXES_MAX` | 3 | Axes of a box, checked when the program is compiled |

Input beyond a limit gives a typed error. The coordinates have no unit of length; the caller chooses one.

The crate is `no_std` with `alloc` and has no dependencies. Its documentation explains the tree, the work budget, and what is promised.
