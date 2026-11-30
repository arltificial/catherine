//! Purpose: the Δ reindex behavioral contract (beads `catherine-alr`
//! phase B — the committed RED fixtures' README-documented expectations,
//! executed: lost data is enumerated row-by-row/cell-by-cell with
//! witnesses (including a pullback support arrow the map drops), the
//! reindex invents nothing, and the collapsing round-trip proves
//! non-invertibility by naming the offending `(object, row)` element and
//! the sibling sharing its forward image.

use catherine_core::findings::EpistemicLabel;
use catherine_core::migrate::{
    lost_data, pi, reindex, round_trip, MigrationFinding, MigrationFindingKind,
};
use catherine_core::model::{Ident, Model, Path, RowId, Schema, SchemaMap};
use catherine_core::parse::parse;
use std::collections::BTreeMap;

mod common;

use common::Insist;

const MIGRATION_FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/migration/");

fn fixture(name: &str) -> Model {
    let text =
        std::fs::read_to_string(format!("{MIGRATION_FIXTURES}{name}")).insist("fixture readable");
    parse(&text).insist("fixture parses (its schema map is total)")
}

/// A total map over `schema` into `target` by identity on every declared
/// name (the shape a "straight back" candidate inverse takes).
fn identity_map(schema: &Schema, target: &Schema) -> SchemaMap {
    let mut objects: BTreeMap<Ident, Option<Ident>> = BTreeMap::new();
    for name in schema.objects.keys() {
        objects.insert(name.clone(), Some(name.clone()));
    }
    let mut arrows: BTreeMap<Ident, Option<Path>> = BTreeMap::new();
    for name in schema.arrows.keys() {
        arrows.insert(name.clone(), Some(Path(vec![name.clone()])));
    }
    SchemaMap {
        target: target.clone(),
        objects,
        arrows,
    }
}

/// A source model declaring a pullback square (`P` over legs `p1`/`p2`
/// and cospan `f`/`g`) whose map drops the support arrow `p1` with valued
/// cells: the square's leg does not vanish silently — every valued cell is
/// a lost-cell witness.
const DROPPED_PULLBACK_LEG_DOC: &str = r#"{
  "format_version": "1.6",
  "schema": {
    "objects": ["A", "B", "C", "P"],
    "arrows": [{"name": "f", "src": "A", "tgt": "C"},
               {"name": "g", "src": "B", "tgt": "C"},
               {"name": "p1", "src": "P", "tgt": "A"},
               {"name": "p2", "src": "P", "tgt": "B"}],
    "equations": [],
    "pullbacks": [
      {"apex": "P", "legs": ["p1", "p2"], "cospan": ["f", "g"], "status": "accepted"}
    ]
  },
  "instance": {
    "rows": {"A": ["a0"], "B": ["b0"], "C": ["c0"], "P": ["_0", "_1"]},
    "tables": {
      "f": {"a0": "c0"},
      "g": {"b0": "c0"},
      "p1": {"_0": "a0", "_1": "a0"},
      "p2": {"_0": "b0", "_1": "b0"}
    }
  },
  "schema_map": {
    "target_schema": {
      "objects": ["A", "B", "C", "P"],
      "arrows": [{"name": "f", "src": "A", "tgt": "C"},
                 {"name": "g", "src": "B", "tgt": "C"},
                 {"name": "p2", "src": "P", "tgt": "B"}],
      "equations": []
    },
    "objects": {"A": "A", "B": "B", "C": "C", "P": "P"},
    "arrows": {"f": ["f"], "g": ["g"], "p1": null, "p2": ["p2"]}
  }
}"#;

#[test]
fn drop_object_enumerates_one_lost_data_finding_per_dropped_row() {
    let model = fixture("drop_object.ct.json");
    let findings = lost_data(&model).insist("the map drops data, so losses exist");
    assert_eq!(
        findings.len(),
        6,
        "every dropped element is named loudly: 3 Scratch rows + 3 valued scratch_note cells"
    );
    let mut dropped_rows: Vec<usize> = Vec::new();
    let mut lost_cells = 0;
    for finding in &findings {
        assert_eq!(
            finding.label,
            EpistemicLabel::Executed,
            "losses are executed facts"
        );
        match &finding.kind {
            MigrationFindingKind::LostRow { object, row } => {
                assert_eq!(object.0, "Scratch");
                dropped_rows.push(row.0);
            }
            MigrationFindingKind::LostCell { arrow, .. } => {
                assert_eq!(
                    arrow.0, "scratch_note",
                    "the dropped arrow's valued cells are named"
                );
                lost_cells += 1;
            }
            MigrationFindingKind::Weakened { .. } => {
                panic!("a pure data drop emits no constraint-level finding")
            }
            MigrationFindingKind::UndeliveredTargetRow { .. }
            | MigrationFindingKind::DuplicatedSourceRow { .. } => {
                panic!("a Δ run emits no Σ target-side finding")
            }
            MigrationFindingKind::InventedDefaultRow { .. } => {
                panic!("a Δ run emits no Π invention finding")
            }
        }
    }
    dropped_rows.sort();
    assert_eq!(
        dropped_rows,
        vec![0, 1, 2],
        "each dropped row is named as a witness"
    );
    assert_eq!(
        lost_cells, 3,
        "each valued scratch_note cell is named as a witness"
    );
}

#[test]
fn field_narrowing_enumerates_one_lost_data_finding_per_valued_cell() {
    let model = fixture("field_narrowing.ct.json");
    let findings = lost_data(&model).insist("the map narrows a valued arrow away");
    assert_eq!(
        findings.len(),
        2,
        "one lost-data finding per valued annotation cell (2 cells)"
    );
    for finding in &findings {
        assert_eq!(
            finding.label,
            EpistemicLabel::Executed,
            "losses are executed facts"
        );
        let MigrationFindingKind::LostCell { arrow, .. } = &finding.kind else {
            panic!(
                "a narrowed arrow yields LostCell findings, got {:?}",
                finding.kind
            );
        };
        assert_eq!(arrow.0, "annotation");
    }
}

#[test]
fn dropping_a_pullback_support_arrow_enumerates_its_valued_cells() {
    let model = parse(DROPPED_PULLBACK_LEG_DOC).insist("the pullback source parses");
    assert_eq!(
        model.schema.pullbacks.len(),
        1,
        "the source declares the square whose leg is under test"
    );
    let findings = lost_data(&model).insist("the map drops the leg, so losses exist");
    let expected = vec![
        MigrationFinding {
            label: EpistemicLabel::Executed,
            kind: MigrationFindingKind::LostCell {
                arrow: Ident("p1".to_string()),
                row: RowId(0),
            },
        },
        MigrationFinding {
            label: EpistemicLabel::Executed,
            kind: MigrationFindingKind::LostCell {
                arrow: Ident("p1".to_string()),
                row: RowId(1),
            },
        },
    ];
    assert_eq!(
        findings, expected,
        "the dropped square's support arrow is loud: one finding per valued cell, never silent"
    );
}

#[test]
fn reindex_invents_nothing_and_carries_kept_rows_verbatim() {
    let model = fixture("drop_object.ct.json");
    let outcome = reindex(&model).insist("a total map reindexes");
    assert_eq!(
        outcome.instance.rows.get(&Ident("Doc".to_string())),
        model.instance.rows.get(&Ident("Doc".to_string())),
        "kept rows transfer verbatim"
    );
    assert!(
        !outcome
            .instance
            .rows
            .contains_key(&Ident("Scratch".to_string())),
        "the dropped object contributes no rows"
    );
    assert_eq!(outcome.instance.rows.len(), 1, "no invented target objects");
}

#[test]
fn the_collapsing_round_trip_proves_non_invertibility_with_the_offending_row() {
    let source = fixture("non_invertible_round_trip.ct.json");
    let forward = source
        .schema_map
        .clone()
        .insist("the fixture carries its forward map");
    let middle_schema = forward.target.clone();
    // The candidate inverse: Narrow straight back to the source shape —
    // the map that would have to recover both Wide rows from one Narrow
    // row, and provably cannot. (round_trip builds the middle model and
    // composes Δ′∘Δ — the inverse applied after the forward map.)
    let inverse = identity_map(&middle_schema, &source.schema);
    let proof = round_trip(&source, &forward, &inverse)
        .insist("two Wide rows collapse onto one Narrow row: not invertible");
    assert!(
        proof.detail.contains("not recoverable"),
        "the proof names the non-recovery: {}",
        proof.detail
    );
    assert_eq!(proof.object.0, "Wide");
    assert_eq!(proof.row.0, 0, "the smallest offending element is chosen");
    assert!(
        proof.detail.contains("rows 0 and 1 of Wide"),
        "the proof exhibits the collapsing sibling pair: {}",
        proof.detail
    );
    assert!(
        proof.detail.contains("returns Narrow row 0"),
        "the proof names the element the inverse yields instead: {}",
        proof.detail
    );
}

#[test]
fn an_identity_round_trip_over_a_kept_object_yields_no_proof() {
    let source = fixture("drop_object.ct.json");
    let forward = source
        .schema_map
        .clone()
        .insist("the fixture carries its forward map");
    // Δ keeps Doc unchanged; a straight-back identity inverse over the
    // middle schema returns every Doc row to itself. Scratch is out of
    // the analyzed scope — Δ already dropped it (lost data, not a
    // round-trip element).
    let inverse = identity_map(&forward.target, &source.schema);
    assert_eq!(
        round_trip(&source, &forward, &inverse),
        None,
        "an identity round-trip raises no non-invertibility proof"
    );
}

// ── Π pushforward (add-sigma-pi-migration task 2, catherine-y95) ─────
// The product over each collapsing target row's fiber: every empty
// fiber is the terminal element — the target carries a row no source
// row produced, named once per invented row.

/// A document whose map collapses `Config` and `Repo` into `Config`:
/// `Config#2` has no source row in its fiber (no Repo pins pin3 there),
/// so Π invents one default row and nothing else.
const PI_EMPTY_FIBER_DOC: &str = r#"{
  "format_version": "1.6",
  "schema": {
    "objects": ["Config", "Repo"],
    "arrows": [{"name": "pin", "src": "Repo", "tgt": "Config"}],
    "equations": []
  },
  "instance": {
    "rows": {"Config": ["c0", "c1", "c2"], "Repo": ["r0", "r1"]},
    "tables": {"pin": {"r0": "c0", "r1": "c1"}}
  },
  "schema_map": {
    "target_schema": {
      "objects": ["Config"],
      "arrows": [{"name": "pin", "src": "Config", "tgt": "Config"}],
      "equations": []
    },
    "objects": {"Config": "Config", "Repo": "Config"},
    "arrows": {"pin": ["pin"]}
  }
}"#;

#[test]
fn pi_reports_one_invented_default_row_per_empty_fiber() {
    let model = parse(PI_EMPTY_FIBER_DOC).insist("fixture parses");
    let outcome = pi(&model).insist("the document declares a schema map");
    let invented: Vec<_> = outcome
        .lost
        .iter()
        .filter(|f| matches!(f.kind, MigrationFindingKind::InventedDefaultRow { .. }))
        .collect();
    assert_eq!(invented.len(), 1, "exactly one invented default row");
    assert_eq!(invented[0].label, EpistemicLabel::Executed);
    match &invented[0].kind {
        MigrationFindingKind::InventedDefaultRow { object, row } => {
            assert_eq!(object.0, "Config");
            assert_eq!(row.0, 2, "the empty fiber's target row is named");
        }
        other => panic!("unexpected kind: {other:?}"),
    }
}

#[path = "migration/composition.rs"]
mod composition;
