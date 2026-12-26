//! A static index over boxes with whole-number coordinates.
//!
//! [`SpatialIndex`] is built in one go from a list of boxes with ids. It answers which items meet a box
//! ([`SpatialIndex::meeting`]), which are within a distance of it ([`SpatialIndex::within`]), and which are nearest
//! ([`SpatialIndex::nearest`], [`SpatialIndex::nearest_within`]). [`SpatialIndex::walk`] leads a [`Visitor`] through the
//! tree for every other question, such as what a ray hits.
//!
//! ```
//! use gw_spatial::{Aabb, Budget, SpatialIndex};
//!
//! let index = SpatialIndex::build(&[
//!     (Aabb::new([0_i64, 0], [4, 4])?, 'b'),
//!     (Aabb::new([4, 4], [9, 9])?, 'a'),
//! ])?;
//! let corner = Aabb::point([4, 4])?;
//! assert_eq!(index.meeting(&corner, &mut Budget::new(10))?, ['a', 'b']);
//! # Ok::<(), Box<dyn core::error::Error>>(())
//! ```
//!
//! # What is promised
//!
//! - **One order.** Every query except the walk lists its items by ascending id. The answer, and the work it takes, depend only on the
//!   set of items. They do not depend on the order of the list, on the computer, or on the build profile.
//! - **Exact decisions.** Everything is decided in whole numbers. Squared distances are exact in `u128`.
//! - **Counted work.** Each query takes a [`Budget`] of node visits and ends with [`BudgetSpent`] when it runs out.
//! - **No panic on input.** A box or a list that cannot be used gives a [`BoxError`] or a [`BuildError`].
//! - **`no_std`** with `alloc`, and no dependencies.
//!
//! # Boxes
//!
//! An [`Aabb`] is closed: its faces belong to it. Two boxes that only touch do meet, and their distance is zero. A box
//! may have no width, so a point is a box too ([`Aabb::point`]). The distance between two boxes is the Euclidean
//! distance between their closest points.
//!
//! The number of axes is a parameter of the type, from one to [`AXES_MAX`]. The same code serves the plane and space.
//!
//! # Why nothing overflows
//!
//! [`Aabb::new`] is the only way to a box, and it refuses coordinates beyond [`Coordinate::COORDINATE_MAX`]. For `i32`
//! that is the whole type. For `i64` it is 2^62 - 1, since the difference of two full `i64` needs 65 bits with its sign,
//! and the sum of its squares over three axes does not fit 128 bits.
//!
//! | Coordinates | Largest difference | Its square | Three squares | Kept in |
//! |---|---|---|---|---|
//! | `i32` | below 2^32 | below 2^64 | below 2^66 | `u128` |
//! | `i64`, limited to 2^62 - 1 | below 2^63 | below 2^126 | below 2^128 | `u128` |
//!
//! A distance given to a query is a `u64`, and its square fits `u128` too.
//!
//! # Memory
//!
//! A program that builds and asks again in every step can do so without allocating. [`SpatialIndex::rebuild`] works in
//! the memory of the old tree. [`SpatialIndex::meeting_into`], [`SpatialIndex::within_into`], and
//! [`SpatialIndex::nearest_within_into`] write into a list of the caller. Memory is allocated only when a list has to
//! grow. The queries need no other memory than the stack.
//!
//! # The tree
//!
//! The index is a packed R-tree: each node has a box around up to 16 children, and every level is full except for its
//! last node. The items are placed by sort-tile-recursive. They are sorted by their centres along the first axis and
//! cut into slabs, each slab is sorted along the next axis, and so on. Each higher level is placed in the same way.
//!
//! A Hilbert order is the usual alternative. Sort-tile-recursive was chosen for three reasons:
//!
//! - It only compares coordinates. A Hilbert order first maps them to a grid, and boxes in one cell of that grid lose
//!   their order when a few far items stretch it.
//! - It works for each number of axes without a curve of its own.
//! - Its leaves are tiles that overlap little when the boxes are small, so a query visits few of them.
//!
//! Boxes with equal centres are placed by id, which leaves the tree no freedom. The list order is gone after the first
//! step, a sort by id.
//!
//! # The work budget
//!
//! A visit looks at all children of one node, at most 16 boxes. A query visits a node at most once, so a budget of
//! [`SpatialIndex::node_count`] is always enough for one query. A budget can serve several queries in turn. A query
//! that runs out returns no partial answer and leaves the budget at zero.
//!
//! The visits a query takes belong to the placement of the tree. A later version may place it better and take fewer.

#![no_std]

extern crate alloc;

mod aabb;
mod budget;
mod coordinate;
mod index;
mod query;
mod walk;

pub use aabb::{AXES_MAX, Aabb, BoxError};
pub use budget::{Budget, BudgetSpent};
pub use coordinate::Coordinate;
pub use index::{BuildError, ITEMS_MAX, SpatialIndex};
pub use query::Hit;
pub use walk::Visitor;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
