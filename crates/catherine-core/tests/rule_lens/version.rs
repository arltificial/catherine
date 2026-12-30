//! The version gate of the rule-presentation section: a too-new minor is
//! a labeled rejection naming the known version (derived from the
//! `known_version!` literal, never a test-side pin).

use catherine_core::error::{ErrorCode, ParseError};
use catherine_core::parse::{parse, KNOWN_MINOR};

use super::{doc, insist_err, VALID};

#[test]
fn the_additive_minor_gate_knows_1_7() {
    let too_new = doc(VALID).replace(
        "\"format_version\": \"1.2\"",
        &format!("\"format_version\": \"1.{}\"", KNOWN_MINOR + 1),
    );
    let ParseError::Semantic(semantic) =
        insist_err(parse(&too_new), "the above-cap minor is unknown")
    else {
        panic!("an unknown minor is a labeled rejection");
    };
    assert_eq!(semantic.code, ErrorCode::UnsupportedVersion);
    assert!(
        semantic
            .message
            .contains(&format!("known version is 1.{KNOWN_MINOR}")),
        "the gate names the known version: {}",
        semantic.message
    );
}
