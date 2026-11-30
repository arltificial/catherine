//! The declared-object-order witnesses (format 1.8, additive 1.9):
//! [`OrderWitness`] and its Galois-connection arm [`ConnectionWitness`].
//! Split out of `mod.rs` verbatim (mechanical lint refactor); no behavior
//! change — the types re-export from the taxonomy root unchanged.

use crate::model::{Ident, RowId};
use serde::{Deserialize, Serialize};

impl OrderWitness {
    /// The declaring order's canonical index, shared by every verdict
    /// shape (the connection's witness carries it inside its tagged arm).
    pub fn order(&self) -> usize {
        match self {
            OrderWitness::Extensive { order, .. } | OrderWitness::Monotone { order, .. } => *order,
            OrderWitness::Connection(connection) => connection.order(),
        }
    }
}

impl ConnectionWitness {
    /// The declaring order's canonical index, shared by both implications.
    pub fn order(&self) -> usize {
        match self {
            ConnectionWitness::Forward { order, .. }
            | ConnectionWitness::Converse { order, .. } => *order,
        }
    }
}

/// The order witness: a declared row order whose closure law failed for
/// one verdict (format 1.8, `add-declared-object-orders`). The
/// declaration is named by its canonical index (as
/// [`super::EquationWitness`] names an equation) and carries the closure
/// endomorphism's name, so
/// the finding names `cl` (spec: the finding names the closure, the
/// row, the lost predicate, and both sides). The offender is
/// verdict-specific: extensiveness names the row whose image lost a
/// predicated property (the predicate by its declared arrows), and both
/// sides of `x ≤ cl(x)`; monotonicity names the ordered pair and both
/// images. The arms serialize untagged; their field sets
/// (`order`/`closure`/`row`/`predicate`/`image` vs
/// `order`/`closure`/`rows`/`images`) are disjoint, so the encoding
/// stays unambiguous without consulting the schema.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OrderWitness {
    /// The closure landed below its input: the row satisfied a declared
    /// predicate its image does not.
    Extensive {
        /// The order's index in `Schema::orders` (canonical order).
        order: usize,
        /// The closure endomorphism whose extensiveness failed.
        closure: Ident,
        /// The row `x` with `x ≰ cl(x)`.
        row: RowId,
        /// The lost predicate, as its declared arrow list.
        predicate: Vec<Ident>,
        /// The image `cl(x)` the row must sit at or below.
        image: RowId,
    },
    /// Two ordered rows' images under the closure are unordered.
    Monotone {
        /// The order's index in `Schema::orders` (canonical order).
        order: usize,
        /// The closure endomorphism whose monotonicity failed.
        closure: Ident,
        /// The ordered pair `x ≤ y`, ascending.
        rows: [RowId; 2],
        /// The images `cl(x)`, `cl(y)` — unordered under the family.
        images: [RowId; 2],
    },
    /// A declared Galois connection's implication failed (additive 1.9,
    /// design Decision 4): one witness per implication, so a one-sided
    /// failure is reported one-sided.
    Connection(ConnectionWitness),
}

/// The Galois-connection witness: the failed implication of
/// `f(a) ≤_B b ⟺ a ≤_A g(b)` over a declared `f ⊣ g` (format 1.9). Both
/// arms name the declaring order, the two arrows, the offending pair of
/// rows (`a` in `A`, `b` in `B`), and both sides' images — the tag
/// (`implication`) separates the two implications, because a one-sided
/// failure means a different repair than a both-sided one (design
/// Decision 4). Tagged (not untagged): the arms' field sets are
/// identical by construction — the same pair witnesses either
/// implication — so the tag, not disjointness, keeps the encoding
/// unambiguous.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "implication", rename_all = "snake_case")]
pub enum ConnectionWitness {
    /// `f(a) ≤ b` held but `a ≰ g(b)`.
    Forward {
        /// The declaring order's index in `Schema::orders`.
        order: usize,
        /// The left adjoint `f: A→B`.
        f: Ident,
        /// The right adjoint `g: B→A`.
        g: Ident,
        /// The row `a` of `A`.
        a: RowId,
        /// The row `b` of `B`.
        b: RowId,
        /// The image `f(a)` in `B`.
        f_a: RowId,
        /// The image `g(b)` in `A`.
        g_b: RowId,
    },
    /// `a ≤ g(b)` held but `f(a) ≰ b`.
    Converse {
        /// The declaring order's index in `Schema::orders`.
        order: usize,
        /// The left adjoint `f: A→B`.
        f: Ident,
        /// The right adjoint `g: B→A`.
        g: Ident,
        /// The row `a` of `A`.
        a: RowId,
        /// The row `b` of `B`.
        b: RowId,
        /// The image `f(a)` in `B`.
        f_a: RowId,
        /// The image `g(b)` in `A`.
        g_b: RowId,
    },
}
