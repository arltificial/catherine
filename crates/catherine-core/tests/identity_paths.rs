//! Purpose: the identity-arrows contract (openspec change
//! `add-identity-arrows`, beads `catherine-1bs`): an equation side MAY be
//! the empty path — the explicit identity on the equation's domain object,
//! derived from the non-empty side's source; both sides empty is
//! ill-typed, never defaulted; unresolvable paths stay
//! not-evaluable-through-dangling; `KNOWN_MINOR` 7 is the only rejection
//! boundary; documents without identity usage keep their canonical bytes
//! and hash.
//!
//! Responsibilities: pin the parse rule (one-sided empty accepted,
//! both-empty rejected at the equation's node), the version gate (1.7
//! known, above the current cap rejected, no per-feature floor), the
//! canonical `[]` form and
//! hash neutrality, the executed identity (domain derived from the
//! non-empty side, the identity side's witness value = the row's own id),
//! and the dangling rule.
//!
//! Rationale: red-first pins for the empty-path identity — the law every
//! round-trip, involution, and memento claim bottoms out in.

use catherine_core::canonical::{canonical_bytes, serialize};
use catherine_core::checks::check;
use catherine_core::error::{ErrorCode, ParseError};
use catherine_core::findings::{EpistemicLabel, Finding, FindingKind, ViolationWitness};
use catherine_core::hash::model_hash;
use catherine_core::instance::TypedInstance;
use catherine_core::model::RowId;
use catherine_core::parse::{parse, KNOWN_MINOR};

/// A format template with the equation slot and the instance slots the
/// check tests fill. The fixtures' `1.3` pins Decision 5: no per-feature
/// version floor — an older-minor document may use identity paths.
const DOC: &str = r#"{
  "format_version": "1.3",
  "schema": {
    "objects": ["N"],
    "arrows": [{"name": "neg", "src": "N", "tgt": "N"}],
    "equations": [__EQUATIONS__]
  },
  "instance": {
    "rows": {"N": [__ROWS__]},
    "tables": {"neg": {__TABLES__}}
  }
}"#;

fn doc(equations: &str, instance: (&str, &str)) -> String {
    DOC.replace("__EQUATIONS__", equations)
        .replace("__ROWS__", instance.0)
        .replace("__TABLES__", instance.1)
}

fn parsed(text: &str) -> catherine_core::model::Model {
    parse(text).expect("the document parses")
}

/// The involution law as the empty path states it.
const INVOLUTION: &str = r#"{"lhs": ["neg", "neg"], "rhs": [], "rationale": "neg is an involution", "status": "accepted"}"#;

/// Scenario "One-sided-empty equation executes on its derived domain":
/// the equation parses, its domain is derived from the non-empty side
/// (`N`, `neg`'s source), and it is evaluated against every row of `N`.
#[test]
fn one_sided_empty_equation_parses_and_compiles() {
    let model = parsed(&doc(INVOLUTION, (r#""a", "b""#, r#""a": "b", "b": "a""#)));
    assert!(model.schema.equations[0].rhs.0.is_empty());
    // The compiled domain is the non-empty side's source object (`N`, nid 0) —
    // never the silently-skipped `domain: None`.
    let compiled = catherine_core::engine::EngineSchema::compile(&model.schema);
    assert_eq!(compiled.equations.len(), 1);
    assert_eq!(
        compiled.equations[0].domain,
        Some(0),
        "the domain is derived from the non-empty side's lead arrow"
    );
}

/// Scenarios "Identity composition evaluates as the identity on its
/// domain" and "Violation carries its witness": a violating row emits one
/// `executed` violation naming the equation, the row, the non-empty
/// side's composed value, and the identity side's value — the row's own
/// id (the empty path composes to the row it starts at).
#[test]
fn violating_row_emits_one_violation_with_identity_witness() {
    let model = parsed(&doc(
        INVOLUTION,
        (
            r#""a", "b", "c", "d""#,
            r#""a": "b", "b": "a", "c": "d", "d": "d""#,
        ),
    ));
    let typed = TypedInstance::build(&model.schema, &model.instance);
    let findings = check(&model.schema, &typed);
    assert_eq!(findings.len(), 1, "only row `c` violates: {findings:?}");
    let Finding { label, kind } = &findings[0];
    assert_eq!(*label, EpistemicLabel::Executed);
    match kind {
        FindingKind::Violation(ViolationWitness::Equation(witness)) => {
            assert_eq!(witness.equation, 0);
            assert_eq!(witness.row, RowId(2), "the violating row is `c`");
            assert_eq!(witness.lhs, RowId(3), "neg∘neg sends `c` to `d`");
            assert_eq!(
                witness.rhs,
                RowId(2),
                "the identity side composes to the row itself"
            );
        }
        other => panic!("an equation violation with a witness, got {other:?}"),
    }
}

/// Scenario "Consistent row emits nothing": every row returned to itself
/// is a clean check — silence is real success.
#[test]
fn satisfied_identity_law_emits_nothing() {
    let model = parsed(&doc(
        INVOLUTION,
        (r#""a", "b", "c""#, r#""a": "b", "b": "a", "c": "c""#),
    ));
    let typed = TypedInstance::build(&model.schema, &model.instance);
    assert!(check(&model.schema, &typed).is_empty());
}

/// The two-object rig for the endomorphism rule (CORR-001): `f: A -> B`
/// is not an endomorphism, `e: B -> B` is. Both objects carry two rows
/// and `f` maps them index-to-index (`a0 -> b0`, `a1 -> b1`), so a
/// per-object RowId comparison across objects would spuriously succeed —
/// the rejection must come from typing, never from a row accident.
const HETERO_DOC: &str = r#"{
  "format_version": "1.3",
  "schema": {
    "objects": ["A", "B"],
    "arrows": [
      {"name": "f", "src": "A", "tgt": "B"},
      {"name": "e", "src": "B", "tgt": "B"}
    ],
    "equations": [__EQUATIONS__]
  },
  "instance": {
    "rows": {"A": ["a0", "a1"], "B": ["b0", "b1"]},
    "tables": {"f": {"a0": "b0", "a1": "b1"}, "e": {"b0": "b0", "b1": "b1"}}
  }
}"#;

fn hetero(equations: &str) -> String {
    HETERO_DOC.replace("__EQUATIONS__", equations)
}

/// Scenario "The identity side requires an endomorphism (CORR-001)":
/// `[f] = []` with `f: A -> B` is ill-typed at the equation's node —
/// the empty path is the identity on the non-empty side's source object,
/// and `A -> B` is not an endomorphism. The engine's row-index comparison
/// would succeed here (both fibers carry two index-aligned rows), so the
/// rejection is a typing verdict at parse time, not a check-time accident.
#[test]
fn non_endomorphic_lhs_with_empty_rhs_is_ill_typed() {
    let text = hetero(
        r#"{"lhs": ["f"], "rhs": [], "rationale": "wrongly stated identity", "status": "accepted"}"#,
    );
    let Err(ParseError::Semantic(error)) = parse(&text) else {
        panic!("[f] = [] with f: A -> B is accepted — a typing hole")
    };
    assert_eq!(error.code, ErrorCode::IllTypedEquation);
    assert!(
        error.message.contains("the empty path is the identity"),
        "the message states the rule: {}",
        error.message
    );
    assert!(
        error.message.contains("endomorphism"),
        "the message names the defect: {}",
        error.message
    );
    assert!(
        error.message.contains("[f]") && error.message.contains("A -> B"),
        "the message names the offending path and its span: {}",
        error.message
    );
}

/// The mirror statement: `[] = [f]` is rejected identically — the hole is
/// symmetric, whichever side carries the empty path.
#[test]
fn non_endomorphic_rhs_with_empty_lhs_is_ill_typed() {
    let text = hetero(
        r#"{"lhs": [], "rhs": ["f"], "rationale": "wrongly stated identity", "status": "accepted"}"#,
    );
    let Err(ParseError::Semantic(error)) = parse(&text) else {
        panic!("[] = [f] with f: A -> B is accepted — a typing hole")
    };
    assert_eq!(error.code, ErrorCode::IllTypedEquation);
    assert!(
        error.message.contains("[f]") && error.message.contains("A -> B"),
        "the message names the offending non-empty path: {}",
        error.message
    );
}

/// Scenario "A one-sided-empty equation against an endomorphism parses":
/// `e = []` and `[] = e` with `e: B -> B` are well-typed — the identity's
/// object is `B` (index 1), and the law holds over the instance (every row
/// returns to itself).
#[test]
fn one_sided_empty_endomorphism_parses() {
    let compiled = catherine_core::engine::EngineSchema::compile(
        &parsed(&hetero(
            r#"{"lhs": ["e"], "rhs": [], "rationale": "the identity on B", "status": "accepted"}"#,
        ))
        .schema,
    );
    assert_eq!(
        compiled.equations[0].domain,
        Some(1),
        "the identity's domain is `B`, the endomorphism's source"
    );
    let mirrored = hetero(
        r#"{"lhs": [], "rhs": ["e"], "rationale": "the identity on B", "status": "accepted"}"#,
    );
    let model = parsed(&mirrored);
    let built = TypedInstance::build(&model.schema, &model.instance);
    assert!(
        check(&model.schema, &built).is_empty(),
        "the endomorphic identity law holds: no findings"
    );
}

/// Scenario "Both sides empty is rejected, never defaulted": the parse
/// fails with `IllTypedEquation` at the equation's node — no object, no
/// vacuous identity.
#[test]
fn both_sides_empty_is_ill_typed() {
    let text = doc(
        r#"{"lhs": [], "rhs": [], "rationale": "no object", "status": "accepted"}"#,
        (r#""a""#, r#""a": "a""#),
    );
    let Err(ParseError::Semantic(error)) = parse(&text) else {
        panic!("both-sides-empty is accepted")
    };
    assert_eq!(error.code, ErrorCode::IllTypedEquation);
    assert!(
        error.message.contains("both sides are the identity path"),
        "the message states the defect: {}",
        error.message
    );
    assert!(
        error.message.contains("no object"),
        "the message states why: {}",
        error.message
    );
}

/// Scenario "Unresolvable paths are not quietly identity": a dangling
/// cell in the non-empty side is a dangling finding, and the affected row
/// emits no equation violation — not-evaluable-through-dangling, never
/// defaulted to identity.
#[test]
fn dangling_side_stays_not_evaluable_not_identity() {
    let model = parsed(&doc(
        INVOLUTION,
        (r#""a", "b", "c""#, r#""a": "b", "b": "a""#),
    ));
    let typed = TypedInstance::build(&model.schema, &model.instance);
    let findings = check(&model.schema, &typed);
    assert!(
        findings
            .iter()
            .all(|f| !matches!(f.kind, FindingKind::Violation(_))),
        "a dangling row is never an equation violation: {findings:?}"
    );
    assert!(
        findings
            .iter()
            .any(|f| matches!(f.kind, FindingKind::Dangling(_))),
        "the dangling cell is reported: {findings:?}"
    );
}

/// Decision 5: this change's landing minor stays accepted; the cap has since
/// moved on — one past `KNOWN_MINOR` is rejected at the `format_version`
/// node, the only rejection boundary (the cap is derived, not pinned).
#[test]
fn landing_minor_is_accepted_and_above_the_cap_is_rejected() {
    let mut text = doc(INVOLUTION, (r#""a""#, r#""a": "a""#));
    assert_eq!(
        parsed(&text).format_version.minor,
        3,
        "no per-feature version floor"
    );
    text = text.replace("\"1.3\"", "\"1.7\"");
    assert_eq!(parsed(&text).format_version.minor, 7);
    let too_new = text.replace("\"1.7\"", &format!("\"1.{}\"", KNOWN_MINOR + 1));
    let Err(ParseError::Semantic(error)) = parse(&too_new) else {
        panic!("an unknown minor is accepted")
    };
    assert_eq!(error.code, ErrorCode::UnsupportedVersion);
    assert!(
        error
            .message
            .contains(&format!("known version is 1.{KNOWN_MINOR}")),
        "the message states the cap: {}",
        error.message
    );
}

/// Decision 4: the canonical form of an identity side is the empty array
/// `[]` — no new field, no new section, and the canonical document
/// re-parses.
#[test]
fn identity_side_canonical_bytes_are_the_empty_array() {
    let model = parsed(&doc(INVOLUTION, (r#""a""#, r#""a": "a""#)));
    let bytes = canonical_bytes(&model);
    assert!(
        bytes.contains(r#""rhs":[]"#),
        "the identity side canonicalizes to `[]`: {bytes}"
    );
    assert!(
        !bytes.contains("id_"),
        "the canonical form never spells the human rendering: {bytes}"
    );
    assert!(
        parse(&serialize(&model)).is_ok(),
        "the canonical document re-parses"
    );
}

/// Decision 4's hash neutrality: a document that uses no identity path —
/// a 1.0 golden fixture — keeps its exact canonical bytes and hash.
#[test]
fn identity_free_documents_stay_hash_neutral() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/parity/small/model.ct.json"
    );
    let Ok(text) = std::fs::read_to_string(fixture) else {
        panic!("the pre-change corpus fixture is missing")
    };
    let model = parsed(&text);
    assert_eq!(
        model_hash(&model),
        "sha256:fb033e3ccba19e8b558522062fea7d086a1bfc95e48ec04e50993cf6072e1311",
        "a document without identity usage keeps its model hash"
    );
    assert_eq!(
        canonical_bytes(&model),
        r#"{"format_version":"1.0","instance":{"rows":{"Constraint":["_0"],"Intent":["_0"]},"tables":{"traces_to":{"_0":"_0"}}},"schema":{"arrows":[{"name":"traces_to","src":"Constraint","tgt":"Intent"}],"equations":[],"objects":["Constraint","Intent"]}}"#,
        "a document without identity usage keeps its canonical bytes"
    );
}
