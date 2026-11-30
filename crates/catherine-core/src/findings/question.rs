//! The underconstraint witness and its domain-question union: the P4/P8
//! shapes the taxonomy pins. Split out of `mod.rs` verbatim (mechanical
//! lint refactor); no behavior change — the types re-export from the
//! taxonomy root unchanged.

use crate::model::{Path, RowId};
use serde::{Deserialize, Serialize};

/// The domain-question witness of an underconstraint finding — the
/// tagged union the spec fixes: two parallel paths the schema never
/// forces to agree, or a class of inputs no equation covers
/// ([`DomainQuestion::UncoveredInputs`] is reserved for P8's rule-lens
/// gap mapping: defined here, never produced in v1). Serialized
/// adjacently tagged as `{"case": …, "detail": {…}}`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "case", content = "detail", rename_all = "snake_case")]
pub enum DomainQuestion {
    /// Parallel paths the schema never forces to agree.
    ParallelPaths {
        /// The first parallel path.
        lhs: Path,
        /// The second parallel path.
        rhs: Path,
    },
    /// A class of inputs no equation covers, with example rows (rows in
    /// their object's dense id space).
    UncoveredInputs {
        /// The uncovered input class, as a human-readable name.
        class: String,
        /// Example rows of the class.
        examples: Vec<RowId>,
    },
}

/// The underconstraint witness: the tagged domain-question witness first
/// (the structural ids the spec names), then the domain question text.
/// Serialized flattened: `{"case": …, "detail": {…}, "question": …}` —
/// the order rule (kind, then witness ids) puts the structural witness
/// ahead of the free-form text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct UnderconstraintWitness {
    /// The tagged domain-question witness.
    #[serde(flatten)]
    pub case: DomainQuestion,
    /// The domain question, as text.
    pub question: String,
}
