//! Purpose: declarative-key execution (format 1.3, openspec change
//! `add-declarative-keys`): every declared key is checked as an
//! injectivity claim over its object's rows, with one `violation` finding
//! per colliding unordered pair and the `KeyWitness` naming the key's
//! canonical index and both rows.
//!
//! Responsibilities: pin the kernel-checks scenarios (collision witness,
//! three-way collision as three pairs, dangling-cell exclusion, clean-key
//! silence), the accepted/proposed label split, the exact key-witness
//! JSON, and the equation-witness JSON's byte-identity under the new
//! untagged union.
//!
//! Rationale: silence after evaluation is real success, not an
//! unevaluated declaration; a row with an unresolved cell is already
//! reported by its own dangling finding and never double-reported as a
//! collision (design Decision 4). The label carries the weight — accepted
//! keys execute, proposed keys hypothesize — while the kind stays one of
//! the five.

use catherine_core::checks::check;
use catherine_core::findings::{
    DanglingWitness, EpistemicLabel, EquationWitness, Finding, FindingKind, KeyWitness,
    ViolationWitness,
};
use catherine_core::instance::TypedInstance;
use catherine_core::model::{Ident, RowId};
use catherine_core::parse::parse;

/// A 1.3 document over `capture` (three rows) and `value` (two rows), the
/// key section and tables spliced in per test.
const DOC: &str = r#"{
  "format_version": "1.3",
  "schema": {
    "objects": ["capture", "value"],
    "arrows": [
      {"name": "capture_source", "src": "capture", "tgt": "value"},
      {"name": "capture_edition", "src": "capture", "tgt": "value"}
    ],
    "equations": [],
    "keys": [__KEYS__]
  },
  "instance": {
    "rows": {"capture": ["c1", "c2", "c3"], "value": ["v1", "v2"]},
    "tables": {
      "capture_source": {__SOURCE__},
      "capture_edition": {__EDITION__}
    }
  }
}"#;

const ACCEPTED: &str = r#"{"object": "capture", "arrows": ["capture_source", "capture_edition"], "status": "accepted"}"#;
const PROPOSED: &str = r#"{"object": "capture", "arrows": ["capture_source", "capture_edition"], "status": "proposed"}"#;

fn document(drawn: (&str, &str, &str)) -> String {
    let (keys, source, edition) = drawn;
    DOC.replace("__KEYS__", keys)
        .replace("__SOURCE__", source)
        .replace("__EDITION__", edition)
}

/// Parse → build → check, the kernel's one pipeline.
fn findings(drawn: (&str, &str, &str)) -> Vec<Finding> {
    let (keys, source, edition) = drawn;
    let text = document((keys, source, edition));
    let model = parse(&text).expect("the fixture parses");
    let built = TypedInstance::build(&model.schema, &model.instance);
    check(&model.schema, &built)
}

/// The colliding pair's tables: `c1` and `c2` agree on both key arrows,
/// `c3` differs.
const COLLIDING: &str = r#""c1": "v1", "c2": "v1", "c3": "v2""#;

/// A key violation finding with the given label and rows.
fn key_finding(label: EpistemicLabel, rows: [usize; 2]) -> Finding {
    Finding {
        label,
        kind: FindingKind::Violation(ViolationWitness::Key(KeyWitness {
            key: 0,
            rows: [RowId(rows[0]), RowId(rows[1])],
        })),
    }
}

/// Scenario "Colliding tuple carries its witness": exactly one executed
/// violation for the pair, naming key 0 and both rows ascending.
#[test]
fn colliding_tuple_carries_its_witness() {
    let findings = findings((ACCEPTED, COLLIDING, COLLIDING));
    assert_eq!(
        findings,
        vec![key_finding(EpistemicLabel::Executed, [0, 1])]
    );
    for f in &findings {
        assert_eq!(
            f.label,
            EpistemicLabel::Executed,
            "a colliding pair is an executed violation"
        );
    }
    assert_eq!(findings.len(), 1, "one finding per colliding pair");
}

/// Scenario "Three-way collision is three pairs": each unordered pair is
/// its own demonstrated failure, in the taxonomy's canonical order.
#[test]
fn three_way_collision_is_three_pairs() {
    let all_equal = r#""c1": "v1", "c2": "v1", "c3": "v1""#;
    let findings = findings((ACCEPTED, all_equal, all_equal));
    assert_eq!(
        findings,
        vec![
            key_finding(EpistemicLabel::Executed, [0, 1]),
            key_finding(EpistemicLabel::Executed, [0, 2]),
            key_finding(EpistemicLabel::Executed, [1, 2]),
        ],
        "one finding per unordered pair, rows ascending"
    );
    assert!(
        findings.windows(2).all(|w| w[0] < w[1]),
        "the three pairs are ordered by row"
    );
    let pair_count = findings.len();
    assert_eq!(pair_count, 3, "one finding per unordered pair");
}

/// A 1.3 document over `capture` (12 rows) and `value` (11 rows), the
/// pair-pair scan's row-count edge: ids are dense in sorted-name order,
/// so `c10..c12` sort before `c2..c9` (`parse::row_ids`, design
/// Decision 4) and tuple sort order follows the targets' sorted ids.
const WIDE: &str = r#"{
  "format_version": "1.3",
  "schema": {
    "objects": ["capture", "value"],
    "arrows": [{"name": "capture_source", "src": "capture", "tgt": "value"}],
    "equations": [],
    "keys": [{"object": "capture", "arrows": ["capture_source"], "status": "accepted"}]
  },
  "instance": {
    "rows": {
      "capture": ["c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9", "c10", "c11", "c12"],
      "value": ["v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11"]
    },
    "tables": {
      "capture_source": {
        "c1": "v11", "c2": "v11", "c3": "v1", "c4": "v2", "c5": "v3",
        "c6": "v4", "c7": "v5", "c8": "v6", "c9": "v7", "c10": "v8",
        "c11": "v9", "c12": "v10"
      }
    }
  }
}"#;

/// Scenario "A wide key's collision inside the scan window is reported":
/// the repeated `v11` tuple sorts to slots 2 and 3 of the group table —
/// within the verification cap's 8-slot window — and fires as one
/// executed violation naming the pair's sorted ids, `c1` = 0 and
/// `c2` = 4.
#[test]
fn wide_key_collision_inside_the_window_is_reported() -> Result<(), Box<dyn std::error::Error>> {
    let model = parse(WIDE)?;
    let built = TypedInstance::build(&model.schema, &model.instance);
    assert_eq!(
        check(&model.schema, &built),
        vec![key_finding(EpistemicLabel::Executed, [0, 4])],
        "the repeated tuple is one executed violation, wherever it sorts"
    );
    Ok(())
}

/// Scenario "A collision past the scan window is still reported": the
/// gh-1 shape — one repeated tuple plus 10 singletons, the pair's target
/// sorted last among the key's targets — puts the pair at slots 10 and
/// 11 of the tuple-sorted group table, beyond the 8-slot verification
/// cap the pair scan was bounded by (gh-1 / catherine-55o).
const BEYOND: &str = r#"{
  "format_version": "1.3",
  "schema": {
    "objects": ["capture", "value"],
    "arrows": [{"name": "capture_source", "src": "capture", "tgt": "value"}],
    "equations": [],
    "keys": [{"object": "capture", "arrows": ["capture_source"], "status": "accepted"}]
  },
  "instance": {
    "rows": {
      "capture": ["c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9", "c10", "c11", "c12"],
      "value": ["t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8", "t9", "t10", "zz"]
    },
    "tables": {
      "capture_source": {
        "c1": "t1", "c2": "t2", "c3": "t3", "c4": "t4", "c5": "t5",
        "c6": "t6", "c7": "t7", "c8": "t8", "c9": "t9", "c12": "t10",
        "c10": "zz", "c11": "zz"
      }
    }
  }
}"#;

#[test]
fn collision_beyond_the_scan_window_is_reported() -> Result<(), Box<dyn std::error::Error>> {
    let model = parse(BEYOND)?;
    let built = TypedInstance::build(&model.schema, &model.instance);
    assert_eq!(
        check(&model.schema, &built),
        vec![key_finding(EpistemicLabel::Executed, [1, 2])],
        "the pair's sorted ids are `c10` = 1 and `c11` = 2"
    );
    Ok(())
}

/// Scenario "Dangling key cell is not a collision": the unresolved cell
/// is reported by its dangling finding only; the row never participates.
#[test]
fn dangling_key_cell_is_not_a_collision() {
    // c1's `capture_source` cell is absent (dangling); the edition cell is
    // resolved, so exactly one dangling finding exists. c2 and c3 differ.
    let findings = findings((
        ACCEPTED,
        r#""c2": "v1", "c3": "v2""#,
        r#""c1": "v1", "c2": "v1", "c3": "v2""#,
    ));
    assert_eq!(
        findings,
        vec![Finding {
            label: EpistemicLabel::Executed,
            kind: FindingKind::Dangling(DanglingWitness {
                arrow: Ident("capture_source".to_string()),
                src: RowId(0),
            }),
        }],
        "the dangling cell is reported once and never as a key collision"
    );
    let nonempty = !findings.is_empty();
    assert!(nonempty, "the dangling cell is still reported");
}

/// Scenario "Clean key emits nothing": distinct tuples yield silence.
#[test]
fn clean_key_emits_nothing() {
    let findings = findings((
        ACCEPTED,
        r#""c1": "v1", "c2": "v2", "c3": "v1""#,
        r#""c1": "v1", "c2": "v1", "c3": "v2""#,
    ));
    assert!(findings.is_empty(), "a clean key emits no finding");
}

/// A proposed key's collision is a question: the same witness, labeled
/// `hypothesized`.
#[test]
fn proposed_key_collision_is_hypothesized() {
    let findings = findings((PROPOSED, COLLIDING, COLLIDING));
    assert_eq!(
        findings,
        vec![key_finding(EpistemicLabel::Hypothesized, [0, 1])]
    );
    assert!(
        findings
            .iter()
            .all(|f| f.label == EpistemicLabel::Hypothesized),
        "a proposed key's collision is never executed"
    );
}

/// The key witness's pinned JSON: `{"key": n, "rows": [lo, hi]}` under
/// the untagged union, distinguishable from an equation witness without
/// consulting the schema; serde round-trips are lossless.
#[test]
fn key_violation_carries_its_rows() {
    let findings = findings((ACCEPTED, COLLIDING, COLLIDING));
    let text = serde_json::to_string(&findings).expect("findings serialize");
    assert_eq!(
        text,
        r#"[{"label":"executed","kind":"violation","witness":{"key":0,"rows":[0,1]}}]"#
    );
    let back: Vec<Finding> = serde_json::from_str(&text).expect("findings deserialize");
    assert_eq!(back, findings);
    assert_eq!(back.len(), 1, "the witness names exactly one pair");
}

/// The equation-witness encoding is unchanged by the untagged union: the
/// serialized bytes are exactly the pre-key shape.
#[test]
fn equation_violation_json_is_unchanged() {
    let finding = Finding {
        label: EpistemicLabel::Executed,
        kind: FindingKind::Violation(ViolationWitness::Equation(EquationWitness {
            equation: 0,
            row: RowId(1),
            lhs: RowId(2),
            rhs: RowId(3),
        })),
    };
    let text = serde_json::to_string(&finding).expect("finding serializes");
    assert_eq!(
        text,
        r#"{"label":"executed","kind":"violation","witness":{"equation":0,"row":1,"lhs":2,"rhs":3}}"#
    );
    let back: Finding = serde_json::from_str(&text).expect("finding deserializes");
    assert_eq!(back, finding);
    assert_eq!(back.label, EpistemicLabel::Executed, "the label survives");
}
