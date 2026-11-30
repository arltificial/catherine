//! Purpose: the per-object image resolution behind the Σ/Π cell
//! transport — one source row's target image, read from the collapsing
//! targets' own placements (never the merged field's coincident-id
//! convention) and Δ's correspondence elsewhere. Split out of
//! `pushforward.rs` under the size gate; verbatim, no behavior change.

use super::{Collapsing, ObjectImages, Rows};
use crate::model::{Ident, RowId, SchemaMap};
use std::collections::BTreeMap;

/// The correspondence field's merged spelling: base entries first, the
/// other preimages' entries overwriting them — `place_group`'s
/// convention (coincident row ids across sibling preimages merge in the
/// Δ field's own shape; per-object resolution is [`Images`]'s job).
pub(super) fn merged(images: &ObjectImages) -> BTreeMap<RowId, RowId> {
    images
        .values()
        .flatten()
        .map(|(&row, &image)| (row, image))
        .collect()
}

/// One source row's target image, resolved per source object — the
/// collapsing targets' own placements (never the merged field's
/// coincident-id convention) and Δ's correspondence elsewhere.
pub(super) struct Images<'a> {
    pub(super) map: &'a SchemaMap,
    pub(super) delta_rows: &'a Rows,
    pub(super) collapsing: &'a BTreeMap<Ident, Collapsing>,
}

impl Images<'_> {
    pub(super) fn of(&self, object: &Ident, row: RowId) -> Option<RowId> {
        let target = self.map.objects.get(object)?.as_ref()?;
        match self.collapsing.get(target) {
            Some(collapsing) => collapsing
                .images
                .get(object)
                .and_then(|placed| placed.get(&row))
                .copied(),
            None => self
                .delta_rows
                .get(target)
                .and_then(|placed| placed.get(&row))
                .copied(),
        }
    }
}
