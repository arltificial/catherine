//! Purpose: the CAA amendment-agreement fixture pair's negative controls
//! (bead `catherine-6j4`; the sheaf-software-survey meta census §6
//! smallest-executable-next-step, issue-review ALIGN-001) — the proof
//! that each kernel finding the pair produces is load-bearing, not a
//! fixture artifact.
//!
//! Responsibilities: strip one mechanism at a time from the committed
//! pair (`caa_916bis_observed.ct.json` against a mutated
//! `caa_916bis_citation.ct.json` copy) and assert the targeted finding
//! class goes silent: without the completeness declaration the absence
//! is gone; without the near-match the disagreement is gone and the
//! radius reads zero. The mutations are runtime copies of the parsed
//! fixture (tagged temp paths), so the committed pair stays the only
//! drift-bearing input.
//!
//! Rationale: the census's falsification discipline — "if it catches
//! none, the article was too clean" — runs in reverse here: each
//! control removes exactly one mechanism (the declaration, the drift)
//! and the corresponding finding must disappear while the other
//! mechanism's finding stays, proving independence. The corpus's
//! exact-agreement under-report is the finding the drift mechanism
//! carries. See `caa_amendment_agreement.rs` for the hand-checked
//! chain, the source rows, and the positive-case contract.

mod common;

use common::{code, parse_json, run, stdout};
use serde_json::{json, Value};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn observed() -> String {
    format!("{FIXTURES}/caa_916bis_observed.ct.json")
}

fn citation() -> String {
    format!("{FIXTURES}/caa_916bis_citation.ct.json")
}

/// One agree run over the pair (or a mutated citation): the exit code
/// and the parsed `--json` envelope — the controls' shared scaffolding,
/// so each control reads as its delta.
fn agree_envelope(a: &str, b: &str) -> (i32, Value) {
    let out = run(&["agree", a, b, "--json"]);
    let exit = code(&out);
    let envelope = parse_json(&stdout(&out), "agree envelope");
    (exit, envelope)
}

/// A mutated copy of the citation fixture at a hermetic temp path: one
/// mutation per call, applied to the parsed JSON so the pair's drift
/// stays the only edited cell. The tag keeps concurrent test threads
/// off each other's files.
fn mutated_citation(tag: &str, mutate: impl FnOnce(&mut Value)) -> String {
    let raw = std::fs::read_to_string(citation())
        .unwrap_or_else(|error| panic!("read citation fixture: {error}"));
    let mut value: Value = serde_json::from_str(&raw)
        .unwrap_or_else(|error| panic!("citation fixture parses: {error}"));
    mutate(&mut value);
    let path = std::env::temp_dir().join(format!(
        "catherine-6j4-{}-{tag}.ct.json",
        std::process::id()
    ));
    let text = serde_json::to_string(&value)
        .unwrap_or_else(|error| panic!("serialize mutated fixture: {error}"));
    std::fs::write(&path, text)
        .unwrap_or_else(|error| panic!("write mutated fixture {}: {error}", path.display()));
    path.display().to_string()
}

/// Negative control (the declaration mechanism): without the
/// completeness declaration the absence is silent — the disagreement
/// and the radius stay, the absence list does not.
#[test]
fn without_the_completeness_declaration_the_absence_is_silent() {
    let stripped = mutated_citation("no-declaration", |value| {
        value["instance"]
            .as_object_mut()
            .unwrap_or_else(|| panic!("instance is an object"))
            .remove("completeness");
    });
    let (exit, envelope) = agree_envelope(&observed(), &stripped);
    assert_eq!(exit, 3, "the disagreement still exits its class: {exit}");
    let expected = json!([{
        "entity": "AmendmentOperation",
        "key": "res34_2025_916bis",
        "arrow": "evidence_date",
        "value_a": "d20250626",
        "value_b": "d20250627"
    }]);
    assert_eq!(
        envelope["data"]["disagreements"], expected,
        "the drift witness is declaration-independent"
    );
    assert!(
        envelope["data"]["absences"].is_null(),
        "no declaration, no absence: {}",
        envelope["data"]
    );
}

/// Negative control (the near-match mechanism): with the citation's
/// date equalized to the landed edition date there is no disagreement
/// witness and the radius reads zero — the exact-agreement under-report
/// the census names. The absence stays: it needs the declaration, not
/// the drift.
#[test]
fn without_the_near_match_the_disagreement_and_radius_are_silent() {
    let equalized = mutated_citation("equal-date", |value| {
        let instance = value["instance"]
            .as_object_mut()
            .unwrap_or_else(|| panic!("instance is an object"));
        instance["tables"]["evidence_date"] = json!({"res34_2025_916bis": "d20250626"});
        instance["scales"]["evidence_date"] =
            json!({"divisor": 1000, "values": {"d20250626": 20250626}});
        instance["rows"]["Date"] = json!(["d20250626"]);
    });
    let (exit, envelope) = agree_envelope(&observed(), &equalized);
    assert_eq!(exit, 3, "the absence still exits its class: {exit}");
    assert_eq!(
        envelope["data"]["disagreements"],
        json!([]),
        "equal dates are silent: {}",
        envelope["data"]
    );
    assert_eq!(
        envelope["data"]["consistency_radius"],
        json!(0.0),
        "the graded channel reads zero"
    );
    assert!(
        envelope["data"]["radius_breakdown"].is_null(),
        "no distance, no breakdown: {}",
        envelope["data"]
    );
}
