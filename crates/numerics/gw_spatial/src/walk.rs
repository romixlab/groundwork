//! The walk down the tree that the queries share, open to visitors from outside.

use crate::index::{CHILDREN_MAX, LEVELS_MAX};
use crate::{Aabb, Budget, BudgetSpent, Coordinate, SpatialIndex};

/// Decides where [`SpatialIndex::walk`] goes, and takes the items it reaches.
///
/// One visitor holds both decisions, so what it learns from an item can close the nodes after it. A ray that has hit
/// something, for example, no longer enters what lies behind.
pub trait Visitor<C, const D: usize, I> {
    /// Whether to go into a node, given the box around everything inside.
    ///
    /// The walk skips all items of a node that is refused. A visitor that needs nothing more refuses every node, and the
    /// walk then ends without another visit.
    fn enter(&mut self, bounds: &Aabb<C, D>) -> bool;

    /// Takes an item of a node that was entered. Its own box is not tested yet.
    fn item(&mut self, bounds: &Aabb<C, D>, id: I);
}

/// Nodes that are still to be looked at, in a fixed amount of memory.
///
/// Each level of the tree leaves at most the children of one node here.
pub(crate) struct Open<T> {
    nodes: [T; LEVELS_MAX * CHILDREN_MAX],
    len: usize,
}

impl<T: Copy + Default + Ord> Open<T> {
    pub(crate) fn new(root: Option<T>) -> Self {
        let mut open = Self {
            nodes: [T::default(); LEVELS_MAX * CHILDREN_MAX],
            len: 0,
        };
        open.push_all(root.into_iter());
        open
    }

    /// Adds the children of one node; the least of them comes out first.
    pub(crate) fn push_all(&mut self, children: impl Iterator<Item = T>) {
        let start = self.len;
        for child in children {
            self.nodes[self.len] = child;
            self.len += 1;
        }
        self.nodes[start..self.len].sort_unstable_by(|a, b| b.cmp(a));
    }

    pub(crate) fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        Some(self.nodes[self.len])
    }
}

impl<C: Coordinate, const D: usize, I: Copy + Ord> SpatialIndex<C, D, I> {
    /// Leads a visitor through the tree, for a question that the other queries do not answer: a ray, a zone, a frustum.
    ///
    /// The walk asks the visitor about each node it comes to and hands over every item of the nodes it enters. It goes
    /// depth first in the order of the tree. That order depends only on the set of items, but it is **not** the order
    /// of the ids, and a later version may place the tree in another way. A visitor that keeps a list sorts it by id.
    ///
    /// Entering a node is one visit of the budget. Asking about it is free, since each visit leads to at most 16
    /// questions.
    ///
    /// ```
    /// use gw_spatial::{Aabb, Budget, SpatialIndex, Visitor};
    ///
    /// /// Collects what lies below the diagonal, at least in part.
    /// struct Below(Vec<u32>);
    ///
    /// fn below(bounds: &Aabb<i32, 2>) -> bool {
    ///     bounds.min()[1] < bounds.max()[0]
    /// }
    ///
    /// impl Visitor<i32, 2, u32> for Below {
    ///     fn enter(&mut self, bounds: &Aabb<i32, 2>) -> bool {
    ///         below(bounds)
    ///     }
    ///
    ///     fn item(&mut self, bounds: &Aabb<i32, 2>, id: u32) {
    ///         if below(bounds) {
    ///             self.0.push(id);
    ///         }
    ///     }
    /// }
    ///
    /// let index = SpatialIndex::build(&[(Aabb::point([5, 1])?, 1), (Aabb::point([1, 5])?, 2)])?;
    /// let mut visitor = Below(Vec::new());
    /// index.walk(&mut Budget::new(10), &mut visitor)?;
    /// assert_eq!(visitor.0, [1]);
    /// # Ok::<(), Box<dyn core::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`BudgetSpent`] when the walk needs more node visits than `budget` has left. The visitor has then seen only a
    /// part of the items.
    pub fn walk(&self, budget: &mut Budget, visitor: &mut impl Visitor<C, D, I>) -> Result<(), BudgetSpent> {
        let mut open = Open::new(self.root());
        while let Some(node) = open.pop() {
            let node = &self.entries[node as usize];
            if !visitor.enter(&node.bounds) {
                continue;
            }
            budget.visit()?;
            if self.holds_items(node) {
                for item in &self.entries[node.children()] {
                    visitor.item(&item.bounds, self.ids[item.first as usize]);
                }
            } else {
                open.push_all(node.first..node.end);
            }
        }
        Ok(())
    }
}
