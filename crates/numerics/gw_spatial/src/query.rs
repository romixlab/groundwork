//! The queries.

use crate::aabb::square;
use crate::walk::Open;
use crate::{Aabb, Budget, BudgetSpent, Coordinate, SpatialIndex, Visitor};
use alloc::collections::BinaryHeap;
use alloc::vec::Vec;

/// An item that a query found, with its distance.
///
/// Hits are ordered by distance, then by id. Sorting a list of them puts the nearest one first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Hit<I> {
    /// The exact square of the distance between the item's box and the box of the query.
    pub distance_squared: u128,
    /// The id of the item.
    pub id: I,
}

/// Collects the items whose box meets a window.
struct Meeting<'a, C, const D: usize, I> {
    window: &'a Aabb<C, D>,
    found: &'a mut Vec<I>,
}

impl<C: Coordinate, const D: usize, I> Visitor<C, D, I> for Meeting<'_, C, D, I> {
    fn enter(&mut self, bounds: &Aabb<C, D>) -> bool {
        bounds.meets(self.window)
    }

    fn item(&mut self, bounds: &Aabb<C, D>, id: I) {
        if bounds.meets(self.window) {
            self.found.push(id);
        }
    }
}

/// Collects the items at most a distance away from a target.
struct Within<'a, C, const D: usize, I> {
    target: &'a Aabb<C, D>,
    limit: u128,
    found: &'a mut Vec<Hit<I>>,
}

impl<C: Coordinate, const D: usize, I> Visitor<C, D, I> for Within<'_, C, D, I> {
    fn enter(&mut self, bounds: &Aabb<C, D>) -> bool {
        bounds.distance_squared(self.target) <= self.limit
    }

    fn item(&mut self, bounds: &Aabb<C, D>, id: I) {
        let distance_squared = bounds.distance_squared(self.target);
        if distance_squared <= self.limit {
            self.found.push(Hit { distance_squared, id });
        }
    }
}

/// The nearest items so far.
struct Best<I> {
    count: usize,
    /// No item farther away than this is of use.
    limit: u128,
    /// The worst hit is on top.
    hits: BinaryHeap<Hit<I>>,
}

impl<I: Copy + Ord> Best<I> {
    fn offer(&mut self, hit: Hit<I>) {
        if hit.distance_squared > self.limit {
            return;
        }
        if self.hits.len() < self.count {
            self.hits.push(hit);
        } else if let Some(mut worst) = self.hits.peek_mut()
            && hit < *worst
        {
            *worst = hit;
        }
        if self.hits.len() == self.count
            && let Some(worst) = self.hits.peek()
        {
            self.limit = worst.distance_squared;
        }
    }
}

impl<C: Coordinate, const D: usize, I: Copy + Ord> SpatialIndex<C, D, I> {
    /// Every item whose box meets `window`, by ascending id. Boxes that only touch do meet.
    ///
    /// # Errors
    ///
    /// [`BudgetSpent`] when the query needs more node visits than `budget` has left.
    pub fn meeting(&self, window: &Aabb<C, D>, budget: &mut Budget) -> Result<Vec<I>, BudgetSpent> {
        let mut found = Vec::new();
        self.meeting_into(window, budget, &mut found)?;
        Ok(found)
    }

    /// [`SpatialIndex::meeting`] into a list of the caller, whose old content is dropped.
    ///
    /// It allocates only when the capacity of `found` is too small.
    ///
    /// # Errors
    ///
    /// [`BudgetSpent`] when the query needs more node visits than `budget` has left; `found` is then empty.
    pub fn meeting_into(
        &self,
        window: &Aabb<C, D>,
        budget: &mut Budget,
        found: &mut Vec<I>,
    ) -> Result<(), BudgetSpent> {
        found.clear();
        self.walk(budget, &mut Meeting { window, found })
            .inspect_err(|_| found.clear())?;
        found.sort_unstable();
        Ok(())
    }

    /// Every item whose box is at most `distance` away from `target`, by ascending id.
    ///
    /// # Errors
    ///
    /// [`BudgetSpent`] when the query needs more node visits than `budget` has left.
    pub fn within(&self, target: &Aabb<C, D>, distance: u64, budget: &mut Budget) -> Result<Vec<Hit<I>>, BudgetSpent> {
        let mut found = Vec::new();
        self.within_into(target, distance, budget, &mut found)?;
        Ok(found)
    }

    /// [`SpatialIndex::within`] into a list of the caller, whose old content is dropped.
    ///
    /// It allocates only when the capacity of `found` is too small.
    ///
    /// # Errors
    ///
    /// [`BudgetSpent`] when the query needs more node visits than `budget` has left; `found` is then empty.
    pub fn within_into(
        &self,
        target: &Aabb<C, D>,
        distance: u64,
        budget: &mut Budget,
        found: &mut Vec<Hit<I>>,
    ) -> Result<(), BudgetSpent> {
        found.clear();
        let limit = square(distance);
        self.walk(budget, &mut Within { target, limit, found })
            .inspect_err(|_| found.clear())?;
        found.sort_unstable_by_key(|hit| hit.id);
        Ok(())
    }

    /// The `count` items nearest to `target`, by ascending id; all items when there are fewer.
    ///
    /// Among items at the same distance those with the lower ids are taken. For the nearest one first, sort the hits.
    ///
    /// # Errors
    ///
    /// [`BudgetSpent`] when the query needs more node visits than `budget` has left.
    pub fn nearest(&self, target: &Aabb<C, D>, count: usize, budget: &mut Budget) -> Result<Vec<Hit<I>>, BudgetSpent> {
        // two boxes are never this far apart
        self.nearest_within(target, count, u64::MAX, budget)
    }

    /// The `count` items nearest to `target` among those at most `distance` away, by ascending id.
    ///
    /// Among items at the same distance those with the lower ids are taken.
    ///
    /// # Errors
    ///
    /// [`BudgetSpent`] when the query needs more node visits than `budget` has left.
    pub fn nearest_within(
        &self,
        target: &Aabb<C, D>,
        count: usize,
        distance: u64,
        budget: &mut Budget,
    ) -> Result<Vec<Hit<I>>, BudgetSpent> {
        let mut found = Vec::new();
        self.nearest_within_into(target, count, distance, budget, &mut found)?;
        Ok(found)
    }

    /// [`SpatialIndex::nearest_within`] into a list of the caller, whose old content is dropped.
    ///
    /// It allocates only when the capacity of `found` is too small. A distance of `u64::MAX` sets no limit.
    ///
    /// # Errors
    ///
    /// [`BudgetSpent`] when the query needs more node visits than `budget` has left; `found` is then empty.
    pub fn nearest_within_into(
        &self,
        target: &Aabb<C, D>,
        count: usize,
        distance: u64,
        budget: &mut Budget,
        found: &mut Vec<Hit<I>>,
    ) -> Result<(), BudgetSpent> {
        found.clear();
        if count == 0 {
            return Ok(());
        }
        let mut best = Best {
            count,
            limit: square(distance),
            // the heap works in the memory of the list
            hits: BinaryHeap::from(core::mem::take(found)),
        };
        let searched = self.search(target, budget, &mut best);
        *found = best.hits.into_vec();
        searched.inspect_err(|_| found.clear())?;
        found.sort_unstable_by_key(|hit| hit.id);
        Ok(())
    }

    /// Goes depth first into the nearest child, which soon gives a limit that closes the others.
    fn search(&self, target: &Aabb<C, D>, budget: &mut Budget, best: &mut Best<I>) -> Result<(), BudgetSpent> {
        let far = |entry: u32| (self.entries[entry as usize].bounds.distance_squared(target), entry);
        let mut open = Open::new(self.root().map(far));
        while let Some((distance_squared, node)) = open.pop() {
            // a node at the limit itself may still hold a lower id
            if distance_squared > best.limit {
                continue;
            }
            budget.visit()?;
            let node = &self.entries[node as usize];
            if self.holds_items(node) {
                for item in &self.entries[node.children()] {
                    best.offer(Hit {
                        distance_squared: item.bounds.distance_squared(target),
                        id: self.ids[item.first as usize],
                    });
                }
            } else {
                open.push_all((node.first..node.end).map(far));
            }
        }
        Ok(())
    }
}
