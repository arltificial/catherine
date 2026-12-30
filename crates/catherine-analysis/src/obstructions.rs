//! Purpose: the obstruction report's aggregation (beads
//! `catherine-gfp`/`catherine-svn`, design notes
//! `docs/design/obstruction-report-2026-12-30.md` and
//! `docs/design/composition-families-2026-12-30.md`) — cluster witness
//! entries into named failed-gluing families and nothing more.
//!
//! Responsibilities: [`cluster`] groups entries by their shared object
//! (the entity the conflicts cluster on), counts the members, and
//! collects the distinct arrows involved. Ordering is deterministic:
//! families sort by entity name, member witnesses keep the caller's
//! natural order, the arrows list is deduplicated and sorted. Zero
//! witnesses aggregate to an empty report — present, not error.
//!
//! Anti-goals: no new detection axis (the witnesses come from the
//! callers' walks verbatim), no cohomology math, no persistence — this
//! is a presentation-level re-view of the witnesses, never an exit
//! gate.
//!
//! Rationale: one grouping implementation, several surfaces — agree's
//! disagreement witnesses (`obstructions`, gfp), the composition check's
//! anchored findings and merge's UNKNOWN cells (composition families).
//! The generic [`Family`] keys on any ordered entity name; agree's
//! pinned type is the [`Obstruction`] alias. Members are borrowed, so
//! the aggregation allocates only the groupings.

use std::collections::{BTreeMap, BTreeSet};

use crate::agree::Disagreement;
use catherine_core::model::Ident;

/// One failed-gluing family: the shared object the conflicts cluster
/// on, its member witnesses in the caller's natural order, the count,
/// and the distinct arrows involved (sorted, deduplicated).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Family<'a, K, T> {
    /// The object whose rows failed to glue.
    pub entity: &'a K,
    /// The family's member witnesses, in the caller's natural order.
    pub members: Vec<&'a T>,
    /// The number of member witnesses.
    pub count: usize,
    /// The distinct arrows involved, sorted and deduplicated; empty
    /// when the witnesses name no arrows.
    pub arrows: Vec<&'a Ident>,
}

/// One witness's family entry: the shared object it clusters on, the
/// arrows it involves (empty when the witness names none), and the
/// member itself.
pub struct Entry<'a, K, T> {
    pub entity: &'a K,
    pub arrows: Vec<&'a Ident>,
    pub member: &'a T,
}

/// The agree surface's family type: disagreement witnesses keyed by
/// the shared object name — the type gfp pinned the report shape on.
pub type Obstruction<'a> = Family<'a, Ident, Disagreement>;

/// Cluster the witnesses into families keyed by their shared object.
/// Pure grouping: every witness appears in exactly one family, none is
/// created, dropped, or rewritten.
pub fn cluster<'a, K: Ord, T>(
    entries: impl IntoIterator<Item = Entry<'a, K, T>>,
) -> Vec<Family<'a, K, T>> {
    let grouped: BTreeMap<&'a K, (Vec<&'a T>, BTreeSet<&'a Ident>)> =
        entries
            .into_iter()
            .fold(BTreeMap::new(), |mut groups, entry| {
                let (members, arrows) = groups.entry(entry.entity).or_default();
                members.push(entry.member);
                arrows.extend(entry.arrows);
                groups
            });
    grouped
        .into_iter()
        .map(|(entity, (members, arrows))| Family {
            entity,
            count: members.len(),
            arrows: arrows.into_iter().collect(),
            members,
        })
        .collect()
}

/// Cluster the agree check's disagreement witnesses (gfp's surface):
/// each witness clusters on its shared object under its own arrow. The
/// set collects in the witnesses' natural order, as gfp pinned — and
/// deduplicates nothing real, since each compared cell emits at most
/// one witness.
pub fn obstructions(disagreements: &[Disagreement]) -> Vec<Obstruction<'_>> {
    let sorted: BTreeSet<&Disagreement> = disagreements.iter().collect();
    cluster(sorted.into_iter().map(|witness| Entry {
        entity: &witness.entity,
        arrows: vec![&witness.arrow],
        member: witness,
    }))
}
