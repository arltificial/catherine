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

/// The lost findings of one Σ/Π target-side kind (each count joins the
/// head so no invented row is aggregated away).
fn count_kind(outcome: &MigrationOutcome, is: fn(&MigrationFindingKind) -> bool) -> usize {
    outcome
        .lost
        .iter()
        .filter(|finding| is(&finding.kind))
        .count()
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

/// The dropped-cell line: the owner object is the arrow's declared
/// source; the bare row when the arrow is not declared (the totality
/// fallback, the §5 renderer's rule).
fn lost_cell_line(arrow: &Ident, row: &RowId, source: &Schema) -> String {
    let owner = source
        .arrows
        .get(arrow)
        .map(|decl| format!("{}#{}", decl.src.0, row.0))
        .unwrap_or_else(|| row.0.to_string());
    format!("lost-cell: {} at {}", arrow.0, owner)
}

/// The duplicated-source-row line: the fanning-out row, then every
/// target row it reaches spelled `Object#n` and comma-joined.
fn duplicated_row_line(object: &Ident, row: &RowId, targets: &[TargetRow]) -> String {
    let spelled: Vec<String> = targets
        .iter()
        .map(|target| format!("{}#{}", target.object.0, target.row.0))
        .collect();
    format!(
        "duplicated-source-row: {}#{} → {}",
        object.0,
        row.0,
        spelled.join(", ")
    )
}

/// One composed value view: the object the value lives in and its row;
/// `null` = that side lost the row or the cell (an honest absence).
#[derive(Serialize)]
pub struct ComposeValue {
    pub object: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<u64>,
}

impl ComposeValue {
    fn of(object: &Ident, value: Option<RowId>) -> Self {
        Self {
            object: object.0.clone(),
            row: value.map(|row| row.0 as u64),
        }
    }
}

/// The composition-law payload: the epistemic outcome (`"agree"`,
/// `"violation"` or `"unknown"`), the exact scope explored for a
/// non-answer, and the first disagreement's witness — the differing
/// row, where it lives, and both composed values.
#[derive(Serialize)]
pub struct ComposeData {
    pub outcome: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<ComposeScopeView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disagreement: Option<ComposeDisagreementView>,
}

/// The exact scope a budget-bounded composition check explored.
#[derive(Serialize)]
pub struct ComposeScopeView {
    pub rows_compared: usize,
    pub cells_compared: usize,
}

/// The first disagreement's witness, the kernel's own facts spelled for
/// the machine envelope.
#[derive(Serialize)]
pub struct ComposeDisagreementView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrow: Option<String>,
    pub object: String,
    pub row: u64,
    pub value_object: String,
    pub one_hop: ComposeValue,
    pub two_hop: ComposeValue,
}

/// The one compose-envelope path: kind `Check` (the payload carries the
/// verdict), empty hints, no warnings.
pub fn compose_envelope(
    outcome: &catherine_core::migrate::ComposeOutcome,
) -> Envelope<ComposeData> {
    Envelope::success(
        CLI_VERSION,
        EnvelopeKind::Check,
        compose_data(outcome),
        Vec::new(),
        Vec::new(),
    )
}

fn compose_data(outcome: &catherine_core::migrate::ComposeOutcome) -> ComposeData {
    match outcome {
        catherine_core::migrate::ComposeOutcome::Agree => ComposeData {
            outcome: "agree".to_string(),
            scope: None,
            disagreement: None,
        },
        catherine_core::migrate::ComposeOutcome::Unknown {
            rows_compared,
            cells_compared,
        } => ComposeData {
            outcome: "unknown".to_string(),
            scope: Some(ComposeScopeView {
                rows_compared: *rows_compared,
                cells_compared: *cells_compared,
            }),
            disagreement: None,
        },
        catherine_core::migrate::ComposeOutcome::Violation(disagreement) => ComposeData {
            outcome: "violation".to_string(),
            scope: None,
            disagreement: Some(compose_disagreement_view(disagreement)),
        },
    }
}

/// The first disagreement's view: the kernel's own facts — the breaking
/// arrow (when the break is per-arrow), where the row lives, and both
/// composed values — spelled for the machine envelope.
fn compose_disagreement_view(
    disagreement: &catherine_core::migrate::ComposeDisagreement,
) -> ComposeDisagreementView {
    ComposeDisagreementView {
        arrow: disagreement.arrow.as_ref().map(|a| a.0.clone()),
        object: disagreement.object.0.clone(),
        row: disagreement.row.0 as u64,
        value_object: disagreement.value_object.0.clone(),
        one_hop: ComposeValue::of(&disagreement.value_object, disagreement.one_hop),
        two_hop: ComposeValue::of(&disagreement.value_object, disagreement.two_hop),
    }
}

/// The composition-law human lines: the verdict head (agree carries its
/// scope; unknown carries the exact explored scope — never rendered as
/// clean), then the one violation line naming the row and both values.
pub fn render_compose(outcome: &catherine_core::migrate::ComposeOutcome) -> Vec<String> {
    match outcome {
        catherine_core::migrate::ComposeOutcome::Agree => vec![
            "compose: agree — the two-hop pipeline (Δ_g∘Δ_f) equals the one-hop composite (Δ_h)"
                .to_string(),
        ],
        catherine_core::migrate::ComposeOutcome::Unknown {
            rows_compared,
            cells_compared,
        } => vec![format!(
            "compose: unknown — compared {} row(s) and {} cell(s) within bounds",
            rows_compared, cells_compared
        )],
        catherine_core::migrate::ComposeOutcome::Violation(disagreement) => {
            vec![compose_violation_line(disagreement)]
        }
    }
}

/// The violation line: where the law broke (`arrow at Object#n`, or the
/// bare `Object#n` when no single arrow is named), then the one-hop
/// value (Δ_h) and the two-hop value (Δ_g∘Δ_f) — `absent` when a side
/// lost the row or the cell.
fn compose_violation_line(disagreement: &catherine_core::migrate::ComposeDisagreement) -> String {
    let at = match &disagreement.arrow {
        Some(arrow) => format!(
            "{} at {}#{}",
            arrow.0, disagreement.object.0, disagreement.row.0
        ),
        None => format!("{}#{}", disagreement.object.0, disagreement.row.0),
    };
    let spelled = |value: Option<RowId>| match value {
        Some(row) => format!("{}#{}", disagreement.value_object.0, row.0),
        None => "absent".to_string(),
    };
    format!(
        "compose: g∘f ≠ h — {}: one-hop {} (Δ_h), two-hop {} (Δ_g∘Δ_f)",
        at,
        spelled(disagreement.one_hop),
        spelled(disagreement.two_hop),
    )
}
