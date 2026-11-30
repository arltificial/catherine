//! The Δ∘Δ′ non-invertibility proof scan (openspec change `add-delta-migration`):
//! the element-wise return comparison behind `super::round_trip`. Split
//! out of `migrate.rs` verbatim (mechanical lint refactor); no behavior
//! change.
//!
//! Rationale: the proof names the offending source element — an
//! `(object, row)` pair — rather than failing at runtime. The scan is
//! deterministic: objects in name order and each object's rows by
//! position, so the smallest offender is stable.

use super::transport::Placement;
use crate::model::{Ident, Model, RowId, SchemaMap};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Why the candidate inverse fails — the proof names the offending
/// source element, an `(object, row)` pair, rather than failing at
/// runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NonInvertibilityProof {
    /// The source object whose element does not return to itself.
    pub object: Ident,
    /// The offending row: not recoverable by the candidate inverse.
    pub row: RowId,
    /// The proof text, naming the forward image and the sibling row
    /// sharing it.
    pub detail: String,
}

/// One forward-image group's proof context: the source object being
/// analyzed, its rows, and the middle object its rows are placed on.
struct Group<'a> {
    source: &'a Model,
    forward: &'a SchemaMap,
    object: &'a Ident,
    rows: &'a [RowId],
    target: &'a Ident,
}

/// One proof scan's shared context: the source model, the forward map,
/// the candidate inverse, and the candidate's row correspondence.
pub(super) struct ProofScan<'a> {
    /// The source model the round trip starts from.
    pub(super) source: &'a Model,
    /// The forward map.
    pub(super) forward: &'a SchemaMap,
    /// The candidate inverse.
    pub(super) inverse: &'a SchemaMap,
    /// The candidate's kept rows' placement.
    pub(super) back_row_map: &'a BTreeMap<Ident, BTreeMap<RowId, RowId>>,
}

/// One offending element: its source row, its forward image, and what
/// the candidate inverse returns for that image.
struct Offense<'a> {
    row: RowId,
    image: RowId,
    returned: Option<(&'a Ident, RowId)>,
}

/// The proof scan: every source element the forward map keeps is carried
/// to its forward image and back through the candidate inverse; the
/// return is compared as an `(object, row)` pair, never as a bare row
/// id, so per-object dense row spaces cannot be confused. Objects are
/// walked in name order and each object's rows by position, so the
/// smallest offender is deterministic.
pub(super) fn collapse_proof(scan: ProofScan<'_>) -> Option<NonInvertibilityProof> {
    for (object, rows) in &scan.source.instance.rows {
        if let Some(proof) = object_proof(&scan, object, rows) {
            return Some(proof);
        }
    }
    None
}

/// One source object's element scan: the first row whose return is
/// missing or differs is that group's offender. A missing return place,
/// a return to another object, and a return to another row are all
/// non-identities.
fn object_proof(
    scan: &ProofScan<'_>,
    object: &Ident,
    rows: &[RowId],
) -> Option<NonInvertibilityProof> {
    let target = scan.forward.objects.get(object).and_then(|a| a.as_ref())?;
    let group = Group {
        source: scan.source,
        forward: scan.forward,
        object,
        rows,
        target,
    };
    group.non_returning(scan)
}

impl ProofScan<'_> {
    /// The element the candidate inverse returns for a middle element: the
    /// object it maps `target` onto and the back row it places `image` at.
    /// `None` = no return place (the inverse does not map `target` back, or
    /// the middle row has no place in the returned object).
    fn element_return<'a>(&'a self, target: &Ident, image: RowId) -> Option<(&'a Ident, RowId)> {
        let back = self.inverse.objects.get(target)?.as_ref()?;
        let row = *self.back_row_map.get(back)?.get(&image)?;
        Some((back, row))
    }
}

impl Group<'_> {
    /// The first element of the group whose forward image is not returned
    /// by the candidate inverse, as a non-invertibility proof.
    fn non_returning(&self, scan: &ProofScan<'_>) -> Option<NonInvertibilityProof> {
        let placed = Placement {
            model: self.source,
            map: self.forward,
        };
        for (index, &row) in self.rows.iter().enumerate() {
            let Some(image) = placed.of(self.object, index) else {
                continue;
            };
            let returned = scan.element_return(self.target, image);
            if returned != Some((self.object, row)) {
                let offense = Offense {
                    row,
                    image,
                    returned,
                };
                return Some(self.offending(&offense));
            }
        }
        None
    }

    /// The proof for one offending element, with the sibling source row
    /// sharing its forward image (when the group has one) named in the
    /// detail.
    fn offending(&self, offense: &Offense<'_>) -> NonInvertibilityProof {
        NonInvertibilityProof {
            object: self.object.clone(),
            row: offense.row,
            detail: self.proof_detail(offense),
        }
    }

    /// The element phrase of the proof text: the element's forward image and
    /// the sibling sharing it, when one exists.
    fn element_phrase(&self, offense: &Offense<'_>) -> String {
        let sibling = sibling_of(self, offense.row, offense.image);
        let pair = sibling.map(|sibling| {
            if sibling.0 <= offense.row.0 {
                (sibling, offense.row)
            } else {
                (offense.row, sibling)
            }
        });
        match pair {
            Some((low, high)) => format!(
                "rows {} and {} of {} share the forward image {} row {}",
                low.0, high.0, self.object.0, self.target.0, offense.image.0
            ),
            None => format!(
                "row {} of {} has the forward image {} row {}",
                offense.row.0, self.object.0, self.target.0, offense.image.0
            ),
        }
    }

    /// The proof text: the element's forward image (and the sibling sharing
    /// it), what the candidate inverse actually returns, and the
    /// non-recovery verdict.
    fn proof_detail(&self, offense: &Offense<'_>) -> String {
        let element = self.element_phrase(offense);
        let outcome = match offense.returned {
            Some((back, back_row)) => format!(
                "the candidate inverse returns {} row {}",
                back.0, back_row.0
            ),
            None => "the candidate inverse returns no place".to_string(),
        };
        format!(
            "{element}; {outcome}, so row {} is not recoverable under the candidate inverse",
            offense.row.0
        )
    }
}

/// The source row sharing `row`'s forward image, when the group has one.
fn sibling_of(group: &Group<'_>, row: RowId, image: RowId) -> Option<RowId> {
    let placed = Placement {
        model: group.source,
        map: group.forward,
    };
    group
        .rows
        .iter()
        .enumerate()
        .find(|(index, other)| **other != row && placed.of(group.object, *index) == Some(image))
        .map(|(_, other)| *other)
}
