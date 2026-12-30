//! Purpose: the composition families' CLI contract (beads
//! `catherine-svn`, design note
//! `docs/design/composition-families-2026-12-30.md`) — the joint check's
//! already-emitted findings cluster into the same named failed-gluing
//! families gfp landed on the agree runner, and the merge surface's
//! UNKNOWN cells gain the same aggregate view in human mode.
//!
//! Responsibilities: `check a b --json` carries `data.obstructions`
//! skipped when empty; the two-family fixture yields exactly two named
//! families with counts matching the witness counts; the clean pair
//! omits the field with exit 0; human mode prints the family lines; and
//! the merge surface's cells cluster by their witness entity.
//!
//! Rationale: the families are a presentation over the witnesses, never
//! a second detection pass — the conflict pair's key violation anchors
//! on `Amendment` (the key's object) and the dangling cell on `Date`
//! (the arrow's source), so the report names exactly those two families.
//! Assertions are structural; no snapshots.

mod common;

use common::{code, parse_json, run, stdout};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn fixture(name: &str) -> String {
    format!("{FIXTURES}/{name}")
}

#[test]
fn json_envelope_clusters_check_findings_into_families() {
    let out = run(&[
        "check",
        &fixture("check_family_a.ct.json"),
        &fixture("check_family_b.ct.json"),
        "--json",
    ]);
    assert_eq!(code(&out), 3, "the findings still gate the exit code");
    let envelope = parse_json(&stdout(&out), "check envelope");
    let families = envelope["data"]["obstructions"]
        .as_array()
        .expect("obstructions present");
    assert_eq!(families.len(), 2, "{families:?}");
    assert_eq!(
        families[0]["entity"], "Amendment",
        "families sort by entity"
    );
    assert_eq!(families[0]["count"], 1);
    assert_eq!(
        families[0]["arrows"].as_array().expect("arrows"),
        &["signing_date"],
        "the key's declaration arrows are the family's arrows"
    );
    assert_eq!(families[0]["members"].as_array().expect("members").len(), 1);
    assert_eq!(families[1]["entity"], "Date");
    assert_eq!(
        families[1]["count"], 2,
        "both idempotence violations cluster on Date"
    );
    assert_eq!(
        families[1]["arrows"].as_array().expect("arrows"),
        &["next_date"],
        "the violated equation's path arrows are the family's arrows"
    );
}

#[test]
fn a_clean_pair_omits_obstructions_and_exits_zero() {
    let out = run(&[
        "check",
        &fixture("check_clean_a.ct.json"),
        &fixture("check_clean_b.ct.json"),
        "--json",
    ]);
    assert_eq!(code(&out), 0);
    let envelope = parse_json(&stdout(&out), "check envelope");
    assert!(
        envelope["data"].get("obstructions").is_none(),
        "the empty report is skipped, not an empty array: {envelope:?}"
    );
}

#[test]
fn human_mode_prints_each_family_with_its_counts() {
    let out = run(&[
        "check",
        &fixture("check_family_a.ct.json"),
        &fixture("check_family_b.ct.json"),
    ]);
    assert_eq!(code(&out), 3);
    let text = stdout(&out);
    assert!(
        text.contains("obstruction family Amendment: 1 witness across arrows signing_date"),
        "{text}"
    );
    assert!(
        text.contains("obstruction family Date: 2 witnesses across arrows next_date"),
        "{text}"
    );
}

#[test]
fn merge_cells_cluster_into_named_families() {
    let out = run(&[
        "merge",
        &fixture("merge/conflict_a.ct.json"),
        &fixture("merge/conflict_b.ct.json"),
    ]);
    assert_eq!(code(&out), 3, "the cells still gate the exit code");
    let text = stdout(&out);
    assert!(
        text.contains("obstruction family f: 1 unresolved merge cell"),
        "{text}"
    );
}
