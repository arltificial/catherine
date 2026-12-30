//! Purpose: the consistency radius's measurement controls (beads
//! `catherine-s3t`, design note
//! `docs/design/consistency-radius-2026-12-30.md`): the graded channel
//! is the declared value map and nothing else — near-matches read
//! graded distance under side A's divisor, every non-graded shape
//! (undeclared arrow, unmapped spelling, dangling cell) reads discrete
//! one, nothing compared is undefined never zero, and the pseudometric
//! edge (zero distance on a string mismatch) coexists with the witness.
//!
//! Responsibilities: parse real 1.11 documents through the real parser,
//! call [`catherine_analysis::radius::radius`] and
//! [`catherine_analysis::agree::agree`] across a table of (side A,
//! side B, expected) rows, and assert structurally — aggregate value,
//! argmax field, breakdown contents, witness count. Never snapshots.
//!
//! Rationale: the radius is a measurement beside the witnesses, never a
//! gate — the disagree-yet-zero-distance control pins exactly that
//! division of labor, and the divisor row pins the documented
//! scale-resolution asymmetry. The kernel declares numbers, it never
//! parses them: every graded spelling is a key of the declared map. Two
//! tables, one per law half; every row spells its own instance so no
//! two controls share a scaffold.

use catherine_analysis::agree::agree;
use catherine_analysis::radius::radius;
use catherine_core::model::{Ident, Model};
use catherine_core::parse::{parse_with_rows, RowNames};
use serde_json::{json, Value};

fn ident(name: &str) -> Ident {
    Ident(name.to_string())
}

/// Parse one document with its presentation names. The unwrap budget
/// lives here, once.
fn side(minor: &str, instance: Value) -> (Model, RowNames) {
    let document = json!({
        "format_version": minor,
        "schema": {
            "objects": ["event", "day"],
            "arrows": [{"name": "happens_on", "src": "event", "tgt": "day"}],
            "equations": []
        },
        "instance": instance
    });
    parse_with_rows(&document.to_string()).expect("the document parses")
}

/// One row's expected shape: aggregate value, per-field breakdown,
/// argmax field, and the agreement witness count alongside.
#[derive(Clone)]
struct Expected {
    value: Option<f64>,
    breakdown: Vec<(Ident, f64)>,
    max_field: Option<Ident>,
    witnesses: usize,
}

/// The graded half of the law: when both spellings are mapped the
/// distance is the mapped difference over side A's divisor.
#[test]
fn graded_distances_follow_the_declared_map() {
    let cases: Vec<(&str, Value, Value, Expected)> = vec![
        (
            "near match is graded under the declared scale",
            json!({"rows": {"event": ["e1"], "day": ["d20261215", "d20261216"]}, "tables": {"happens_on": {"e1": "d20261215"}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261215": 20261215, "d20261216": 20261216}}}}),
            json!({"rows": {"event": ["e1"], "day": ["d20261216"]}, "tables": {"happens_on": {"e1": "d20261216"}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261216": 20261216}}}}),
            Expected {
                value: Some(0.001),
                breakdown: vec![(ident("happens_on"), 0.001)],
                max_field: Some(ident("happens_on")),
                witnesses: 1,
            },
        ),
        (
            "identical spellings sweep clean",
            json!({"rows": {"event": ["e1"], "day": ["d20261215", "d20261216"]}, "tables": {"happens_on": {"e1": "d20261215"}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261215": 20261215, "d20261216": 20261216}}}}),
            json!({"rows": {"event": ["e1"], "day": ["d20261215", "d20261216"]}, "tables": {"happens_on": {"e1": "d20261215"}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261215": 20261215, "d20261216": 20261216}}}}),
            Expected {
                value: Some(0.0),
                breakdown: vec![],
                max_field: None,
                witnesses: 0,
            },
        ),
        (
            "side A's divisor wins when both declare",
            json!({"rows": {"event": ["e1"], "day": ["d20261215", "d20261216"]}, "tables": {"happens_on": {"e1": "d20261215"}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261215": 20261215, "d20261216": 20261216}}}}),
            json!({"rows": {"event": ["e1"], "day": ["d20261216"]}, "tables": {"happens_on": {"e1": "d20261216"}}, "scales": {"happens_on": {"divisor": 1, "values": {"d20261216": 20261216}}}}),
            Expected {
                value: Some(0.001),
                breakdown: vec![(ident("happens_on"), 0.001)],
                max_field: Some(ident("happens_on")),
                witnesses: 1,
            },
        ),
    ];
    for (name, a_instance, b_instance, expected) in &cases {
        let (a, names_a) = side("1.11", a_instance.clone());
        let (b, names_b) = side("1.11", b_instance.clone());
        let measured = radius(&a, &b, &names_a, &names_b);
        assert_eq!(measured.value, expected.value, "{name}");
        assert_eq!(measured.breakdown, expected.breakdown, "{name}");
        assert_eq!(measured.max_field, expected.max_field, "{name}");
        assert_eq!(
            agree(&a, &b, &names_a, &names_b).len(),
            expected.witnesses,
            "{name}"
        );
    }
}

/// The pseudometric edge: distinct spellings mapped to one number
/// contribute zero distance while their witness still fires — the
/// radius measures, it never smooths.
#[test]
fn numerically_equal_spellings_distance_zero_with_the_witness_firing() {
    let map = json!({"divisor": 1, "values": {"d01000": 1000, "d1000": 1000}});
    let (a, names_a) = side(
        "1.11",
        json!({"rows": {"event": ["e1"], "day": ["d01000"]}, "tables": {"happens_on": {"e1": "d01000"}}, "scales": {"happens_on": map}}),
    );
    let (b, names_b) = side(
        "1.11",
        json!({"rows": {"event": ["e1"], "day": ["d1000"]}, "tables": {"happens_on": {"e1": "d1000"}}, "scales": {"happens_on": map}}),
    );
    let measured = radius(&a, &b, &names_a, &names_b);
    assert_eq!(
        measured.value,
        Some(0.0),
        "distinct spellings, one mapped number: zero distance"
    );
    assert!(measured.breakdown.is_empty());
    assert_eq!(
        agree(&a, &b, &names_a, &names_b).len(),
        1,
        "the witness still fires — the radius measures, it never smooths"
    );
}

/// The non-graded half of the law: whatever the measurement meets that
/// the declared map does not grade reads discrete `1`; nothing compared
/// is undefined — never a silent zero. A one-sided declaration is still
/// a graded attempt through the declaring side's map, so the undeclared
/// control leaves both sides without scales.
#[test]
fn non_graded_shapes_read_discrete_one() {
    let one = Expected {
        value: Some(1.0),
        breakdown: vec![(ident("happens_on"), 1.0)],
        max_field: Some(ident("happens_on")),
        witnesses: 1,
    };
    let cases: Vec<(&str, Value, Value, Expected)> = vec![
        (
            "undeclared arrow falls back to discrete",
            json!({"rows": {"event": ["e1"], "day": ["d20261215", "d20261216"]}, "tables": {"happens_on": {"e1": "d20261215"}}, "scales": {}}),
            json!({"rows": {"event": ["e1"], "day": ["d20261216"]}, "tables": {"happens_on": {"e1": "d20261216"}}, "scales": {}}),
            one.clone(),
        ),
        (
            "unmapped spelling falls back to discrete",
            json!({"rows": {"event": ["e1"], "day": ["d20261215", "d20261216", "unmapped_day"]}, "tables": {"happens_on": {"e1": "unmapped_day"}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261215": 20261215, "d20261216": 20261216}}}}),
            json!({"rows": {"event": ["e1"], "day": ["d20261216"]}, "tables": {"happens_on": {"e1": "d20261216"}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261216": 20261216}}}}),
            one.clone(),
        ),
        (
            "dangling cell reads discrete one",
            json!({"rows": {"event": ["e1"], "day": ["d20261215", "d20261216"]}, "tables": {"happens_on": {"e1": null}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261215": 20261215, "d20261216": 20261216}}}}),
            json!({"rows": {"event": ["e1"], "day": ["d20261216"]}, "tables": {"happens_on": {"e1": "d20261216"}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261216": 20261216}}}}),
            one,
        ),
        (
            "nothing compared is undefined never zero",
            json!({"rows": {"event": ["e1"], "day": ["d20261215", "d20261216"]}, "tables": {"happens_on": {"e1": "d20261215"}}, "scales": {"happens_on": {"divisor": 1000, "values": {"d20261215": 20261215, "d20261216": 20261216}}}}),
            json!({"rows": {"event": [], "day": []}, "tables": {}, "scales": {"happens_on": {"divisor": 1000, "values": {}}}}),
            Expected {
                value: None,
                breakdown: vec![],
                max_field: None,
                witnesses: 0,
            },
        ),
    ];
    for (name, a_instance, b_instance, expected) in &cases {
        let (a, names_a) = side("1.11", a_instance.clone());
        let (b, names_b) = side("1.11", b_instance.clone());
        let measured = radius(&a, &b, &names_a, &names_b);
        assert_eq!(measured.value, expected.value, "{name}");
        assert_eq!(measured.breakdown, expected.breakdown, "{name}");
        assert_eq!(measured.max_field, expected.max_field, "{name}");
        assert_eq!(
            agree(&a, &b, &names_a, &names_b).len(),
            expected.witnesses,
            "{name}"
        );
    }
}
