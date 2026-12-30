//! The RED GATE for beads `catherine-02d` — the declared-completeness
//! surface (design note
//! `docs/design/declared-completeness-2026-12-29.md`). At HEAD the two
//! version observations fail for the reasons the design note names: a
//! 1.10 document is `unsupported_version` (`KNOWN_MINOR` = 9), a 1.9
//! document carrying the field is `unknown_field` — and both flip to
//! green when minor 10 lands, exactly the additive-arc pattern of
//! `identity_paths.rs` / `keys.rs`. The validation and canonical pins
//! ride the same arc: they are unrepresentable at HEAD and become the
//! semantic contract once the surface exists.

use catherine_core::canonical::canonical_bytes;
use catherine_core::error::{ErrorCode, ParseError};
use catherine_core::model::Completeness;
use catherine_core::parse::parse;

/// The golden document shape, one object, no arrows: the declaration is
/// the only additive content, so every observation is about the field.
fn doc(version: &str, completeness: &str) -> String {
    format!(
        r#"{{
            "format_version": "{version}",
            "schema": {{"objects": ["Frame", "Roll"], "arrows": [], "equations": []}},
            "instance": {{
                "rows": {{"Frame": ["f0", "f1"], "Roll": ["r0"]}},
                "tables": {{}},
                "completeness": {completeness}
            }}
        }}"#
    )
}

/// One successful parse shared by the green-side pins — the unwrap
/// lives here, once.
fn parse_ok(version: &str, completeness: &str) -> catherine_core::model::Model {
    parse(&doc(version, completeness)).expect("the document parses")
}

fn semantic_code(error: ParseError) -> ErrorCode {
    match error {
        ParseError::Semantic(semantic) => semantic.code,
        ParseError::Syntax { message, .. } => {
            panic!("expected a semantic error, got syntax: {message}")
        }
    }
}

/// Minor 10 declares the semantics known: the document parses and the
/// model carries the sorted declared set. At HEAD this is
/// `unsupported_version` — the red observable.
#[test]
fn a_1_10_document_declares_completeness() {
    let model = parse_ok("1.10", r#"["Frame"]"#);
    assert_eq!(
        model.completeness,
        Some(Completeness {
            objects: [catherine_core::model::Ident("Frame".to_string())]
                .into_iter()
                .collect(),
        }),
        "the declared set is carried on the model"
    );
}

/// Field acceptance is structural under any known minor (the
/// `orders.connection` precedent): the minor gate is document-level.
/// At HEAD the field is unknown, hence `unknown_field` — red.
#[test]
fn the_field_parses_under_any_known_minor() {
    let model = parse_ok("1.9", r#"["Roll"]"#);
    assert!(model.completeness.is_some(), "the declaration is stored");
}

/// A completeness name must be a declared schema object.
#[test]
fn an_undeclared_object_is_rejected() {
    let error = parse(&doc("1.10", r#"["Ghost"]"#)).expect_err("Ghost is undeclared");
    match error {
        ParseError::Syntax { message, .. } => assert!(
            message.contains("instance completeness names undeclared object"),
            "the message names the declaration: {message}"
        ),
        other => panic!("expected the syntax_key shape, got: {other:?}"),
    }
}

/// A repeated name is a duplicate declaration, never silently deduped:
/// tolerance inside an accepted version could only hide typos.
#[test]
fn a_repeated_name_is_rejected() {
    let error = parse(&doc("1.10", r#"["Frame", "Frame"]"#)).expect_err("duplicate name");
    assert_eq!(semantic_code(error), ErrorCode::DuplicateIdent);
}

/// An absent or empty declaration is `None` on the model and omitted
/// from canonical bytes — pre-1.10 documents keep their hash, and an
/// empty list is the same nothing.
#[test]
fn an_empty_declaration_is_hash_neutral() {
    let model = parse_ok("1.10", "[]");
    assert!(
        model.completeness.is_none(),
        "empty is stored as None, the hash-neutral shape"
    );
    let bytes = canonical_bytes(&model);
    assert!(
        !bytes.contains("completeness"),
        "None is omitted from canonical bytes: {bytes}"
    );
}

/// The canonical set is sorted: file order is presentation.
#[test]
fn a_declared_set_is_canonical_sorted() {
    let model = parse_ok("1.10", r#"["Roll", "Frame"]"#);
    let bytes = canonical_bytes(&model);
    let frame = bytes
        .find("\"Frame\"")
        .expect("Frame appears in the canonical bytes");
    let roll = bytes
        .find("\"Roll\"")
        .expect("Roll appears in the canonical bytes");
    assert!(
        frame < roll,
        "the canonical set is sorted, whatever the file order: {bytes}"
    );
}
