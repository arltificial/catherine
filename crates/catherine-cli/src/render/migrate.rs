//! Purpose: the migration payload (add-delta-migration task 7) — the
//! `migrate` envelope's `data` and the human rendering of a migration
//! outcome.
//!
//! Responsibilities: build the one migrate-envelope path (target rows
//! per object, the kernel's lost findings verbatim, the kernel's row
//! correspondence verbatim — no reshaping, the same discipline as
//! `data.findings`) and render the human lines (a summary head, then
//! one line per lost finding with its witness).
//!
//! Rationale: the kernel `MigrationFinding`/`row_map` encodings are the
//! contract — the CLI prints them, it never re-serializes them (the
//! `findings_envelope` precedent); a second encoding would drift from
//! the kernel the same way a second pipeline would. In human text the
//! `executed` label stays off the line (the check renderer's
//! byte-reproducibility rule); the witness facts name each lost element
//! countably — `object#row` for a dropped row, `arrow at object#row`
//! for a dropped cell, the owner object looked up from the source
//! schema the same way the §5 renderer resolves witnesses, with the
//! same totality fallbacks.

use super::CLI_VERSION;
use catherine_core::migrate::{MigrationFindingKind, MigrationOutcome, TargetRow};
use catherine_core::model::{Ident, RowId, Schema};
use genesis::envelope::{Envelope, EnvelopeKind, Warning};
use serde::Serialize;
use std::collections::BTreeMap;

/// The migrate payload: the migrated instance summary (target rows per
/// object), the loud lost-data enumeration, and the row correspondence —
/// `lost` and `row_map` are the kernel's own serializations verbatim.
#[derive(Serialize)]
pub struct MigrateData<'a> {
    /// Target rows per object (the migrated instance's row counts).
    pub rows: BTreeMap<String, usize>,
    /// One finding per dropped row or valued dropped cell, labeled
    /// `executed` — the kernel's `MigrationFinding` encoding verbatim.
    pub lost: &'a [catherine_core::migrate::MigrationFinding],
    /// Kept source rows → target rows, per target object, the kernel's
    /// correspondence verbatim (dropped objects are absent — their loss
    /// is in `lost`).
    pub row_map: &'a BTreeMap<Ident, BTreeMap<RowId, RowId>>,
}

/// The one migrate-envelope path: kind `Check` (the payload carries
/// findings, like every findings-bearing surface), empty hints, the
/// caller's warnings carried alongside the data.
pub fn migrate_envelope(
    outcome: &MigrationOutcome,
    warnings: Vec<Warning>,
) -> Envelope<MigrateData<'_>> {
    Envelope::success(
        CLI_VERSION,
        EnvelopeKind::Check,
        MigrateData {
            rows: outcome
                .instance
                .rows
                .iter()
                .map(|(object, rows)| (object.0.clone(), rows.len()))
                .collect(),
            lost: &outcome.lost,
            row_map: &outcome.row_map,
        },
        warnings,
        Vec::new(),
    )
}

/// The migrate human lines: a summary head, then one line per lost
/// finding — `lost-row: Object#n` or `lost-cell: arrow at Object#n` (a
/// lossless migration reports zero findings, never silence about the
/// count). A Σ run's two target-side kinds add their counts to the head
/// — the union's invented rows are never aggregated away.
pub fn render_migrate(outcome: &MigrationOutcome, source: &Schema) -> Vec<String> {
    let head = migrate_head(outcome);
    let lines = outcome
        .lost
        .iter()
        .map(|finding| lost_line(finding, source));
    std::iter::once(head).chain(lines).collect()
}

/// The summary head: the migrated row/object counts and the lost-data
/// total, extended with the Σ run's two target-side counts and the Π
/// run's invented-default count — the union's invented rows are never
/// aggregated away.
fn migrate_head(outcome: &MigrationOutcome) -> String {
    let target_rows: usize = outcome.instance.rows.values().map(|rows| rows.len()).sum();
    let undelivered = count_kind(outcome, |kind| {
        matches!(kind, MigrationFindingKind::UndeliveredTargetRow { .. })
    });
    let duplicated = count_kind(outcome, |kind| {
        matches!(kind, MigrationFindingKind::DuplicatedSourceRow { .. })
    });
    let invented = count_kind(outcome, |kind| {
        matches!(kind, MigrationFindingKind::InventedDefaultRow { .. })
    });
    let mut head = format!(
        "migrate: {} target row(s) across {} object(s), {} lost data finding(s)",
        target_rows,
        outcome.instance.rows.len(),
        outcome.lost.len()
    );
    if undelivered + duplicated > 0 {
        head.push_str(&format!(
            ", {} undelivered target row(s), {} duplicated source row(s)",
            undelivered, duplicated
        ));
    }
    if invented > 0 {
        head.push_str(&format!(", {} invented default row(s)", invented));
    }
    head
}

/// One line per lost-data finding: `lost-row: Object#n`, `lost-cell:
/// arrow at owner#n` (the owner's declared source, or the bare row when
/// the arrow is not declared), or the weakened constraint's witness —
/// shared by the `migrate` renderer and the pattern lens's migration
/// lines (one spelling, never two).
pub(crate) fn lost_line(
    finding: &catherine_core::migrate::MigrationFinding,
    source: &Schema,
) -> String {
    match &finding.kind {
        MigrationFindingKind::LostRow { object, row } => {
            format!("lost-row: {}#{}", object.0, row.0)
        }
        MigrationFindingKind::LostCell { arrow, row } => lost_cell_line(arrow, row, source),
        MigrationFindingKind::Weakened {
            constraint,
            object,
            row,
        } => format!("weakened: {constraint} — witness {}#{}", object.0, row.0),
        MigrationFindingKind::UndeliveredTargetRow { object, row } => {
            format!("undelivered-target-row: {}#{}", object.0, row.0)
        }
        MigrationFindingKind::InventedDefaultRow { object, row } => {
            format!("invented-default-row: {}#{} (empty fiber)", object.0, row.0)
        }
        MigrationFindingKind::DuplicatedSourceRow {
            object,
            row,
            targets,
        } => duplicated_row_line(object, row, targets),
    }
}
