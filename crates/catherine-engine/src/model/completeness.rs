//! Purpose: the declared-completeness type (openspec change
//! `add-declared-completeness`, beads `catherine-02d`) — split from
//! `model/mod.rs` to keep that file under the 400-line size gate; no
//! behavior change.
//!
//! Responsibilities: carry the closed-world declaration — the objects
//! whose declared row sets are the complete set. Absence over it is
//! usable evidence, never silence (design note
//! `docs/design/declared-completeness-2026-12-29.md`).
//!
//! Rationale: absent or empty is `None` on `Model` and omitted from
//! canonical bytes, so every pre-1.10 document keeps its hash — the same
//! discipline as `InstanceMap`.

use std::collections::BTreeSet;

use super::Ident;

/// A declared completeness set (format 1.10): the objects whose declared
/// row sets are the complete set — a closed-world declaration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Completeness {
    pub objects: BTreeSet<Ident>,
}
