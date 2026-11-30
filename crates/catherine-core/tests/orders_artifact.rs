//! Purpose: the published JSON Schema artifact covers `schema.orders`
//! (format 1.8, openspec change `add-declared-object-orders`): editor-side
//! validation accepts a well-formed order declaration (with and without a
//! Galois connection) and rejects the malformed shapes — a non-empty
//! predicate family, non-empty predicate members, a bad status, and a
//! connection missing its `f`/`g` arrows.
//!
//! Responsibilities: compile the shipped artifact under draft 2020-12 and
//! pin acceptance of a well-formed 1.8 order plus rejection of its
//! shape-only defects.
//!
//! Rationale: the pullback artifact test, mirrored — the artifact is the
//! editor-side surface, so its `orders` / `$defs.order` constraints must
//! be covered by a test rather than only by review. Object and arrow
//! declaredness, closure endomorphism typing, and the predicate arrows'
//! shared target stay kernel-side (`invalid_order`).

use serde_json::{json, Value};

/// A well-formed 1.8 order over `A --pa1,pa2--> T`, closure `cl_a` at
/// `A`, and a Galois connection to an ordered peer `B` (`f: A→B`,
/// `g: B→A`), with a total instance.
fn base() -> Value {
    json!({
        "format_version": "1.8",
        "schema": {
            "objects": ["A", "B", "T", "U"],
            "arrows": [
                {"name": "pa1", "src": "A", "tgt": "T"},
                {"name": "pa2", "src": "A", "tgt": "T"},
                {"name": "pb1", "src": "B", "tgt": "U"},
                {"name": "pb2", "src": "B", "tgt": "U"},
                {"name": "cl_a", "src": "A", "tgt": "A"},
                {"name": "cl_b", "src": "B", "tgt": "B"},
                {"name": "f", "src": "A", "tgt": "B"},
                {"name": "g", "src": "B", "tgt": "A"}
            ],
            "equations": [],
            "orders": [
                {
                    "object": "A",
                    "closure": "cl_a",
                    "predicates": [["pa1", "pa2"]],
                    "status": "accepted",
                    "connection": {"peer": "B", "f": "f", "g": "g"}
                },
                {
                    "object": "B",
                    "closure": "cl_b",
                    "predicates": [["pb1", "pb2"]],
                    "status": "accepted"
                }
            ]
        },
        "instance": {
            "rows": {"A": ["a1"], "B": ["b1"], "T": ["t1"], "U": ["u1"]},
            "tables": {
                "pa1": {"a1": "t1"},
                "pa2": {"a1": "t1"},
                "pb1": {"b1": "u1"},
                "pb2": {"b1": "u1"},
                "cl_a": {"a1": "a1"},
                "cl_b": {"b1": "b1"},
                "f": {"a1": "b1"},
                "g": {"b1": "a1"}
            }
        }
    })
}

/// A copy of the document with the node at `at` — the pointer and its
/// replacement value, drawn as one group — replaced.
fn mutated(base: &Value, at: (&str, Value)) -> Value {
    let (pointer, value) = at;
    let mut document = base.clone();
    *document
        .pointer_mut(pointer)
        .expect("the pointer names a node") = value;
    document
}

/// Scenario "Editor-side validation": the published artifact covers the
/// orders section's syntactic surface — a well-formed order (and its
/// connection) passes, and the empty-family, empty-member, bad-status,
/// and malformed-connection defects are rejected without the kernel
/// (the pullback artifact test, mirrored).
#[test]
fn orders_are_covered_by_the_artifact() {
    let artifact: Value =
        serde_json::from_str(include_str!("../schema/ct-schema-v1.json")).expect("artifact JSON");
    let validator = jsonschema::draft202012::new(&artifact).expect("the artifact is draft 2020-12");
    let base = base();
    assert!(
        validator.is_valid(&base),
        "a well-formed 1.8 order passes the artifact: {:?}",
        validator
            .iter_errors(&base)
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
    );

    let cases = [
        (
            "/schema/orders/0/predicates",
            json!([]),
            "an empty predicate family",
        ),
        (
            "/schema/orders/0/predicates",
            json!([[]]),
            "an empty predicate member",
        ),
        ("/schema/orders/0/status", json!("maybe"), "a bad status"),
        (
            "/schema/orders/0/connection",
            json!({"peer": "B", "f": "f"}),
            "a connection missing `g`",
        ),
        (
            "/schema/orders/0/connection",
            json!({"peer": "B", "f": "f", "g": "g", "h": "f"}),
            "a connection with an unknown field",
        ),
    ];
    for (pointer, value, label) in cases {
        assert!(
            !validator.is_valid(&mutated(&base, (pointer, value))),
            "{label} is rejected"
        );
    }
}
