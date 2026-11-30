//! The composition law (task 3, catherine-aci): two schema maps compose
//! against their declared composite when the pipeline agrees with it on
//! every row and cell; a divergent two-hop is a violation naming the
//! first differing `(object, row)`; the budget's scope is its own
//! (`unknown` is never clean); and maps whose shapes do not meet are
//! refused.

use catherine_core::migrate::{compose, ComposeOutcome};
use catherine_core::parse::parse;

use super::common::Insist;

#[test]
fn the_composition_law_agrees_when_the_pipeline_equals_the_composite() {
    // f: A->B, g: B->C, h: A->C, all collapsing to one object with one
    // identity arrow; the two routes must agree on every row and cell.
    let first = parse(AGREEING_F_DOC).insist("f parses");
    let second = parse(AGREEING_G_DOC).insist("g parses");
    let composite = parse(AGREEING_H_DOC).insist("h parses");
    assert_eq!(
        compose(&first, &second, &composite, 10_000),
        Ok(ComposeOutcome::Agree)
    );
}

#[test]
fn the_composition_law_catches_the_divergent_two_hop() {
    let first = parse(DIVERGENT_F_DOC).insist("f parses");
    let second = parse(AGREEING_G_DOC).insist("g parses");
    let composite = parse(DIVERGENT_H_DOC).insist("h parses");
    match compose(&first, &second, &composite, 10_000) {
        Ok(ComposeOutcome::Violation(d)) => {
            assert_eq!(d.object.0, "C", "the differing row's object");
            assert_eq!(d.row.0, 0, "the first differing row");
            assert_eq!(d.value_object.0, "C");
            assert!(d.two_hop.is_none(), "the two-hop lost the cell");
        }
        other => panic!("expected a violation, got {other:?}"),
    }
}

#[test]
fn budget_expiry_is_unknown_with_the_exact_scope() {
    let first = parse(AGREEING_F_DOC).insist("f parses");
    let second = parse(AGREEING_G_DOC).insist("g parses");
    let composite = parse(AGREEING_H_DOC).insist("h parses");
    assert_eq!(
        compose(&first, &second, &composite, 0),
        Ok(ComposeOutcome::Unknown {
            rows_compared: 0,
            cells_compared: 0,
        }),
        "unknown is never clean: the scope is the budget's"
    );
}

#[test]
fn maps_that_do_not_meet_are_refused() {
    // h's schema is not f's source: the three maps cannot compose.
    let first = parse(AGREEING_F_DOC).insist("f parses");
    let second = parse(AGREEING_G_DOC).insist("g parses");
    let composite = parse(AGREEING_G_DOC).insist("g parses (used as a wrong-shaped h)");
    let error = compose(&first, &second, &composite, 10_000).expect_err("a mismatch is an error");
    // the composite's shape (h's domain is f's source schema) vs the
    // wrong document declared as h
    assert_eq!(error.expected, "objects [P, Q]");
    assert_eq!(error.found, "objects [M1, M2]");
}

const AGREEING_F_DOC: &str = r#"{
  "format_version": "1.6",
  "schema": {
    "objects": ["P", "Q"],
    "arrows": [{"name": "w", "src": "Q", "tgt": "P"}],
    "equations": []
  },
  "instance": {
    "rows": {"P": ["p0", "p1"], "Q": ["q0", "q1"]},
    "tables": {"w": {"q0": "p0", "q1": "p1"}}
  },
  "schema_map": {
    "target_schema": {
      "objects": ["M1", "M2"],
      "arrows": [{"name": "t", "src": "M2", "tgt": "M1"}],
      "equations": []
    },
    "objects": {"P": "M1", "Q": "M2"},
    "arrows": {"w": ["t"]}
  }
}"#;

const AGREEING_G_DOC: &str = r#"{
  "format_version": "1.6",
  "schema": {
    "objects": ["M1", "M2"],
    "arrows": [{"name": "t", "src": "M2", "tgt": "M1"}],
    "equations": []
  },
  "instance": {"rows": {"M1": ["m0", "m1"], "M2": ["n0", "n1"]}, "tables": {}},
  "schema_map": {
    "target_schema": {
      "objects": ["C"],
      "arrows": [{"name": "r", "src": "C", "tgt": "C"}],
      "equations": []
    },
    "objects": {"M1": "C", "M2": "C"},
    "arrows": {"t": ["r"]}
  }
}"#;

const AGREEING_H_DOC: &str = r#"{
  "format_version": "1.6",
  "schema": {
    "objects": ["P", "Q"],
    "arrows": [{"name": "w", "src": "Q", "tgt": "P"}],
    "equations": []
  },
  "instance": {"rows": {"P": ["p0", "p1"], "Q": ["q0", "q1"]}, "tables": {}},
  "schema_map": {
    "target_schema": {
      "objects": ["C"],
      "arrows": [{"name": "r", "src": "C", "tgt": "C"}],
      "equations": []
    },
    "objects": {"P": "C", "Q": "C"},
    "arrows": {"w": ["r"]}
  }
}"#;

const DIVERGENT_F_DOC: &str = r#"{
  "format_version": "1.6",
  "schema": {
    "objects": ["P", "Q"],
    "arrows": [{"name": "w1", "src": "Q", "tgt": "P"},
               {"name": "w2", "src": "Q", "tgt": "P"}],
    "equations": []
  },
  "instance": {
    "rows": {"P": ["p0", "p1"], "Q": ["q0", "q1"]},
    "tables": {
      "w1": {"q0": "p0", "q1": "p1"},
      "w2": {"q0": "p1", "q1": "p0"}
    }
  },
  "schema_map": {
    "target_schema": {
      "objects": ["M1", "M2"],
      "arrows": [{"name": "t", "src": "M2", "tgt": "M1"}],
      "equations": []
    },
    "objects": {"P": "M1", "Q": "M2"},
    "arrows": {"w1": ["t"], "w2": ["t"]}
  }
}"#;

const DIVERGENT_H_DOC: &str = r#"{
  "format_version": "1.6",
  "schema": {
    "objects": ["P", "Q"],
    "arrows": [{"name": "w1", "src": "Q", "tgt": "P"},
               {"name": "w2", "src": "Q", "tgt": "P"}],
    "equations": []
  },
  "instance": {"rows": {"P": ["p0", "p1"], "Q": ["q0", "q1"]}, "tables": {}},
  "schema_map": {
    "target_schema": {
      "objects": ["C"],
      "arrows": [{"name": "r", "src": "C", "tgt": "C"}],
      "equations": []
    },
    "objects": {"P": "C", "Q": "C"},
    "arrows": {"w1": ["r"], "w2": ["r"]}
  }
}"#;
