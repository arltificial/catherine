//! Purpose: the Δ migration engine (openspec change `add-delta-migration`
//! phase B, beads `catherine-alr`) — the pullback reindex along a total
//! schema map, the loud lost-data enumeration, and the round-trip
//! Δ∘Δ′ non-invertibility analysis.
//!
//! Responsibilities: [`reindex`] reshapes a parsed model's instance into
//! its map's target schema, inventing nothing (every target row and cell
//! value traces to a source row or cell through the returned
//! [`MigrationOutcome::row_map`]); [`lost_data`] enumerates, per the
//! kata-10 pattern, one finding per dropped row (dropped object) or per
//! valued dropped cell (dropped arrow on a surviving object) — findings
//! labeled [`EpistemicLabel::Executed`], never a parse error and never a
//! silent drop; [`round_trip`] composes a forward map with a candidate
//! inverse and, when an element's return differs, proves
//! non-invertibility by naming the offending `(object, row)` element no
//! candidate inverse returns to itself.
//!
//! Rationale: Spivak functorial migration, Σ/Π deliberately out of scope
//! until Δ is validated (proposal C3/E4). Row semantics: a target object
//! with several preimage objects is row-based on its first preimage
//! (sorted); every other preimage's row lands on the base row its
//! declared arrow into the base points at — the `collapse` fixture's
//! shape — and a row with no such pointer has nowhere to land and is
//! lost, loudly. Arrow cells re-index through the mapped target path,
//! arrow by arrow; a kept arrow whose cells cannot re-index (dropped
//! target object, non-composable path endpoint) loses each valued cell
//! as a finding. Determinism: every enumeration walks `BTreeMap` order,
//! so repeated migrations report identically. Lost data and the proof
//! live in this module (the taxonomy's P2 kinds are parse-time shapes;
//! refactor task 9 dedupes finding construction) but reuse the
//! taxonomy's label type — lost data is `executed`, the kernel walk's
//! weight, never a fabricated epistemic layer.

use crate::findings::EpistemicLabel;
use crate::model::{Ident, Instance, Model, RowId, SchemaMap};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod transport;
use transport::{
    build_instance, build_row_map, direction_payload, lost_cells_of, target_side_losses, Report,
    Side,
};

mod compose;
pub use compose::{compose, ComposeDisagreement, ComposeOutcome, ComposeSchemaMismatch};

mod round_trip;
pub use round_trip::NonInvertibilityProof;
use round_trip::{collapse_proof, ProofScan};

/// Why a finding was raised by the migration engine — the kind names the
/// shape, the label (`executed`) names the weight, mirroring the P2
/// taxonomy's contract.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", content = "witness", rename_all = "snake_case")]
pub enum MigrationFindingKind {
    /// A whole row is dropped: the object was assigned `null`, or the
    /// row has no place in the target under a collapsing map.
    LostRow {
        /// The source object owning the row.
        object: Ident,
        /// The dropped row.
        row: RowId,
    },
    /// A valued arrow cell is dropped: the arrow was assigned `null`,
    /// or its cells cannot re-index into the target.
    LostCell {
        /// The dropped (or unplaceable) arrow.
        arrow: Ident,
        /// The source row whose cell held a value.
        row: RowId,
    },
    /// The target schema no longer enforces a constraint the source
    /// schema accepts (catherine-kpn.8 option (a)): the shared diff
    /// classifier's weakened verdict, witnessed by a row of the
    /// constraint's domain object. The rows and cells migrate exactly
    /// as before — this is the constraint-level signal, not lost data.
    Weakened {
        /// The dropped constraint, in the enforced-set spelling
        /// (`g∘f = k`, `key O(a∘b)`, `pullback P(p1∘p2 → f∘g)`).
        constraint: String,
        /// The constraint's source domain object.
        object: Ident,
        /// The witness row on that object: the bounded scan's
        /// separating row, or the first surviving row of the object.
        row: RowId,
    },
    /// Σ's target-side gap (add-sigma-pi-migration): a target row no
    /// source row delivers — the union left it with nothing.
    UndeliveredTargetRow {
        /// The target object owning the undelivered row.
        object: Ident,
        /// The undelivered target row.
        row: RowId,
    },
    /// Σ's fan-out (add-sigma-pi-migration): one source row reaching
    /// several target rows, reported ONCE per source row naming ALL its
    /// targets — never once per resulting row.
    DuplicatedSourceRow {
        /// The source object owning the fanning-out row.
        object: Ident,
        /// The fanning-out source row.
        row: RowId,
        /// Every target row the source row reaches, in deterministic
        /// order.
        targets: Vec<TargetRow>,
    },
    /// Π's invention (add-sigma-pi-migration, catherine-y95): the
    /// product over a target row's EMPTY fiber is the terminal element,
    /// so the target carries a default row no source row produced.
    InventedDefaultRow {
        /// The target object owning the invented row.
        object: Ident,
        /// The invented target row.
        row: RowId,
    },
}

/// One named target row inside a Σ witness: the target object and the
/// row the source row reaches there.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TargetRow {
    /// The target object.
    pub object: Ident,
    /// The target row, in the target's dense row space.
    pub row: RowId,
}

/// A migration finding: the taxonomy shape (label + kind-with-witness),
/// constructed by this module only.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MigrationFinding {
    /// How the finding was established — always `executed` here: the
    /// engine computed the loss itself.
    pub label: EpistemicLabel,
    /// The finding kind with its mandatory witness.
    #[serde(flatten)]
    pub kind: MigrationFindingKind,
}

impl MigrationFinding {
    fn lost_row(object: &Ident, row: RowId) -> Self {
        Self {
            label: EpistemicLabel::Executed,
            kind: MigrationFindingKind::LostRow {
                object: object.clone(),
                row,
            },
        }
    }

    fn lost_cell(arrow: &Ident, row: RowId) -> Self {
        Self {
            label: EpistemicLabel::Executed,
            kind: MigrationFindingKind::LostCell {
                arrow: arrow.clone(),
                row,
            },
        }
    }

    fn undelivered_target_row(object: &Ident, row: RowId) -> Self {
        Self {
            label: EpistemicLabel::Executed,
            kind: MigrationFindingKind::UndeliveredTargetRow {
                object: object.clone(),
                row,
            },
        }
    }

    fn invented_default_row(object: &Ident, row: RowId) -> Self {
        Self {
            label: EpistemicLabel::Executed,
            kind: MigrationFindingKind::InventedDefaultRow {
                object: object.clone(),
                row,
            },
        }
    }

    fn duplicated_source_row(object: &Ident, row: RowId, targets: Vec<TargetRow>) -> Self {
        Self {
            label: EpistemicLabel::Executed,
            kind: MigrationFindingKind::DuplicatedSourceRow {
                object: object.clone(),
                row,
                targets,
            },
        }
    }
}

/// The pullback reindex result: the target instance, the row
/// correspondence (kept source rows → target rows), and the lost-data
/// enumeration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationOutcome {
    /// The migrated instance over the map's target schema.
    pub instance: Instance,
    /// Per kept source object: each of its rows' target row. Dropped
    /// objects are absent — their loss is in `lost`.
    pub row_map: BTreeMap<Ident, BTreeMap<RowId, RowId>>,
    /// The loud lost-data enumeration, in deterministic order.
    pub lost: Vec<MigrationFinding>,
}

/// Rows of objects assigned `null`: each is a lost-row finding with its
/// witness.
fn null_object_losses(map: &SchemaMap, model: &Model, lost: &mut Vec<MigrationFinding>) {
    for (object, assignment) in &map.objects {
        if assignment.is_none() {
            for row in &model.instance.rows[object] {
                lost.push(MigrationFinding::lost_row(object, *row));
            }
        }
    }
}

/// Valued cells of arrows assigned `null`: each is a lost-cell finding
/// with its row as witness.
fn null_arrow_losses(map: &SchemaMap, model: &Model, lost: &mut Vec<MigrationFinding>) {
    for (arrow, assignment) in &map.arrows {
        if assignment.is_none() {
            lost_cells_of(model, arrow, lost);
        }
    }
}

/// Objects and arrows assigned `null` are dropped explicitly — every row
/// of a dropped object and every valued cell of a dropped arrow is a
/// lost-data finding with its witness (kata-10 pattern: loud, row by
/// row, never silent).
fn enumerate_null_losses(map: &SchemaMap, model: &Model, lost: &mut Vec<MigrationFinding>) {
    null_object_losses(map, model, lost);
    null_arrow_losses(map, model, lost);
}

/// The Δ reindex: reshape the source instance along the map. Returns
/// `None` when the document carries no schema map — a migration without
/// a declared map is not a migration. The lost-data report includes the
/// null-assigned objects' rows and the dropped arrows' valued cells.
pub fn reindex(model: &Model) -> Option<MigrationOutcome> {
    reindex_along(model, Pushforward::Delta)
}

/// Which pushforward one reindex executes — the engine-side spelling of
/// the runner's `--direction`. The transport is shared; the target-side
/// fiber enumeration and the payload construction are
/// direction-conditional.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pushforward {
    /// The default reindex (byte-identical with every pre-`--direction`
    /// invocation).
    Delta,
    /// The union: its two target-side findings, and the union's payload
    /// (CORR-003).
    Sigma,
    /// The product: its invented-default finding, and the product's
    /// payload (catherine-y95, CORR-003).
    Pi,
}

/// The Σ pushforward (add-sigma-pi-migration): the union. Its payload
/// (CORR-003) is the union of the reached images — the target rows some
/// source row delivers, each carrying the summed cells of its fiber, a
/// fanning-out source row landing in every row it reaches — and its
/// findings are the union's two target-side failures: an
/// `undelivered_target_row` per target row whose fiber is empty (no
/// source row delivers it, so it is not part of the union) and one
/// `duplicated_source_row` per source row reaching several target
/// rows, naming all of them. A target with a single preimage has no
/// collapse and no fibers, so Σ ≡ Δ there: neither finding can arise
/// and the payload is Δ's verbatim.
pub fn sigma(model: &Model) -> Option<MigrationOutcome> {
    reindex_along(model, Pushforward::Sigma)
}

/// The Π pushforward (catherine-y95): the product over each target
/// row's fiber. Its payload (CORR-003) is the fiber product — one
/// anchor row per target position (the fiber's first section, or the
/// invented default row where the fiber is empty) plus one row per
/// further section, each carrying its components' cells. A product
/// over an EMPTY fiber is the terminal element, so Π INVENTS a default
/// row where no source row supplied one — the opposite failure of Δ
/// (which loses) and Σ (which duplicates or leaves empty). One
/// `invented_default_row` per empty fiber, naming the target row.
/// Single-preimage targets are inert: no collapse, no fibers, no
/// findings, and the payload is Δ's verbatim. Π deliberately does NOT
/// report totality claims ("every X has a Y") — those are
/// keys+dangling's job, and borrowing Π for them would be a right
/// answer for the wrong reason.
pub fn pi(model: &Model) -> Option<MigrationOutcome> {
    reindex_along(model, Pushforward::Pi)
}

/// One execution path for all three pushforwards: the transport is
/// shared — the shared findings (null drops, lost rows and cells) are
/// the Δ build's — and the target-side fiber enumeration plus the
/// payload construction are direction-conditional: Δ's reindex is
/// byte-identical with every pre-`--direction` invocation; Σ rebuilds
/// the collapsing targets' payload as the union, Π as the product
/// (CORR-003).
fn reindex_along(model: &Model, pushforward: Pushforward) -> Option<MigrationOutcome> {
    let map = model.schema_map.as_ref()?;
    let mut lost = Vec::new();
    enumerate_null_losses(map, model, &mut lost);
    let row_map = build_row_map(model, map, &mut lost);
    let instance = build_instance(
        model,
        map,
        Report {
            row_map: &row_map,
            lost: &mut lost,
        },
    );
    let delta = MigrationOutcome {
        instance,
        row_map,
        lost,
    };
    if let Pushforward::Sigma | Pushforward::Pi = pushforward {
        return Some(direction_outcome(model, map, delta, side_of(pushforward)));
    }
    Some(sort_lost(delta))
}

/// The Δ outcome with its lost-data report sorted — the engine's
/// deterministic enumeration order.
fn sort_lost(mut delta: MigrationOutcome) -> MigrationOutcome {
    delta.lost.sort();
    delta
}

/// The engine-side spelling of the runner's `--direction` as the
/// transport's `Side` — Δ has no target-side enumeration.
fn side_of(pushforward: Pushforward) -> Side {
    match pushforward {
        Pushforward::Sigma => Side::Sigma,
        Pushforward::Pi => Side::Pi,
        Pushforward::Delta => unreachable!("Δ has no target-side enumeration"),
    }
}

/// The Σ/Π tail of the shared transport: the direction's target-side
/// findings ride on the shared lost data, and the collapsing targets'
/// payload is rebuilt per the direction (CORR-003).
fn direction_outcome(
    model: &Model,
    map: &SchemaMap,
    mut delta: MigrationOutcome,
    side: Side,
) -> MigrationOutcome {
    delta.lost.extend(target_side_losses(map, model, side));
    sort_lost(direction_payload(model, map, delta, side))
}

/// The lost-data enumeration only (the `lost` field of [`reindex`]).
pub fn lost_data(model: &Model) -> Option<Vec<MigrationFinding>> {
    reindex(model).map(|outcome| outcome.lost)
}

/// The Δ∘Δ′ analysis: reindex the source along `forward`, then the
/// middle instance along `inverse`, and compare element-wise returns.
/// An analyzed element is a source `(object, row)` pair the forward map
/// keeps (a row Δ itself loses is already lost data, not a round-trip
/// element); its return is the source element the candidate inverse
/// yields for the pair's forward image. The smallest element whose
/// return is missing or differs — another object or another row — is
/// the offending element, and the proof names it with the sibling row
/// sharing its forward image. `None` = every kept element returns to
/// itself.
pub fn round_trip(
    source: &Model,
    forward: &SchemaMap,
    inverse: &SchemaMap,
) -> Option<NonInvertibilityProof> {
    let middle = reindex(source)?;
    let mut middle_model = Model::empty();
    middle_model.schema = forward.target.clone();
    middle_model.instance = middle.instance;
    middle_model.schema_map = Some(inverse.clone());
    let back = reindex(&middle_model)?;
    let scan = ProofScan {
        source,
        forward,
        inverse,
        back_row_map: &back.row_map,
    };
    collapse_proof(scan)
}
