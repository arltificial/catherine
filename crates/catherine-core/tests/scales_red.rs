//! The RED GATE for beads `catherine-s3t` — the declared per-field scale
//! (design note `docs/design/consistency-radius-2026-12-30.md`) pinned
//! before it exists, one minor after the completeness arc. At HEAD the
//! two version observations fail for the reasons the design note names:
//! a 1.11 document is `unsupported_version` (`KNOWN_MINOR` = 10), a 1.10
//! document carrying the field is `unknown_field` — both flip to green
//! when minor 11 lands, the additive-arc pattern of
//! `completeness_red.rs`. The kernel declares numbers, it never parses
//! them: the scale carries an explicit value map, because the ident
//! charset forbids digit-led spellings. The unwrap budget lives in one
//! shared helper (lint gate).

use catherine_core::canonical::canonical_bytes;
use catherine_core::error::{ErrorCode, ParseError};
use catherine_core::model::Ident;
use catherine_core::parse::parse;

/// The golden document shape: three objects, two arrows, the scale
/// declaration the only additive content; empty tables keep the
/// canonical map order observable without table-key collisions.
fn doc(version: &str, scales: &str) -> String {
    format!(
        r#"{{
            "format_version": "{version}",
            "schema": {{
                "objects": ["Amendment", "Date", "Index"],
                "arrows": [
                    {{"name": "signing_date", "src": "Amendment", "tgt": "Date"}},
                    {{"name": "tariff_index", "src": "Amendment", "tgt": "Index"}}
                ],
                "equations": []
            }},
            "instance": {{
                "rows": {{"Amendment": ["a0"], "Date": ["d0"], "Index": ["i0"]}},
                "tables": {{}},
                "scales": {scales}
            }}
        }}"#
    )
}

/// One successful parse shared by the green-side pins — the unwrap
/// lives here, once.
fn parse_ok(version: &str, scales: &str) -> catherine_core::model::Model {
    parse(&doc(version, scales)).expect("the document parses")
}

/// One named rejection shared by the validation pins.
fn parse_rejected(version: &str, scales: &str) -> ParseError {
    parse(&doc(version, scales)).expect_err("the document is rejected")
}

/// One needle's offset in the canonical bytes — the unwrap lives here.
fn find_offset(bytes: &str, needle: &str) -> usize {
    bytes
        .find(needle)
        .expect("the needle appears in the canonical bytes")
}

/// Minor 11 declares the semantics known: the document parses and the
/// model carries the declared divisor + value map. At HEAD this is
/// `unsupported_version` — the red observable.
#[test]
fn a_1_11_document_declares_scales() {
    let model = parse_ok(
        "1.11",
        r#"{"signing_date": {"divisor": 1000, "values": {"d0": 20261215}}}"#,
    );
    let scales = model.scales.expect("the declaration is stored");
    let arrow_scale = scales
        .by_arrow
        .get(&Ident("signing_date".to_string()))
        .expect("the declared arrow carries its scale");
    assert_eq!(arrow_scale.divisor, 1000);
    assert_eq!(
        arrow_scale
            .values
            .get(&Ident("d0".to_string()))
            .map(catherine_core::model::MappedNumber::get),
        Some(20261215.0),
        "the declared spelling is mapped to its number"
    );
}

/// Field acceptance is structural under any known minor (the
/// `orders.connection` precedent): the minor gate is document-level.
/// At HEAD the field is unknown, hence `unknown_field` — red.
#[test]
fn the_field_parses_under_any_known_minor() {
    let model = parse_ok(
        "1.10",
        r#"{"tariff_index": {"divisor": 1, "values": {}}}"#,
    );
    assert!(model.scales.is_some(), "the declaration is stored");
}

/// A scale name must be a declared schema arrow.
#[test]
fn an_undeclared_arrow_is_rejected() {
    let error = parse_rejected("1.11", r#"{"ghost": {"divisor": 1, "values": {}}}"#);
    match error {
        ParseError::Syntax { message, .. } => assert!(
            message.contains("instance scales name undeclared arrow"),
            "the message names the declaration: {message}"
        ),
        other => panic!("expected the syntax_key shape, got: {other:?}"),
    }
}

/// A zero divisor divides by zero and asserts nothing about nearness.
#[test]
fn a_zero_scale_is_rejected() {
    let error = parse_rejected("1.11", r#"{"signing_date": {"divisor": 0, "values": {}}}"#);
    match error {
        ParseError::Syntax { message, .. } => assert!(
            message.contains("instance scale must be a positive number"),
            "the message names the divisor: {message}"
        ),
        other => panic!("expected the syntax shape, got: {other:?}"),
    }
}

/// An absent or empty declaration is `None` on the model and omitted
/// from canonical bytes — pre-1.11 documents keep their hash.
#[test]
fn an_empty_declaration_is_hash_neutral() {
    let model = parse_ok("1.11", "{}");
    assert!(
        model.scales.is_none(),
        "empty is stored as None, the hash-neutral shape"
    );
    let bytes = canonical_bytes(&model);
    assert!(
        !bytes.contains("scales"),
        "None is omitted from canonical bytes: {bytes}"
    );
}

/// The canonical map is sorted: file order is presentation.
#[test]
fn a_declared_map_is_canonical_sorted() {
    let model = parse_ok(
        "1.11",
        r#"{"tariff_index": {"divisor": 1, "values": {}}, "signing_date": {"divisor": 1, "values": {}}}"#,
    );
    let bytes = canonical_bytes(&model);
    let signing = find_offset(&bytes, "\"signing_date\":");
    let tariff = find_offset(&bytes, "\"tariff_index\":");
    assert!(
        signing < tariff,
        "the canonical map is sorted, whatever the file order: {bytes}"
    );
}
