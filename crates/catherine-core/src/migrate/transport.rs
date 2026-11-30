//! Purpose: the Δ transport mechanics (beads `catherine-alr` phase B)
//! — the private row-placement and arrow-transport helpers behind
//! `super::reindex`: per-target row placement (one-to-one transfer
//! plus collapsing preimages), lost-cell recording for dropped or
//! non-transportable arrows, target-path transport, and the preimage
//! grouping that drives it all.
//!
//! Rationale: kept apart from the public API file so the reindex
//! contract reads alone; every helper is deterministic (name-ordered
//! walks) so repeated migrations build identical tables. The
//! arrow-transport machinery lives in [`reindex`], the Σ/Π target-side
//! fiber enumeration in [`target_side`], and the Σ/Π direction-specific
//! payload construction in [`pushforward`]; all split out verbatim
//! (mechanical lint refactor), no behavior change.

use super::{MigrationFinding, SchemaMap};
use crate::model::{Ident, Model, RowId};
use std::collections::BTreeMap;

mod pushforward;
mod reindex;
mod target_side;

pub(in crate::migrate) use pushforward::direction_payload;
pub(in crate::migrate) use reindex::{build_instance, Report};
pub(in crate::migrate) use target_side::{target_side_losses, Side};

/// The kept objects' row correspondence, keyed by source object. A
/// single-preimage target transfers rows one-to-one; a multi-preimage
/// target is row-based on its first (sorted) preimage, and each other
/// preimage's row lands on the base row its declared arrow into the base
/// points at. A collapsing row with no pointer (or a dangling one) has
/// no target place and is recorded as lost — never silently dropped and
/// never invented a row to sit on.
pub(in crate::migrate) fn build_row_map(
    model: &Model,
    map: &SchemaMap,
    lost: &mut Vec<MigrationFinding>,
) -> BTreeMap<Ident, BTreeMap<RowId, RowId>> {
    let mut row_map = BTreeMap::new();
    for (target, preimages) in preimages_of(map) {
        let placed = place_group(model, &preimages, lost);
        row_map.insert(target, placed);
    }
    row_map
}

/// One target's placed rows: the first (sorted) preimage transfers
/// one-to-one; each other preimage's row lands on the base row its
/// declared arrow into the base points at. A collapsing row with no
/// pointer (or a dangling one) has no target place and is recorded as
/// lost — never silently dropped and never invented a row to sit on.
fn place_group(
    model: &Model,
    preimages: &[Ident],
    lost: &mut Vec<MigrationFinding>,
) -> BTreeMap<RowId, RowId> {
    let base = &preimages[0];
    let mut placed: BTreeMap<RowId, RowId> = model.instance.rows[base]
        .iter()
        .enumerate()
        .map(|(index, &row)| (row, RowId(index)))
        .collect();
    for other in &preimages[1..] {
        place_collapsing(model, other, base, lost);
        for (index, &row) in model.instance.rows[other].iter().enumerate() {
            if let Some(base_row) = collapse_row(model, other, base, index) {
                placed.insert(row, placed[&base_row]);
            }
        }
    }
    placed
}

/// Where a collapsing preimage's rows land, and which are lost.
fn place_collapsing(model: &Model, other: &Ident, base: &Ident, lost: &mut Vec<MigrationFinding>) {
    for (index, &row) in model.instance.rows[other].iter().enumerate() {
        if collapse_row(model, other, base, index).is_none() {
            lost.push(MigrationFinding::lost_row(other, row));
        }
    }
}

/// The fiber enumeration Δ and Σ share (add-sigma-pi-migration task
/// 1.3): every declared arrow out of `from` into `base`'s object whose
/// cell at `index` holds a base row, in arrow-name order. Δ's collapse
/// takes the first reach (its deterministic placement); Σ's union takes
/// every reach (a source row reaching several base rows is its
/// fan-out). One function, so the two pushforwards cannot drift.
pub(in crate::migrate) fn arrow_reaches(
    model: &Model,
    from: &Ident,
    base: &Ident,
    index: usize,
) -> Vec<RowId> {
    model
        .schema
        .arrows
        .iter()
        .filter(|(_, decl)| decl.src == *from && decl.tgt == *base)
        .filter_map(|(name, _decl)| model.instance.values.get(name))
        .filter_map(|table| table.get(index))
        .filter_map(|cell| *cell)
        .filter(|v| model.instance.rows[base].contains(v))
        .collect()
}

/// Δ's collapse placement: the first reach of the shared enumeration.
pub(in crate::migrate) fn collapse_row(
    model: &Model,
    from: &Ident,
    base: &Ident,
    index: usize,
) -> Option<RowId> {
    arrow_reaches(model, from, base, index).into_iter().next()
}

/// Every valued cell of a dropped (or non-transportable) arrow is a
/// lost-cell finding with its row as witness.
pub(in crate::migrate) fn lost_cells_of(
    model: &Model,
    arrow: &Ident,
    lost: &mut Vec<MigrationFinding>,
) {
    let Some(cells) = model.instance.values.get(arrow) else {
        return;
    };
    for (index, cell) in cells.iter().enumerate() {
        if cell.is_some() {
            lost.push(MigrationFinding::lost_cell(arrow, RowId(index)));
        }
    }
}

/// Target objects with at least one kept preimage, each with its
/// preimages in sorted (deterministic) order.
pub(in crate::migrate) fn preimages_of(map: &SchemaMap) -> Vec<(Ident, Vec<Ident>)> {
    let mut grouped: BTreeMap<Ident, Vec<Ident>> = BTreeMap::new();
    for (source, assignment) in &map.objects {
        if let Some(target) = assignment {
            grouped
                .entry(target.clone())
                .or_default()
                .push(source.clone());
        }
    }
    grouped.into_iter().collect()
}

/// The source objects placed into `target`, in sorted (deterministic)
/// order — the preimage group [`place_group`] lays out.
fn preimages_of_target(map: &SchemaMap, target: &Ident) -> Vec<Ident> {
    map.objects
        .iter()
        .filter(|(_, assignment)| assignment.as_ref() == Some(target))
        .map(|(source, _)| source.clone())
        .collect()
}

/// One element's forward placement: the model and map whose object
/// correspondence and declared arrows place source rows on targets.
pub(in crate::migrate) struct Placement<'a> {
    pub(in crate::migrate) model: &'a Model,
    pub(in crate::migrate) map: &'a SchemaMap,
}

impl Placement<'_> {
    /// The target row the map places `object`'s row at `index` on — the
    /// element-wise forward image of ONE source element, read per object so
    /// sibling preimages' coincident row ids never leak across objects.
    /// Mirrors [`place_group`] for a single source object: the base preimage
    /// transfers by position, a collapsing preimage's row lands on the base
    /// row its declared arrow into the base points at. `None` when the map
    /// does not keep the object or the row has no place (that row's loss is
    /// already enumerated by the reindex).
    pub(in crate::migrate) fn of(&self, object: &Ident, index: usize) -> Option<RowId> {
        let target = self.map.objects.get(object)?.as_ref()?;
        let preimages = preimages_of_target(self.map, target);
        let base = preimages.first()?;
        if object == base {
            return Some(RowId(index));
        }
        let base_row = collapse_row(self.model, object, base, index)?;
        let position = self.model.instance.rows[base]
            .iter()
            .position(|row| *row == base_row)?;
        Some(RowId(position))
    }
}
