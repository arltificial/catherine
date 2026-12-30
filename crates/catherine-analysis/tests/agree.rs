//! Purpose: the cross-instance agreement check's controls and fixtures
//! (beads epic `catherine-kw9`, ticket 7): identical instances are
//! silent, disjoint keys are silent (documented silence — partial
//! overlap is agreement, not a completeness failure), and a conflicting
//! overlap yields exactly one witness carrying both projected values.
//!
//! Responsibilities: parse real 1.4 documents (inline controls plus the
//! committed `fixtures/agree/` pairs) through the real parser, call
//! [`catherine_analysis::agree::agree`], and assert structurally — the
//! disagreement count, and each witness's entity, key, arrow, and both
//! value names. Never snapshots.
//!
//! Rationale: the disjoint-keys control is the check's honesty pin — a
//! naive implementation reports one-sided rows as missing, turning
//! agreement into completeness; the conflicting control pins the
//! witness shape that makes the disagreement actionable.

use catherine_analysis::agree::{absences, agree, Disagreement, Side};
use catherine_core::model::{Ident, Model};
use catherine_core::parse::{parse_with_rows, RowNames};

/// A schema; both sides of every control share it verbatim.
const SCHEMA: &str = r#"
  "schema": {
    "objects": ["person", "org"],
    "arrows": [{"name": "works_at", "src": "person", "tgt": "org"}],
    "equations": []
  }
"#;

fn ident(name: &str) -> Ident {
    Ident(name.to_string())
}

/// Parse one 1.4 document with its presentation names.
fn side(rows: &str) -> (Model, RowNames) {
    let text = format!(r#"{{"format_version": "1.4", {SCHEMA}, "instance": {rows}}}"#);
    parse_with_rows(&text).expect("the document parses")
}

/// Both instances declare the same rows and the same projections.
const IDENTICAL_A: &str = r#"{"rows": {"person": ["p1", "p2"], "org": ["o1", "o2"]}, "tables": {"works_at": {"p1": "o1", "p2": "o2"}}}"#;
const IDENTICAL_B: &str = IDENTICAL_A;

/// The shared key `p1` projects to `o1` on side A and `o2` on side B;
/// `p2` agrees; side B alone declares `q9`.
const CONFLICT_A: &str = r#"{"rows": {"person": ["p1", "p2"], "org": ["o1", "o2"]}, "tables": {"works_at": {"p1": "o1", "p2": "o2"}}}"#;
const CONFLICT_B: &str = r#"{"rows": {"person": ["p1", "p2", "q9"], "org": ["o1", "o2"]}, "tables": {"works_at": {"p1": "o2", "p2": "o2"}}}"#;

/// No shared keys at all: the instances touch in name only.
const DISJOINT_A: &str =
    r#"{"rows": {"person": ["p1"], "org": ["o1"]}, "tables": {"works_at": {"p1": "o1"}}}"#;
const DISJOINT_B: &str =
    r#"{"rows": {"person": ["q1"], "org": ["o1"]}, "tables": {"works_at": {"q1": "o1"}}}"#;

/// Run the check over two parsed documents.
fn outcome(a: &str, b: &str) -> Vec<Disagreement> {
    parsed(&side(a), &side(b))
}

/// Run the check over two already-complete documents.
fn parsed(a: &(Model, RowNames), b: &(Model, RowNames)) -> Vec<Disagreement> {
    agree(&a.0, &b.0, &a.1, &b.1)
}

/// The inline silence controls: identical instances and disjoint keys are
/// both zero findings — identical instances agree over every shared key,
/// and a row or key present on only one side is agreement over the shared
/// sub-schema, never a completeness failure.
#[test]
fn silence_controls_are_documented() {
    let controls = [
        (
            IDENTICAL_A,
            IDENTICAL_B,
            "identical instances agree everywhere",
        ),
        (
            DISJOINT_A,
            DISJOINT_B,
            "one-sided rows are not findings: agreement, not completeness",
        ),
    ];
    for (a, b, why) in controls {
        assert!(outcome(a, b).is_empty(), "{why}");
    }
    assert_eq!(controls.len(), 2, "both silence controls replayed");
}

/// Conflicting overlap: the shared key `p1` disagrees on `works_at` and
/// the witness names the entity, the key, the arrow, and both values;
/// the agreeing `p2` and one-sided `q9` stay silent.
#[test]
fn conflicting_overlap_emits_a_witness() {
    let disagreements = outcome(CONFLICT_A, CONFLICT_B);
    assert_eq!(
        disagreements.len(),
        1,
        "only `p1` disagrees: {disagreements:?}"
    );
    let witness = &disagreements[0];
    assert_eq!(witness.entity, ident("person"));
    assert_eq!(witness.key, "p1");
    assert_eq!(witness.arrow, ident("works_at"));
    assert_eq!(witness.value_a, Some(ident("o1")));
    assert_eq!(witness.value_b, Some(ident("o2")));
}

/// Projected values are compared as shared entities, by presentation
/// name — never by dense position (catherine-mko). `p1` re-pointed from
/// `o1` to `o2` disagrees even when both targets sit at position 0; `p1`
/// pointing at `o2` on both sides agrees even when `o2`'s position
/// differs between the sides.
#[test]
fn values_compare_by_presentation_name_not_position() {
    let repointed = outcome(
        r#"{"rows": {"person": ["p1"], "org": ["o1"]}, "tables": {"works_at": {"p1": "o1"}}}"#,
        r#"{"rows": {"person": ["p1"], "org": ["o2"]}, "tables": {"works_at": {"p1": "o2"}}}"#,
    );
    assert_eq!(
        repointed.len(),
        1,
        "a re-pointed reference disagrees: {repointed:?}"
    );
    assert_eq!(repointed[0].value_a, Some(ident("o1")));
    assert_eq!(repointed[0].value_b, Some(ident("o2")));

    let reordered = outcome(
        r#"{"rows": {"person": ["p1"], "org": ["o1", "o2"]}, "tables": {"works_at": {"p1": "o2"}}}"#,
        r#"{"rows": {"person": ["p1"], "org": ["o2"]}, "tables": {"works_at": {"p1": "o2"}}}"#,
    );
    assert!(
        reordered.is_empty(),
        "the same target at another position agrees: {reordered:?}"
    );
}

/// The committed agreeing pair agrees: side B's extra `p3` row is
/// partial overlap, and it emits nothing.
#[test]
fn agreeing_fixture_is_silent() {
    let disagreements = parsed(&load_fixture("agreeing-a"), &load_fixture("agreeing-b"));
    assert!(
        disagreements.is_empty(),
        "partial overlap is agreement: side B's extra `p3` emits nothing"
    );
    assert_eq!(
        disagreements.len(),
        0,
        "the agreeing fixture's witness list is empty"
    );
}

/// The committed conflicting pair disagrees on exactly the `p1` cell.
#[test]
fn conflicting_fixture_emits_one_witness() {
    let disagreements = parsed(
        &load_fixture("conflicting-a"),
        &load_fixture("conflicting-b"),
    );
    assert_eq!(disagreements.len(), 1, "{disagreements:?}");
    assert_eq!(disagreements[0].key, "p1");
    assert_eq!(disagreements[0].value_a, Some(ident("o1")));
    assert_eq!(disagreements[0].value_b, Some(ident("o2")));
}

/// The declared-completeness controls (openspec change
/// `add-declared-completeness`, beads `catherine-02d`): a row the
/// counterpart names that a declared-complete set lacks is one witnessed
/// absence; an object the counterpart does not participate in stays
/// silence; without declarations nothing changes.
fn side_declared(minor: &str, instance: &str) -> (Model, RowNames) {
    let text = format!(r#"{{"format_version": "{minor}", {SCHEMA}, "instance": {instance}}}"#);
    parse_with_rows(&text).expect("the document parses")
}

#[test]
fn a_counterpart_named_row_over_a_declared_set_is_one_absence() {
    let (a, names_a) = side_declared(
        "1.10",
        r#"{"rows": {"person": ["p1"]}, "tables": {"works_at": {}}, "completeness": ["person"]}"#,
    );
    let (b, names_b) = side_declared(
        "1.10",
        r#"{"rows": {"person": ["p1", "p2"]}, "tables": {"works_at": {}}}"#,
    );
    let found = absences(&a, &b, &names_a, &names_b);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].entity, ident("person"));
    assert_eq!(found[0].key, "p2");
    assert_eq!(found[0].declaring_side, Side::A);
}

#[test]
fn both_sides_declaring_yields_both_directions() {
    let (a, names_a) = side_declared(
        "1.10",
        r#"{"rows": {"person": ["p1", "p3"]}, "tables": {"works_at": {}}, "completeness": ["person"]}"#,
    );
    let (b, names_b) = side_declared(
        "1.10",
        r#"{"rows": {"person": ["p1", "p2"]}, "tables": {"works_at": {}}, "completeness": ["person"]}"#,
    );
    let found = absences(&a, &b, &names_a, &names_b);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0].key, "p2", "sorted by key");
    assert_eq!(found[0].declaring_side, Side::A);
    assert_eq!(found[1].key, "p3");
    assert_eq!(found[1].declaring_side, Side::B);
}

#[test]
fn a_non_participating_counterpart_stays_silence() {
    let (a, names_a) = side_declared(
        "1.10",
        r#"{"rows": {"person": ["p1"]}, "tables": {"works_at": {}}, "completeness": ["person"]}"#,
    );
    let (b, names_b) = side_declared("1.10", "{}");
    let found = absences(&a, &b, &names_a, &names_b);
    assert!(
        found.is_empty(),
        "nothing names the missing rows there: {found:?}"
    );
}

#[test]
fn without_declarations_absences_are_empty_and_agree_is_untouched() {
    let (a, names_a) = side_declared(
        "1.10",
        r#"{"rows": {"person": ["p1"]}, "tables": {"works_at": {}}}"#,
    );
    let (b, names_b) = side_declared(
        "1.10",
        r#"{"rows": {"person": ["p1", "p2"]}, "tables": {"works_at": {}}}"#,
    );
    assert!(absences(&a, &b, &names_a, &names_b).is_empty());
    assert!(
        agree(&a, &b, &names_a, &names_b).is_empty(),
        "one-sided rows are silence, not disagreements"
    );
}

/// Load and parse one committed fixture document.
fn load_fixture(name: &str) -> (Model, RowNames) {
    let path = format!(
        "{}/../../fixtures/agree/{name}.ct.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("fixture exists");
    parse_with_rows(&text).expect("fixture parses")
}
