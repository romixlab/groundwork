//! The index and how its tree is built.

use crate::{Aabb, Coordinate};
use alloc::vec::Vec;
use core::error::Error;
use core::fmt;

/// How many items one index may hold.
pub const ITEMS_MAX: usize = 1 << 24;

/// How many children a node has at most.
pub(crate) const CHILDREN_MAX: usize = 16;

/// How many levels of nodes the tree has at most.
pub(crate) const LEVELS_MAX: usize = 6;

const _: () = assert!(
    CHILDREN_MAX.pow(LEVELS_MAX as u32) >= ITEMS_MAX,
    "the levels hold as many items as an index may have"
);

/// Why a list of items does not give an index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildError {
    /// The list is longer than [`ITEMS_MAX`].
    TooManyItems {
        /// The length of the list.
        count: usize,
    },
    /// Two items have the same id. When several ids repeat, this is the lowest of them.
    DuplicateId {
        /// The position in the list of the first item with the id.
        first: usize,
        /// The position of the next one.
        repeat: usize,
    },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyItems { count } => write!(f, "{count} items are more than the {ITEMS_MAX} an index may hold"),
            Self::DuplicateId { first, repeat } => write!(f, "the items at {first} and {repeat} have the same id"),
        }
    }
}

impl Error for BuildError {}

/// An item or a node of the tree.
#[derive(Clone, Debug)]
pub(crate) struct Entry<C, const D: usize> {
    pub(crate) bounds: Aabb<C, D>,
    /// For an item its rank, which is its place in the order of the ids. For a node its first child in the entries.
    pub(crate) first: u32,
    /// One past the last child of a node; not used for an item.
    pub(crate) end: u32,
}

impl<C, const D: usize> Entry<C, D> {
    /// The places of a node's children among the entries.
    pub(crate) fn children(&self) -> core::ops::Range<usize> {
        self.first as usize..self.end as usize
    }
}

/// A static index over boxes with ids.
///
/// `C` is the type of the coordinates, `D` the number of axes, and `I` the type of the ids. The crate's documentation
/// describes the tree inside.
#[derive(Clone, Debug)]
pub struct SpatialIndex<C, const D: usize, I = u32> {
    /// The ids in ascending order.
    pub(crate) ids: Vec<I>,
    /// The items first, then the nodes level by level, the root last.
    pub(crate) entries: Vec<Entry<C, D>>,
    /// The positions of the items in the list, by id; kept only for its memory.
    order: Vec<u32>,
}

impl<C, const D: usize, I> Default for SpatialIndex<C, D, I> {
    fn default() -> Self {
        Self::new()
    }
}

impl<C, const D: usize, I> SpatialIndex<C, D, I> {
    /// An index without items, to be filled by [`SpatialIndex::rebuild`].
    pub const fn new() -> Self {
        Self {
            ids: Vec::new(),
            entries: Vec::new(),
            order: Vec::new(),
        }
    }

    /// How many items the index holds.
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// Whether the index holds no item.
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// How many nodes the tree has: no query visits more.
    pub fn node_count(&self) -> u64 {
        (self.entries.len() - self.ids.len()) as u64
    }

    /// The place of the root among the entries, unless the index is empty.
    pub(crate) fn root(&self) -> Option<u32> {
        self.entries.len().checked_sub(1).map(|root| root as u32)
    }

    /// Whether the children of a node are items. All children of one node are of the same kind.
    pub(crate) fn holds_items(&self, node: &Entry<C, D>) -> bool {
        (node.first as usize) < self.ids.len()
    }
}

impl<C: Coordinate, const D: usize, I: Copy + Ord> SpatialIndex<C, D, I> {
    /// Builds the index over these items. The order of the list has no effect.
    ///
    /// # Errors
    ///
    /// [`BuildError::TooManyItems`] for more than [`ITEMS_MAX`] items, [`BuildError::DuplicateId`] when an id repeats.
    pub fn build(items: &[(Aabb<C, D>, I)]) -> Result<Self, BuildError> {
        let mut index = Self::new();
        index.rebuild(items)?;
        Ok(index)
    }

    /// Replaces all items, in the memory that the index already has.
    ///
    /// The result is the same as that of [`SpatialIndex::build`]. It allocates only when the index never held as many
    /// items before.
    ///
    /// # Errors
    ///
    /// Those of [`SpatialIndex::build`]. The index then keeps its old items.
    pub fn rebuild(&mut self, items: &[(Aabb<C, D>, I)]) -> Result<(), BuildError> {
        if items.len() > ITEMS_MAX {
            return Err(BuildError::TooManyItems { count: items.len() });
        }
        let item = |position: u32| &items[position as usize];
        let order = &mut self.order;
        order.clear();
        order.extend(0..items.len() as u32);
        order.sort_unstable_by_key(|&position| (item(position).1, position));
        if let Some(pair) = order.windows(2).find(|pair| item(pair[0]).1 == item(pair[1]).1) {
            return Err(BuildError::DuplicateId {
                first: pair[0] as usize,
                repeat: pair[1] as usize,
            });
        }
        self.ids.clear();
        self.ids.extend(order.iter().map(|&position| item(position).1));
        self.entries.clear();
        self.entries
            .extend(order.iter().zip(0..).map(|(&position, rank)| Entry {
                bounds: item(position).0,
                first: rank,
                end: rank,
            }));
        add_nodes(&mut self.entries);
        Ok(())
    }
}

/// Places the items and adds the levels of nodes above them, up to the root.
fn add_nodes<C: Coordinate, const D: usize>(entries: &mut Vec<Entry<C, D>>) {
    let mut start = 0;
    // a single item gets a node too, so that the last entry is a node whenever there is one
    while start < entries.len() {
        let end = entries.len();
        tile(&mut entries[start..], 0);
        for first in (start..end).step_by(CHILDREN_MAX) {
            let last = end.min(first + CHILDREN_MAX);
            let bounds = entries[first + 1..last]
                .iter()
                .fold(entries[first].bounds, |bounds, child| bounds.around(&child.bounds));
            // ITEMS_MAX keeps the number of entries far below the largest u32
            entries.push(Entry {
                bounds,
                first: first as u32,
                end: last as u32,
            });
        }
        if entries.len() - end == 1 {
            break;
        }
        start = end;
    }
}

/// Puts one level in its order: sorted along an axis and cut into slabs, and each slab in turn along the next axis.
///
/// Every slab except the last holds whole groups of [`CHILDREN_MAX`], so a node never spans two slabs.
fn tile<C: Coordinate, const D: usize>(level: &mut [Entry<C, D>], axis: usize) {
    // `first` differs within a level, so there are no ties
    level.sort_unstable_by_key(|entry| (entry.bounds.doubled_centre(axis), entry.first));
    let axes_left = D - axis - 1;
    let groups = level.len().div_ceil(CHILDREN_MAX);
    if axes_left == 0 || groups <= 1 {
        return;
    }
    let slabs = root_rounded_up(groups, axes_left as u32 + 1);
    for slab in level.chunks_mut(groups.div_ceil(slabs) * CHILDREN_MAX) {
        tile(slab, axis + 1);
    }
}

/// The smallest whole number whose power is at least `value`.
fn root_rounded_up(value: usize, exponent: u32) -> usize {
    let mut root = 1_usize;
    while root.saturating_pow(exponent) < value {
        root += 1;
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where each list of the index is, and how much it can hold.
    fn memory(index: &SpatialIndex<i32, 3>) -> [(usize, usize); 3] {
        [
            (index.ids.as_ptr().addr(), index.ids.capacity()),
            (index.entries.as_ptr().addr(), index.entries.capacity()),
            (index.order.as_ptr().addr(), index.order.capacity()),
        ]
    }

    #[test]
    fn a_rebuild_stays_in_the_memory_of_the_index() {
        let items = |count: i32, step: i32| -> Vec<_> {
            (0..count)
                .map(|n| (Aabb::point([n * step % 101, n, -n]).expect("in range"), n as u32))
                .collect()
        };
        let mut index = SpatialIndex::build(&items(10_000, 7)).expect("the ids differ");
        let before = memory(&index);
        for (count, step) in [(10_000, 13), (1, 1), (0, 1), (9_999, 29), (10_000, 31)] {
            index.rebuild(&items(count, step)).expect("the ids differ");
            assert_eq!(memory(&index), before, "{count} items");
        }
    }
}
