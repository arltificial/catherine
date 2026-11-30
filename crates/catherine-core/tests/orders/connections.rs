//! The Galois-connection contract (format 1.9, openspec change
//! `add-declared-object-orders` tasks 3.1-3.2): an order entry MAY declare
//! `connection: {peer, f, g}` — `f: A→B`, `g: B→A` between its object `A`
//! and an ordered peer `B` — and `check` then verifies each implication of
//! `f(a) ≤ b ⟺ a ≤ g(b)` SEPARATELY over the instance, each with its own
//! witness, because a one-sided failure means a different repair than a
//! both-sided one (design Decision 4).
//!
//! Responsibilities: pin the parse surface (connection round-trips and
//! canonicalizes; absent = byte-identical and hash-neutral; each defect
//! class a labeled `invalid_order` at its node), the one-sided witnesses
//! (a violated forward implication reports exactly one `forward` finding
//! and never the converse, and vice versa), and the conditional 3.1b
//! triangle laws: the induced adjunction's unit/counit triangles
//! (`f;g;f = f` on `A`, `g;f;g = g` on `B`) are plain two-sided
//! equations executing under today's check — the identity-path coverage
//! lives in `identity_paths.rs`.
//!
//! Rationale: the connection obligations share the orders' fiber machinery
//! (the predicate-family order on each side) — one `≤` reading, no third
//! copy (task 3.2).

use catherine_core::checks::check;
use catherine_core::error::{ErrorCode, ParseError};
use catherine_core::findings::{
    EpistemicLabel, Finding, FindingKind, OrderWitness, ViolationWitness,
};
use catherine_core::instance::TypedInstance;
use catherine_core::model::{Ident, RowId};
use catherine_core::parse::parse;

/// The two-object connection rig: `f: A→B`, `g: B→A` are the connection,
/// `cl_a`/`cl_b` the orders' closure endomorphisms, and `pa`/`pb` the two
/// sides' single-arrow agreement predicates over the shared target `C`.
/// `__CONN__` carries `A`'s connection field (or nothing); `__EQ__` the
/// equation list; `__TABLES__` the instance tables.
const DOC: &str = r#"{
  "format_version": "1.8",
  "schema": {
    "objects": ["A", "B", "C"],
    "arrows": [
      {"name": "f", "src": "A", "tgt": "B"},
      {"name": "g", "src": "B", "tgt": "A"},
      {"name": "cl_a", "src": "A", "tgt": "A"},
      {"name": "cl_b", "src": "B", "tgt": "B"},
      {"name": "pa1", "src": "A", "tgt": "C"},
      {"name": "pa2", "src": "A", "tgt": "C"},
      {"name": "pb1", "src": "B", "tgt": "C"},
      {"name": "pb2", "src": "B", "tgt": "C"}
    ],
    "equations": [__EQ__],
    "orders": [
      {"object": "A", "closure": "cl_a", "predicates": [["pa1", "pa2"]], "status": "accepted"__CONN__},
      {"object": "B", "closure": "cl_b", "predicates": [["pb1", "pb2"]], "status": "accepted"}
    ]
  },
  "instance": {
    "rows": {"A": ["a0", "a1"], "B": ["b0", "b1"], "C": ["c0", "c1"]},
    "tables": {__TABLES__}
  }
}"#;

const CONNECTION: &str = r#", "connection": {"peer": "B", "f": "f", "g": "g"}"#;
const NO_EQUATIONS: &str = "";
const TRIANGLE_EQUATIONS: &str = r#"{"lhs": ["f", "g", "f"], "rhs": ["f"], "rationale": "unit triangle: f;g;f = f", "status": "accepted"},
      {"lhs": ["g", "f", "g"], "rhs": ["g"], "rationale": "counit triangle: g;f;g = g", "status": "accepted"}"#;

/// `pa` (the two-arrow agreement `[pa1, pa2]`) holds at `a0` only — the
/// cells disagree at `a1` — while `pb` holds at both `B` rows: `≤_A` is
/// non-trivial, `≤_B` total. Forward hypothesis `f(a) ≤_B b` holds for
/// every pair, but `a0 ≤_A g(b1) = a1` fails: exactly one forward
/// violation. (Two-arrow members instead of null cells: a null cell is
/// the dangling family's report, and this fixture isolates the
/// connection verdict.)
const FORWARD_BROKEN_TABLES: &str = r#""f": {"a0": "b0", "a1": "b1"}, "g": {"b0": "a0", "b1": "a1"},
      "cl_a": {"a0": "a0", "a1": "a1"}, "cl_b": {"b0": "b0", "b1": "b1"},
      "pa1": {"a0": "c0", "a1": "c1"}, "pa2": {"a0": "c0", "a1": "c0"},
      "pb1": {"b0": "c0", "b1": "c0"}, "pb2": {"b0": "c0", "b1": "c0"}"#;

/// The mirror image: `pa` holds everywhere (`≤_A` total), `pb` holds at
/// `b0` only. Converse hypothesis `a ≤_A g(b)` holds for every pair, but
/// `f(a0) = b0 ≤_B b1` fails: exactly one converse violation.
const CONVERSE_BROKEN_TABLES: &str = r#""f": {"a0": "b0", "a1": "b1"}, "g": {"b0": "a0", "b1": "a1"},
      "cl_a": {"a0": "a0", "a1": "a1"}, "cl_b": {"b0": "b0", "b1": "b1"},
      "pa1": {"a0": "c0", "a1": "c0"}, "pa2": {"a0": "c0", "a1": "c0"},
      "pb1": {"b0": "c0", "b1": "c1"}, "pb2": {"b0": "c0", "b1": "c0"}"#;

/// Both orders total: both implications hold, the connection is lawful.
/// The triangle equations hold too (`f`, `g` are mutual inverses here).
const LAWFUL_TABLES: &str = r#""f": {"a0": "b0", "a1": "b1"}, "g": {"b0": "a0", "b1": "a1"},
      "cl_a": {"a0": "a0", "a1": "a1"}, "cl_b": {"b0": "b0", "b1": "b1"},
      "pa1": {"a0": "c0", "a1": "c0"}, "pa2": {"a0": "c0", "a1": "c0"},
      "pb1": {"b0": "c0", "b1": "c0"}, "pb2": {"b0": "c0", "b1": "c0"}"#;

/// Lawful orders, but `g` collapses both rows to `a0`: the unit triangle
/// `f;g;f = f` fails at `a1` (`f;g;f(a1) = b0 ≠ f(a1) = b1`) while the
/// counit triangle `g;f;g = g` holds at every `B` row and the connection
/// implications hold over the total orders — the finding is the unit
/// triangle's own.
const TRIANGLE_BROKEN_TABLES: &str = r#""f": {"a0": "b0", "a1": "b1"}, "g": {"b0": "a0", "b1": "a0"},
      "cl_a": {"a0": "a0", "a1": "a1"}, "cl_b": {"b0": "b0", "b1": "b1"},
      "pa1": {"a0": "c0", "a1": "c0"}, "pa2": {"a0": "c0", "a1": "c0"},
      "pb1": {"b0": "c0", "b1": "c0"}, "pb2": {"b0": "c0", "b1": "c0"}"#;

/// The three substitutable slots as one tuple: connection JSON, the
/// equations slot, the instance tables slot.
type DocSlots<'a> = (&'a str, &'a str, &'a str);

fn doc(slots: DocSlots<'_>) -> String {
    let (conn, equations, tables) = slots;
    DOC.replace("__CONN__", conn)
        .replace("__EQ__", equations)
        .replace("__TABLES__", tables)
}

fn parsed(text: &str) -> catherine_core::model::Model {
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

fn checked(text: &str) -> Vec<Finding> {
    let model = parsed(text);
    let built = TypedInstance::build(&model.schema, &model.instance);
    check(&model.schema, &built)
}

fn ident(name: &str) -> Ident {
    Ident(name.to_string())
}

/// Scenario "A declared connection round-trips": the connection parses on
/// its order entry and the canonical writer emits it; serialize/parse is a
/// fixed point.
#[test]
fn connection_declaration_parses_and_canonicalizes() {
    let text = doc((CONNECTION, NO_EQUATIONS, LAWFUL_TABLES));
    let model = parsed(&text);
    let connection = model.schema.orders[0]
        .connection
        .as_ref()
        .expect("the connection parses");
    assert_eq!(connection.peer, ident("B"));
    assert_eq!(connection.f, ident("f"));
    assert_eq!(connection.g, ident("g"));
    let reparsed = parsed(&catherine_core::canonical::serialize(&model));
    assert_eq!(reparsed, model, "serialize/parse is a fixed point");
    assert!(
        catherine_core::canonical::canonical_bytes(&model).contains("connection"),
        "a declared connection is emitted in canonical bytes"
    );
}

/// Scenario "A connection field is absent = silent + hash-neutral": the
/// same document without the connection keeps its canonical bytes free of
/// the field, and the corpus's no-connection documents keep their hash
/// (pinned by `absent_orders_are_hash_neutral` upstream).
#[test]
fn absent_connection_is_hash_neutral() {
    use catherine_core::hash::model_hash;
    let with = parsed(&doc((CONNECTION, NO_EQUATIONS, LAWFUL_TABLES)));
    let without = parsed(&doc(("", NO_EQUATIONS, LAWFUL_TABLES)));
    assert!(
        !catherine_core::canonical::canonical_bytes(&without).contains("connection"),
        "an absent connection is never emitted"
    );
    assert_ne!(
        model_hash(&with),
        model_hash(&without),
        "a declared connection is a schema constraint: its presence moves the hash"
    );
}

/// Scenario "A malformed connection is a labeled error": each defect class
/// is rejected at its own node with `invalid_order` — never repaired,
/// dropped, or reported as a finding.
#[test]
fn malformed_connections_are_rejected_at_their_nodes() {
    let base = |connection: &str| {
        doc((
            &format!(", \"connection\": {connection}"),
            NO_EQUATIONS,
            LAWFUL_TABLES,
        ))
    };
    let cases: Vec<(&str, &str)> = vec![
        (
            r#"{"peer": "Z", "f": "f", "g": "g"}"#,
            "connection names undeclared object `Z`",
        ),
        (
            r#"{"peer": "A", "f": "f", "g": "g"}"#,
            "connection arrow `f` must run `A` -> `A`",
        ),
        (
            r#"{"peer": "B", "f": "g", "g": "g"}"#,
            "connection arrow `f` must run `A` -> `B`: `g` runs `B → A`",
        ),
        (
            r#"{"peer": "B", "f": "f", "g": "f"}"#,
            "connection arrow `g` must run `B` -> `A`: `f` runs `A → B`",
        ),
        (
            r#"{"peer": "B", "f": "nope", "g": "g"}"#,
            "connection references undeclared arrow `nope`",
        ),
    ];
    for (connection, message) in cases {
        let error = parse_error(&base(connection), message);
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
    // The peer must carry its own order: a connection into an unordered
    // object has no `≤_B` to check the implication against.
    let unordered = DOC
        .replace("__CONN__", CONNECTION)
        .replace("__EQ__", NO_EQUATIONS)
        .replace("__TABLES__", LAWFUL_TABLES)
        .replacen(
            r#",
      {"object": "B", "closure": "cl_b", "predicates": [["pb1", "pb2"]], "status": "accepted"}"#,
            "",
            1,
        );
    let error = parse_error(&unordered, "the unordered peer is rejected");
    let ParseError::Semantic(semantic) = error else {
        panic!("the unordered-peer rejection is not a labeled semantic error: {error:?}");
    };
    assert_eq!(semantic.code, ErrorCode::InvalidOrder);
    assert!(
        semantic
            .message
            .contains("connection peer `B` declares no order"),
        "the message names the unordered peer: {}",
        semantic.message
    );
}

/// Scenario "A one-sided failure is reported as one-sided (forward)":
/// `f(a) ≤ b` holds but `a ≤ g(b)` does not for exactly one pair — the run
/// emits exactly one `forward` finding naming the rows and both sides, and
/// NEVER reports the converse implication as failing.
#[test]
fn forward_violation_reports_exactly_one_forward_finding() {
    let findings = checked(&doc((CONNECTION, NO_EQUATIONS, FORWARD_BROKEN_TABLES)));
    assert_eq!(
        findings,
        vec![connection(true, [0, 1, 0, 1])],
        "exactly one finding: the forward implication at (a0, b1); the converse is not reported"
    );
}

/// Scenario "A one-sided failure is reported as one-sided (converse)":
/// the mirror instance — `a ≤ g(b)` holds but `f(a) ≤ b` does not for
/// exactly one pair — one `converse` finding, no forward finding.
#[test]
fn converse_violation_reports_exactly_one_converse_finding() {
    let findings = checked(&doc((CONNECTION, NO_EQUATIONS, CONVERSE_BROKEN_TABLES)));
    assert_eq!(
        findings,
        vec![connection(false, [0, 1, 0, 1])],
        "exactly one finding: the converse implication at (a0, b1); the forward is not reported"
    );
}

/// Scenario "A lawful connection exits clean": both implications hold over
/// the instance — no findings at all.
#[test]
fn lawful_connection_is_silent() {
    assert!(
        checked(&doc((CONNECTION, NO_EQUATIONS, LAWFUL_TABLES))).is_empty(),
        "the lawful connection emits no finding: silence after evaluation is real success"
    );
}

/// Task 3.1b — the triangle laws execute as plain equations. The
/// connection's induced adjunction triangles (`f;g;f = f` on `A`,
/// `g;f;g = g` on `B`) are stated as two-sided equations; their domains
/// derive from the left sides' sources, and they evaluate over the
/// instance. (The identity-path spelling coverage lives in
/// `identity_paths.rs`.)
#[test]
fn triangle_laws_execute_as_plain_equations() {
    use catherine_core::engine::EngineSchema;
    let text = doc((CONNECTION, TRIANGLE_EQUATIONS, LAWFUL_TABLES));
    let model = parsed(&text);
    let compiled = EngineSchema::compile(&model.schema);
    assert_eq!(compiled.equations.len(), 2, "both triangles compile");
    assert_eq!(
        compiled.equations[0].domain,
        Some(0),
        "the unit triangle's domain derives from the non-empty side's source (`A`)"
    );
    assert_eq!(
        compiled.equations[1].domain,
        Some(1),
        "the counit triangle's domain derives from the non-empty side's source (`B`)"
    );
    let built = TypedInstance::build(&model.schema, &model.instance);
    assert!(
        check(&model.schema, &built).is_empty(),
        "the lawful triangles hold over the instance: no findings"
    );
}

/// The triangle laws actually bite: a document whose unit triangle fails
/// (`f;g;f ≠ f` at `a1`) reports exactly one equation violation — the
/// laws are executed claims, not decoration.
#[test]
fn a_broken_triangle_is_reported() {
    let findings = checked(&doc((
        CONNECTION,
        TRIANGLE_EQUATIONS,
        TRIANGLE_BROKEN_TABLES,
    )));
    assert_eq!(findings.len(), 2, "only the two triangle equations fail");
    for (index, finding) in findings.iter().enumerate() {
        let FindingKind::Violation(ViolationWitness::Equation(witness)) = &finding.kind else {
            panic!(
                "the broken triangles are equation violations: {:?}",
                finding.kind
            );
        };
        assert_eq!(witness.equation, index, "the unit then the counit triangle");
        assert_eq!(
            witness.row,
            RowId(1),
            "the failing row is a1 in both fibers"
        );
    };
    assert_eq!(witness.equation, 0, "the unit triangle");
    assert_eq!(witness.row, RowId(1), "the failing row is a1");
}

// -- witness construction helpers -------------------------------------------

/// The expected-findings constructor: the declaring order's canonical
/// index and the witness rows are pinned per call.
fn connection(forward: bool, rows: [usize; 4]) -> Finding {
    use catherine_core::findings::ConnectionWitness;
    let [a, b, f_a, g_b] = rows.map(RowId);
    let (order, f, g) = (0, ident("f"), ident("g"));
    let witness = if forward {
        ConnectionWitness::Forward {
            order,
            f,
            g,
            a,
            b,
            f_a,
            g_b,
        }
    } else {
        ConnectionWitness::Converse {
            order,
            f,
            g,
            a,
            b,
            f_a,
            g_b,
        }
    };
    Finding {
        label: EpistemicLabel::Executed,
        kind: FindingKind::Violation(ViolationWitness::Order(OrderWitness::Connection(witness))),
    }
}
