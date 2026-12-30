//! Purpose: the obstruction report's aggregation (beads
//! `catherine-gfp`, design note
//! `docs/design/obstruction-report-2026-12-30.md`) — cluster the
//! agreement check's disagreement witnesses into named failed-gluing
//! families and nothing more.
//!
//! Responsibilities: group [`Disagreement`] witnesses by their shared
//! object (the arrow's source — the very object agree's rows are
//! matched within), count the members, and collect the distinct arrows
//! involved. Ordering is deterministic: families sort by entity name,
//! member witnesses keep their natural order, the arrows list is
//! deduplicated and sorted. Zero conflicts aggregate to an empty report
//! — present, not error.
//!
//! Anti-goals: no new detection axis (the witnesses come from
//! [`crate::agree::agree`] verbatim), no cohomology math, no
//! persistence — this is a presentation-level re-view of the witnesses,
//! one step beside the radius measurement, never an exit gate.
//!
//! Rationale: the meta delta-operator's conflicting-overlaps arm wants
//! the conflicts *named by what failed to glue* — the shared entity the
//! cell-level witnesses already point at. Members are borrowed, so the
//! aggregation allocates only the groupings.

use std::collections::{BTreeMap, BTreeSet};

use crate::agree::Disagreement;
use catherine_core::model::Ident;

/// One failed-gluing family: the shared object the conflicts cluster
/// on, its member witnesses in natural order, the count, and the
/// distinct arrows involved (sorted, deduplicated).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Obstruction<'a> {
    /// The object whose shared rows failed to glue.
    pub entity: &'a Ident,
    /// The family's member witnesses, sorted by their natural order.
    pub members: Vec<&'a Disagreement>,
    /// The number of member witnesses.
    pub count: usize,
    /// The distinct arrows involved, sorted and deduplicated.
    pub arrows: Vec<&'a Ident>,
}

/// Cluster the witnesses into families keyed by shared object. Pure
/// grouping: every witness appears in exactly one family, none is
/// created, dropped, or rewritten. The set collects sorted and
/// deduplicated — each compared cell emits at most one witness, so no
/// two witnesses of a family are equal.
pub fn obstructions(disagreements: &[Disagreement]) -> Vec<Obstruction<'_>> {
    let members_by_entity: BTreeMap<&Ident, BTreeSet<&Disagreement>> = disagreements
        .iter()
        .fold(BTreeMap::new(), |mut groups, witness| {
            groups.entry(&witness.entity).or_default().insert(witness);
            groups
        });
    members_by_entity
        .into_iter()
        .map(|(entity, members)| {
            let member_list: Vec<&Disagreement> = members.into_iter().collect();
            let arrows: Vec<&Ident> = member_list
                .iter()
                .map(|witness| &witness.arrow)
                .collect::<BTreeSet<&Ident>>()
                .into_iter()
                .collect();
            Obstruction {
                entity,
                count: member_list.len(),
                arrows,
                members: member_list,
            }
        })
        .collect()
}
