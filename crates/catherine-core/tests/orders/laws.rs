//! The closure laws of a declared order (format 1.8): extensiveness and
//! monotonicity each name their offending rows with an executed witness,
//! the lawful closure is silent, and a PROPOSED order reports the same
//! non-extensive closure as a question, not a failure.

use catherine_core::checks::check;
use catherine_core::findings::{
    EpistemicLabel, Finding, FindingKind, OrderWitness, ViolationWitness,
};
use catherine_core::instance::TypedInstance;
use catherine_core::model::{Ident, RowId};

use super::parsed;

fn ident(name: &str) -> Ident {
    Ident(name.to_string())
}

fn extensive_finding((row, predicate, image): (usize, &[&str], usize)) -> Finding {
    Finding {
        label: EpistemicLabel::Executed,
        kind: FindingKind::Violation(ViolationWitness::Order(OrderWitness::Extensive {
            order: 0,
            closure: ident("cl"),
            row: RowId(row),
            predicate: predicate.iter().map(|a| ident(a)).collect(),
            image: RowId(image),
        })),
    }
}

fn monotone_finding(rows: [usize; 2], images: [usize; 2]) -> Finding {
    Finding {
        label: EpistemicLabel::Executed,
        kind: FindingKind::Violation(ViolationWitness::Order(OrderWitness::Monotone {
            order: 0,
            closure: ident("cl"),
            rows: rows.map(RowId),
            images: images.map(RowId),
        })),
    }
}

/// Scenario "Extensiveness names a non-closed row and the predicate it
/// loses": `c1` is NOT closed (`cl(c1) = c2`), satisfies the agreement
/// predicate `p = q`, and its image does not — one executed finding
/// naming `cl`, the row, the lost predicate, and both sides.
///
/// This fixture is also the guard against the weaker preservation
/// reading: the closure is idempotent and keeps the already-closed set
/// `{c2}` closed, and is still caught — extensiveness ranges over
/// every row (design Decision 3).
#[test]
fn extensiveness_fails_naming_the_row_and_the_lost_predicate() {
    let text = r#"{
  "format_version": "1.8",
  "schema": {
    "objects": ["S", "T"],
    "arrows": [
      {"name": "cl", "src": "S", "tgt": "S"},
      {"name": "p", "src": "S", "tgt": "T"},
      {"name": "q", "src": "S", "tgt": "T"}
    ],
    "equations": [
      {"lhs": ["cl", "cl"], "rhs": ["cl"], "rationale": "idempotent", "status": "accepted"}
    ],
    "orders": [
      {"object": "S", "closure": "cl", "predicates": [["p", "q"]], "status": "accepted"}
    ]
  },
  "instance": {
    "rows": {"S": ["c1", "c2"], "T": ["t0", "t1", "t2"]},
    "tables": {
      "cl": {"c1": "c2", "c2": "c2"},
      "p": {"c1": "t0", "c2": "t1"},
      "q": {"c1": "t0", "c2": "t2"}
    }
  }
}"#;
    let model = parsed(text);
    let built = TypedInstance::build(&model.schema, &model.instance);
    let findings = check(&model.schema, &built);
    assert_eq!(
        findings,
        vec![extensive_finding((0, &["p", "q"], 1))],
        "the non-closed row c1 loses the predicate [p, q]; c2 (already closed) stays closed"
    );
}

/// Scenario "Monotonicity names the unordered pair": the family's two
/// agreement predicates make `m0 ≤ m2` and `m0 ≤ m3` hold, but their
/// images under the (idempotent, extensive) closure are unordered —
/// one executed finding per failing pair, naming the pair and both
/// images.
#[test]
fn monotonicity_fails_naming_the_pair_and_both_images() {
    let text = r#"{
  "format_version": "1.8",
  "schema": {
    "objects": ["S", "T"],
    "arrows": [
      {"name": "cl", "src": "S", "tgt": "S"},
      {"name": "p", "src": "S", "tgt": "T"},
      {"name": "q", "src": "S", "tgt": "T"},
      {"name": "r", "src": "S", "tgt": "T"},
      {"name": "s", "src": "S", "tgt": "T"}
    ],
    "equations": [
      {"lhs": ["cl", "cl"], "rhs": ["cl"], "rationale": "idempotent", "status": "accepted"}
    ],
    "orders": [
      {"object": "S", "closure": "cl", "predicates": [["p", "q"], ["r", "s"]], "status": "accepted"}
    ]
  },
  "instance": {
    "rows": {"S": ["m0", "m1", "m2", "m3"], "T": ["t0", "t1", "t2"]},
    "tables": {
      "cl": {"m0": "m1", "m1": "m1", "m2": "m3", "m3": "m3"},
      "p": {"m0": "t0", "m1": "t0", "m2": "t0", "m3": "t0"},
      "q": {"m0": "t1", "m1": "t0", "m2": "t0", "m3": "t0"},
      "r": {"m0": "t0", "m1": "t1", "m2": "t0", "m3": "t1"},
      "s": {"m0": "t1", "m1": "t1", "m2": "t1", "m3": "t2"}
    }
  }
}"#;
    let model = parsed(text);
    let built = TypedInstance::build(&model.schema, &model.instance);
    let findings = check(&model.schema, &built);
    // Dense ids: m0=0, m1=1, m2=2, m3=3 (sorted row-name order).
    assert_eq!(
        findings,
        vec![
            monotone_finding([0, 2], [1, 3]),
            monotone_finding([0, 3], [1, 3]),
        ],
        "the images m1 = cl(m0) and m3 = cl(m2) are unordered: [r, s] holds at m1 but not at m3"
    );
}

/// Scenario "A lawful closure exits 0": the identity closure over the
/// same order is idempotent (the equation holds), extensive, and
/// monotone — the run emits no finding at all.
#[test]
fn lawful_closure_is_silent() {
    let text = r#"{
  "format_version": "1.8",
  "schema": {
    "objects": ["S", "T"],
    "arrows": [
      {"name": "cl", "src": "S", "tgt": "S"},
      {"name": "p", "src": "S", "tgt": "T"},
      {"name": "q", "src": "S", "tgt": "T"}
    ],
    "equations": [
      {"lhs": ["cl", "cl"], "rhs": ["cl"], "rationale": "idempotent", "status": "accepted"}
    ],
    "orders": [
      {"object": "S", "closure": "cl", "predicates": [["p", "q"]], "status": "accepted"}
    ]
  },
  "instance": {
    "rows": {"S": ["c1", "c2"], "T": ["t0", "t1", "t2"]},
    "tables": {
      "cl": {"c1": "c1", "c2": "c2"},
      "p": {"c1": "t0", "c2": "t1"},
      "q": {"c1": "t0", "c2": "t2"}
    }
  }
}"#;
    let model = parsed(text);
    let built = TypedInstance::build(&model.schema, &model.instance);
    assert!(
        check(&model.schema, &built).is_empty(),
        "the lawful closure emits no finding: silence after evaluation is real success"
    );
}

/// The weaker-preservation guard, isolated: the same non-extensive
/// closure with a PROPOSED order is reported as a question, not an
/// executed failure (the one label rule, verbatim).
#[test]
fn proposed_order_findings_are_hypothesized() {
    let text = r#"{
  "format_version": "1.8",
  "schema": {
    "objects": ["S", "T"],
    "arrows": [
      {"name": "cl", "src": "S", "tgt": "S"},
      {"name": "p", "src": "S", "tgt": "T"},
      {"name": "q", "src": "S", "tgt": "T"}
    ],
    "equations": [
      {"lhs": ["cl", "cl"], "rhs": ["cl"], "rationale": "idempotent", "status": "accepted"}
    ],
    "orders": [
      {"object": "S", "closure": "cl", "predicates": [["p", "q"]], "status": "proposed"}
    ]
  },
  "instance": {
    "rows": {"S": ["c1", "c2"], "T": ["t0", "t1", "t2"]},
    "tables": {
      "cl": {"c1": "c2", "c2": "c2"},
      "p": {"c1": "t0", "c2": "t1"},
      "q": {"c1": "t0", "c2": "t2"}
    }
  }
}"#;
    let model = parsed(text);
    let built = TypedInstance::build(&model.schema, &model.instance);
    let findings = check(&model.schema, &built);
    assert_eq!(findings.len(), 1, "the same witness, one label apart");
    assert_eq!(findings[0].label, EpistemicLabel::Hypothesized);
}
