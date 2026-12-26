//! The limit on the work of a query.

use core::error::Error;
use core::fmt;

/// How many nodes of the tree queries may still visit.
///
/// A visit looks at the children of one node, at most 16 boxes. The count is the same on every computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Budget {
    visits_left: u64,
}

impl Budget {
    /// A budget of this many node visits.
    pub const fn new(visits: u64) -> Self {
        Self { visits_left: visits }
    }

    /// The node visits that are left.
    pub const fn visits_left(&self) -> u64 {
        self.visits_left
    }

    /// Pays for one visit.
    pub(crate) fn visit(&mut self) -> Result<(), BudgetSpent> {
        self.visits_left = self.visits_left.checked_sub(1).ok_or(BudgetSpent)?;
        Ok(())
    }
}

/// The query needs more node visits than its [`Budget`] had left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BudgetSpent;

impl fmt::Display for BudgetSpent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the budget of node visits is spent")
    }
}

impl Error for BudgetSpent {}
