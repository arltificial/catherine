//! Purpose: the declared-order contract (format 1.8, openspec change
//! `add-declared-object-orders`): `schema.orders` declares, per object,
//! a family of arrow-agreement predicates inducing the preorder
//! `x ≤ y ⟺ ∀ i. Pᵢ(x) ⟹ Pᵢ(y)` beside the closure endomorphism whose
//! extensiveness and monotonicity `check` executes; the section
//! round-trips and canonicalizes, malformed orders are rejected at
//! their nodes, the absent section is byte-identical and hash-neutral,
//! and the closure verdicts carry their witnesses.
//!
//! Responsibilities: pin the canonical `(object, closure, predicates,
//! status)` order, the `invalid_order` defect classes at their nodes,
//! the version gate (1.8 known; the cap is 1.9 since the connection
//! landed; above it is rejected with "known version is 1.9"), the
//! hash-stability guard (orders are omitted from canonical bytes when
//! empty), the extensiveness witness (a NON-closed row and the predicate
//! it loses — the guard against the weaker
//! already-closed-preservation reading), the monotonicity witness (the
//! ordered pair and both images), and the lawful closure's silence.
//!
//! Rationale: orders reuse the keys' arrow-set grammar through one
//! shared validator (task 1.3) — no third grammar; idempotence is an
//! ordinary path equation, so only the two new laws are verdicts here
//! (design Decision 2).

use catherine_core::canonical::{canonical_bytes, serialize};
use catherine_core::error::{ErrorCode, ParseError};
use catherine_core::hash::model_hash;
use catherine_core::model::{Ident, Model};
use catherine_core::parse::{parse, KNOWN_MINOR};

/// A format template with one `__SECTION__` slot (the orders section or
/// nothing) and the instance slots the check tests fill. The schema is
/// the two-object test rig: `cl: S → S` is the closure under test, and
/// `p, q, r, s` are the agreement pair members over `T`.
const DOC: &str = r#"{
  "format_version": "1.8",
  "schema": {
    "objects": ["S", "T"],
    "arrows": [
      {"name": "cl", "src": "S", "tgt": "S"},
      {"name": "p", "src": "S", "tgt": "T"},
      {"name": "q", "src": "S", "tgt": "T"},
      {"name": "r", "src": "S", "tgt": "T"},
      {"name": "s", "src": "S", "tgt": "T"},
      {"name": "u", "src": "T", "tgt": "T"},
      {"name": "v", "src": "S", "tgt": "S"}
    ],
    "equations": []__SECTION__
  },
  "instance": {
    "rows": {"S": [__SROWS__], "T": ["t0", "t1", "t2"]},
    "tables": {"cl": {__CL__}, "p": {__P__}, "q": {__Q__}, "r": {__R__}, "s": {__S__}}
  }
}"#;

const ACCEPTED: &str =
    r#"{"object": "S", "closure": "cl", "predicates": [["p", "q"]], "status": "accepted"}"#;
const ONE_ROW: &str = r#""c1""#;
const TWO_ROWS: &str = r#""c1", "c2""#;

/// Fill a template's six slots.
fn fill(template: &str, slots: (&str, &str, &str, &str, &str, &str, &str)) -> String {
    let (section, srows, cl, p, q, r, s) = slots;
    template
        .replace("__SECTION__", section)
        .replace("__SROWS__", srows)
        .replace("__CL__", cl)
        .replace("__P__", p)
        .replace("__Q__", q)
        .replace("__R__", r)
        .replace("__S__", s)
}

/// The orders section carrying the given raw declarations.
fn section(raw: &str) -> String {
    format!(",\n    \"orders\": [\n      {raw}\n    ]")
}

fn parsed(text: &str) -> Model {
    match parse(text) {
        Ok(model) => model,
        Err(error) => panic!("the document fails to parse: {error:?}"),
    }
}

fn parse_error(text: &str, what: &str) -> ParseError {
    match parse(text) {
        Err(error) => error,
        Ok(_) => panic!("{what}: the document parses, a rejection was required"),
    }
}

/// Parse -> build -> check over the check template.
fn ident(name: &str) -> Ident {
    Ident(name.to_string())
}

/// Scenario "Orders round-trip and canonicalize": input order is
/// presentation, the parsed schema carries the orders in canonical
/// `(object, closure, predicates, status)` order, and canonical bytes
/// are independent of the input order.
#[test]
fn orders_round_trip_and_canonicalize() {
    let order = |object: &str, closure: &str, member: &str, status: &str| {
        format!(
            r#"{{"object": "{object}", "closure": "{closure}", "predicates": [{member}], "status": "{status}"}}"#
        )
    };
    let text = fill(
        DOC,
        (
            &section(&format!(
                "{},\n{}",
                order("S", "cl", r#"["q", "p"]"#, "accepted"),
                order("S", "cl", r#"["p"]"#, "accepted")
            )),
            TWO_ROWS,
            r#""c1": "c1", "c2": "c2""#,
            r#""c1": "t0", "c2": "t1""#,
            r#""c1": "t0", "c2": "t1""#,
            "",
            "",
        ),
    );
    let first = parsed(&text);
    // Canonical order: (object, closure, predicates, status) — the
    // single-arrow member sorts before the two-arrow one.
    assert_eq!(first.schema.orders.len(), 2, "both orders parse");
    assert_eq!(
        first.schema.orders[0].predicates,
        vec![vec![ident("p")]],
        "canonical order is by the predicates member lists"
    );
    assert_eq!(
        first.schema.orders[1].predicates,
        vec![vec![ident("q"), ident("p")]],
        "member arrow order is declared order"
    );
    let reparsed = parsed(&serialize(&first));
    assert_eq!(reparsed, first, "serialize/parse is a fixed point");
    assert!(
        canonical_bytes(&first).contains(r#""orders":"#),
        "a declared section is emitted"
    );
}

/// Scenario "A malformed order is a labeled error": each defect class is
/// rejected at its own node with `invalid_order` and a remediation
/// message — never repaired, dropped, or reported as a finding.
#[test]
fn malformed_orders_are_rejected_at_their_nodes() {
    let base = |orders: &str| {
        fill(
            DOC,
            (
                &section(orders),
                ONE_ROW,
                r#""c1": "c1""#,
                r#""c1": "t0""#,
                r#""c1": "t0""#,
                "",
                "",
            ),
        )
    };
    let cases: Vec<(&str, &str)> = vec![
        (
            r#"{"object": "U", "closure": "cl", "predicates": [["p"]]}"#,
            "order names undeclared object `U`",
        ),
        (
            r#"{"object": "S", "closure": "nope", "predicates": [["p"]]}"#,
            "order references undeclared closure arrow `nope`",
        ),
        (
            r#"{"object": "S", "closure": "p", "predicates": [["p"]]}"#,
            "order closure `p` is not an endomorphism on `S`",
        ),
        (
            r#"{"object": "S", "closure": "cl", "predicates": []}"#,
            "order declares no predicates: an order needs at least one subobject",
        ),
        (
            r#"{"object": "S", "closure": "cl", "predicates": [[]]}"#,
            "order predicate declares no arrows: a subobject needs at least one arrow",
        ),
        (
            r#"{"object": "S", "closure": "cl", "predicates": [["nope"]]}"#,
            "order predicate references undeclared arrow `nope`",
        ),
        (
            r#"{"object": "S", "closure": "cl", "predicates": [["r", "s", "r"]]}"#,
            "duplicate arrow `r` in one order predicate",
        ),
        (
            r#"{"object": "T", "closure": "u", "predicates": [["p"]]}"#,
            "order predicate arrow `p` is sourced at `S`, not at the order predicate's object `T`",
        ),
        (
            r#"{"object": "S", "closure": "cl", "predicates": [["p", "v"]]}"#,
            "order predicate arrows must share a target",
        ),
    ];
    for (order, message) in cases {
        let error = parse_error(&base(order), message);
        let ParseError::Semantic(semantic) = error else {
            panic!("{message}: the rejection is not a labeled semantic error: {error:?}");
        };
        assert_eq!(semantic.code, ErrorCode::InvalidOrder, "{message}");
        assert!(
            semantic.message.contains(message),
            "{message}: the message names the defect at its node: {}",
            semantic.message
        );
    }
}

/// Scenario "A declared order is inert for documents that do not use
/// it": the pre-change corpus fixture keeps its canonical bytes and
/// hash, and an empty section is omitted exactly like an absent one.
#[test]
fn absent_orders_are_hash_neutral() {
    let Ok(text) = std::fs::read_to_string(SMALL_FIXTURE) else {
        panic!("the corpus fixture is missing")
    };
    let Ok(model) = parse(&text) else {
        panic!("the pre-change corpus fixture fails to parse")
    };
    assert_eq!(
        canonical_bytes(&model),
        SMALL_PRE_CHANGE_CANONICAL,
        "an absent section is invisible to canonical bytes"
    );
    assert_eq!(
        model_hash(&model),
        SMALL_PRE_CHANGE_HASH,
        "an absent section is invisible to the model hash"
    );
    assert!(
        !canonical_bytes(&model).contains("orders"),
        "an absent section is never emitted"
    );

    let with = parsed(&fill(
        DOC,
        (
            &section(ACCEPTED),
            TWO_ROWS,
            r#""c1": "c1", "c2": "c2""#,
            r#""c1": "t0", "c2": "t1""#,
            r#""c1": "t0", "c2": "t2""#,
            "",
            "",
        ),
    ));
    let empty = parsed(&fill(
        DOC,
        (
            &section(""),
            TWO_ROWS,
            r#""c1": "c1", "c2": "c2""#,
            r#""c1": "t0", "c2": "t1""#,
            r#""c1": "t0", "c2": "t2""#,
            "",
            "",
        ),
    ));
    let absent = parsed(&fill(
        DOC,
        (
            "",
            TWO_ROWS,
            r#""c1": "c1", "c2": "c2""#,
            r#""c1": "t0", "c2": "t1""#,
            r#""c1": "t0", "c2": "t2""#,
            "",
            "",
        ),
    ));
    assert_eq!(
        model_hash(&empty),
        model_hash(&absent),
        "an empty section is exactly an absent one"
    );
    assert!(
        !canonical_bytes(&empty).contains("orders"),
        "an empty order list is omitted from canonical bytes"
    );
    assert_ne!(
        model_hash(&with),
        model_hash(&empty),
        "a declared order is a schema constraint: its presence moves the hash (the keys discipline)"
    );
}

/// Scenario "Current major parses": 1.8 known; one past `KNOWN_MINOR` rejected
/// at the cap (no per-feature version floor applies; the bump is atomic with
/// the section's parse; the cap is derived, not pinned).
#[test]
fn current_major_parses_a_1_8_document() {
    let text = fill(
        DOC,
        (
            &section(ACCEPTED),
            ONE_ROW,
            r#""c1": "c1""#,
            r#""c1": "t0""#,
            r#""c1": "t0""#,
            "",
            "",
        ),
    );
    let model = parsed(&text);
    assert_eq!(model.format_version.minor, 8, "1.8 is accepted");

    let too_new = text.replace(
        "\"format_version\": \"1.8\"",
        &format!("\"format_version\": \"1.{}\"", KNOWN_MINOR + 1),
    );
    let Err(ParseError::Semantic(error)) = parse(&too_new) else {
        panic!("an unknown minor is accepted")
    };
    assert_eq!(error.code, ErrorCode::UnsupportedVersion);
    assert_eq!((error.line, error.column), (2, 21));
    assert!(
        error
            .message
            .contains(&format!("known version is 1.{KNOWN_MINOR}")),
        "{error}"
    );
}

#[path = "orders/laws.rs"]
mod laws;

#[path = "orders/witness_json.rs"]
mod witness_json;

#[path = "orders/connections.rs"]
mod connections;

/// The pre-change identity of `fixtures/parity/small/model.ct.json` (hash-neutral guard).
const SMALL_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/parity/small/model.ct.json"
);
const SMALL_PRE_CHANGE_HASH: &str =
    "sha256:fb033e3ccba19e8b558522062fea7d086a1bfc95e48ec04e50993cf6072e1311";
const SMALL_PRE_CHANGE_CANONICAL: &str = concat!(
    r#"{"format_version":"1.0","instance":{"rows":{"Constraint":["_0"],"Intent":["_0"]},"#,
    r#""tables":{"traces_to":{"_0":"_0"}}},"schema":{"arrows":[{"name":"traces_to","src":"Constraint","tgt":"Intent"}],"#,
    r#""equations":[],"objects":["Constraint","Intent"]}}"#
);
