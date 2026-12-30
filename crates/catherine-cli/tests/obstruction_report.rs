//! Purpose: the obstruction report's CLI contract (beads `catherine-gfp`,
//! design note `docs/design/obstruction-report-2026-12-30.md`) — the
//! `agree` runner aggregates its own disagreement witnesses into
//! named failed-gluing families, in both output modes, and the report
//! never gates the exit code.
//!
//! Responsibilities: the `--json` envelope's always-present
//! `data.obstructions` (families with entity, count, arrows, members);
//! the §5 human lines naming each family with its member count; the
//! empty law — zero conflicts render `[]` with exit 0; and the
//! deterministic ordering — families sorted by entity name, member
//! witnesses in their natural order, arrows deduplicated.
//!
//! Rationale: the families are a presentation over the witnesses, never
//! a second detection pass — the fixture pair's conflicts cluster on
//! `Amendment` (two signing_date witnesses) and `Date` (one next_date
//! witness), so the report names exactly those two families. Assertions
//! are structural; no snapshots.

mod common;

use common::{code, parse_json, run, stdout};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn fixture(name: &str) -> String {
    format!("{FIXTURES}/{name}")
}

#[test]
fn json_envelope_clusters_conflicts_into_named_families() {
    let out = run(&[
        "agree",
        &fixture("obstruction_agree_a.ct.json"),
        &fixture("obstruction_agree_b.ct.json"),
        "--json",
    ]);
    assert_eq!(code(&out), 3, "the witnesses still gate the exit code");
    let envelope = parse_json(&stdout(&out), "agree envelope");
    let families = envelope["data"]["obstructions"]
        .as_array()
        .expect("obstructions present");
    assert_eq!(families.len(), 2, "{families:?}");
    assert_eq!(
        families[0]["entity"], "Amendment",
        "families sort by entity"
    );
    assert_eq!(families[1]["entity"], "Date");
    let amendment = &families[0];
    assert_eq!(amendment["count"], 2);
    assert_eq!(amendment["members"].as_array().expect("members").len(), 2);
    assert_eq!(
        amendment["arrows"].as_array().expect("arrows"),
        &["signing_date"],
        "same-arrow witnesses dedup in the arrows list"
    );
    assert_eq!(
        amendment["members"][0]["key"], "a0",
        "members keep natural order"
    );
    let date = &families[1];
    assert_eq!(date["count"], 1);
    assert_eq!(date["arrows"].as_array().expect("arrows"), &["next_date"]);
}

#[test]
fn zero_conflicts_render_an_empty_report_with_exit_zero() {
    let out = run(&[
        "agree",
        &fixture("obstruction_agree_a.ct.json"),
        &fixture("obstruction_agree_c.ct.json"),
        "--json",
    ]);
    assert_eq!(code(&out), 0);
    let envelope = parse_json(&stdout(&out), "agree envelope");
    let families = envelope["data"]["obstructions"]
        .as_array()
        .expect("obstructions present even when empty");
    assert!(
        families.is_empty(),
        "empty conflict set is an empty report, not an error: {families:?}"
    );
}

#[test]
fn human_mode_names_each_family_with_its_member_count() {
    let out = run(&[
        "agree",
        &fixture("obstruction_agree_a.ct.json"),
        &fixture("obstruction_agree_b.ct.json"),
    ]);
    assert_eq!(code(&out), 3);
    let text = stdout(&out);
    assert!(
        text.contains("obstruction family Amendment: 2 witnesses across arrows signing_date"),
        "{text}"
    );
    assert!(
        text.contains("obstruction family Date: 1 witness across arrows next_date"),
        "{text}"
    );
}
