//! The Σ/Π pushforward pins (add-sigma-pi-migration, catherine-y95,
//! CORR-003): one invented default row per empty fiber (the terminal
//! element), Σ's payload as the union of the reached images, Π's
//! payload as the fiber product, and both collapsing to Δ without a
//! collapse. Split out of `migration.rs` under the size gate; no
//! behavior change.

use super::*;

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

// ── Σ/Π construct direction-specific instances (CORR-003) ───────────
// The pushforwards do not stop at the findings: Σ's payload IS the
// union — the target rows some source row delivers, each carrying the
// summed data of its fiber — and Π's payload IS the product — one row
// per section of each fiber, with the invented default row where the
// fiber is empty. Δ stays byte-identical; the findings stay exactly as
// pinned above.

/// The Σ fan-out document (the CLI fixture
/// `migrate_sigma_fanout.ct.json`, inlined): `Repo#0` reaches
/// `Config#0/#1/#2` through `pin1/pin2/pin3`, `Repo#1` reaches only
/// `Config#0`, and `Config#3` is reached by nothing.
const SIGMA_FANOUT_DOC: &str = r#"{
  "format_version": "1.6",
  "schema": {
    "objects": ["Config", "Repo"],
    "arrows": [{"name": "pin1", "src": "Repo", "tgt": "Config"},
               {"name": "pin2", "src": "Repo", "tgt": "Config"},
               {"name": "pin3", "src": "Repo", "tgt": "Config"}],
    "equations": []
  },
  "instance": {
    "rows": {"Config": ["c0", "c1", "c2", "c3"], "Repo": ["r0", "r1"]},
    "tables": {
      "pin1": {"r0": "c0", "r1": "c0"},
      "pin2": {"r0": "c1", "r1": "c0"},
      "pin3": {"r0": "c2", "r1": "c0"}
    }
  },
  "schema_map": {
    "target_schema": {
      "objects": ["Config"],
      "arrows": [{"name": "pin1", "src": "Config", "tgt": "Config"},
                 {"name": "pin2", "src": "Config", "tgt": "Config"},
                 {"name": "pin3", "src": "Config", "tgt": "Config"}],
      "equations": []
    },
    "objects": {"Config": "Config", "Repo": "Config"},
    "arrows": {"pin1": ["pin1"], "pin2": ["pin2"], "pin3": ["pin3"]}
  }
}"#;

fn config_rows(instance: &catherine_core::model::Instance) -> &Vec<RowId> {
    instance
        .rows
        .get(&Ident("Config".to_string()))
        .insist("the target carries Config")
}

#[test]
fn sigma_constructs_the_union_of_the_reached_images() {
    let model = parse(SIGMA_FANOUT_DOC).insist("fixture parses");
    let delta = reindex(&model).insist("the document declares a schema map");
    let sigma = sigma(&model).insist("the document declares a schema map");

    assert_eq!(
        config_rows(&delta.instance).len(),
        4,
        "Δ keeps every base row, delivered or not"
    );
    assert_eq!(
        config_rows(&sigma.instance),
        &vec![RowId(0), RowId(1), RowId(2)],
        "Σ's row set is the union of the reached images: Config#3, reached by nothing, is not in it (and is reported, as before)"
    );
    assert_ne!(
        sigma.row_map, delta.row_map,
        "Σ's correspondence is direction-specific, not Δ's"
    );
    assert_eq!(
        sigma.row_map[&Ident("Config".to_string())],
        BTreeMap::from([
            (RowId(0), RowId(0)),
            (RowId(1), RowId(0)),
            (RowId(2), RowId(2)),
        ]),
        "each kept row names its canonical (first reached) image"
    );
    // The union sums each fiber row into every target row it reaches:
    // Repo#0 fans out to #0/#1/#2, so its pin2 cell (c1) lands in all
    // three; Repo#1 lands only in #0 and wins the last write there.
    assert_eq!(
        sigma.instance.values[&Ident("pin1".to_string())],
        vec![Some(RowId(0)), Some(RowId(0)), Some(RowId(0))],
    );
    assert_eq!(
        sigma.instance.values[&Ident("pin2".to_string())],
        vec![Some(RowId(0)), Some(RowId(1)), Some(RowId(1))],
    );
    assert_eq!(
        sigma.instance.values[&Ident("pin3".to_string())],
        vec![Some(RowId(0)), Some(RowId(2)), Some(RowId(2))],
    );
    // The findings are exactly the pinned Σ pair, unchanged.
    assert_eq!(sigma.lost.len(), 2, "one undelivered row + one fan-out");
    assert!(matches!(
        sigma.lost[0].kind,
        MigrationFindingKind::UndeliveredTargetRow { ref row, .. } if row.0 == 3
    ));
    assert!(matches!(
        sigma.lost[1].kind,
        MigrationFindingKind::DuplicatedSourceRow { .. }
    ));
}

#[test]
fn pi_constructs_the_product_over_each_fiber() {
    let model = parse(SIGMA_FANOUT_DOC).insist("fixture parses");
    let delta = reindex(&model).insist("the document declares a schema map");
    let outcome = pi(&model).insist("the document declares a schema map");

    // Fibers: Config#0 ← {r0, r1} (two sections), Config#1 ← {r0},
    // Config#2 ← {r0}, Config#3 ← {} — the empty fiber's product is the
    // terminal element: the invented default row, carrying nothing.
    assert_eq!(
        config_rows(&outcome.instance),
        &vec![RowId(0), RowId(1), RowId(2), RowId(3), RowId(4)],
        "one anchor row per position (first section, or the invented default at the empty fiber) plus the second section of Config#0"
    );
    assert_ne!(
        outcome.row_map, delta.row_map,
        "Π's correspondence is direction-specific, not Δ's"
    );
    assert_eq!(
        outcome.row_map[&Ident("Config".to_string())],
        BTreeMap::from([
            (RowId(0), RowId(0)),
            (RowId(1), RowId(4)),
            (RowId(2), RowId(2)),
            (RowId(3), RowId(3)),
        ]),
        "the base rows anchor their positions; Repo#1's image is its own section"
    );
    // Each section carries its components' transported cells; the
    // invented default row invents nothing (every cell stays `None`).
    assert_eq!(
        outcome.instance.values[&Ident("pin1".to_string())],
        vec![
            Some(RowId(0)),
            Some(RowId(0)),
            Some(RowId(0)),
            None,
            Some(RowId(0))
        ],
    );
    assert_eq!(
        outcome.instance.values[&Ident("pin2".to_string())],
        vec![
            Some(RowId(1)),
            Some(RowId(1)),
            Some(RowId(1)),
            None,
            Some(RowId(0))
        ],
    );
    assert_eq!(
        outcome.instance.values[&Ident("pin3".to_string())],
        vec![
            Some(RowId(2)),
            Some(RowId(2)),
            Some(RowId(2)),
            None,
            Some(RowId(0))
        ],
    );
    // The findings are exactly the pinned Π invention, unchanged.
    assert_eq!(outcome.lost.len(), 1, "exactly one invented default row");
    assert!(matches!(
        outcome.lost[0].kind,
        MigrationFindingKind::InventedDefaultRow { ref row, .. } if row.0 == 3
    ));
}

/// Without a collapsing target there are no fibers, so Σ and Π are Δ:
/// same rows, same correspondence, same findings (their doc comments'
/// "single-preimage targets are inert" claim, executed).
#[test]
fn sigma_and_pi_are_delta_without_a_collapse() {
    let model = fixture("drop_object.ct.json");
    let delta = reindex(&model).insist("a total map reindexes");
    assert_eq!(sigma(&model), Some(delta.clone()), "Σ ≡ Δ with no collapse");
    assert_eq!(pi(&model), Some(delta), "Π ≡ Δ with no collapse");
}
